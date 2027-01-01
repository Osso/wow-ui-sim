//! Process-shared Blizzard addon fixture: build once, run each test in a fork.
//!
//! The parent fixture is never mutated after it is built; every test body runs in
//! a child that inherits it copy-on-write, so each test still starts from the
//! same pristine state. This mirrors the `prefork_full_ui` contract: the parent
//! is immutable, the bytecode cache is read-only in children, and libtest keeps
//! one test per process-fork instead of one full fixture build per test.
//!
//! Each fixture lives on its own long-lived thread, which also forks its
//! children. libtest runs every test on a new thread, while the XML template
//! registries that a fixture build fills are thread-local; a child forked from
//! the test thread would find the registries of that thread, not of its fixture.
//!
//! Forking is only attempted when the test process runs one test at a time.
//! Otherwise the caller falls back to building the fixture in-process, exactly
//! as before. Platforms without `fork` always take that in-process fallback.

use std::any::TypeId;
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::io::Write as _;
#[cfg(target_os = "linux")]
use std::io::{Read as _, Seek as _};
#[cfg(target_os = "linux")]
use std::os::fd::AsRawFd as _;
#[cfg(target_os = "linux")]
use std::panic::{self, AssertUnwindSafe};
use std::path::Path;
use std::sync::{Mutex, mpsc};
use std::thread::JoinHandle;
#[cfg(target_os = "linux")]
use std::time::{Duration, Instant};

use wow_ui_sim::loader::BlizzardAddonOverride;
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(target_os = "linux")]
const CHILD_DEADLINE: Duration = Duration::from_secs(300);
#[cfg(target_os = "linux")]
const DEADLINE_ENV: &str = "WOW_SIM_GROUPED_FIXTURE_TIMEOUT_SECS";
const ENABLE_ENV: &str = "WOW_SIM_GROUPED_FIXTURE";
/// Comma-separated families verified for fork reuse. Empty means no grouping.
const FAMILIES_ENV: &str = "WOW_SIM_GROUPED_FIXTURE_FAMILIES";
const REPORT_ENV: &str = "WOW_SIM_GROUPED_FIXTURE_REPORT";

/// A fixture and its loaded-addon list; `None` until the first test builds it.
type Fixture = Option<(WowLuaEnv, Vec<String>)>;
type Job = Box<dyn FnOnce(&mut Fixture) + Send>;

/// The test that a fixture thread is working for.
struct TestRun<'a> {
    name: &'a str,
    key: &'a str,
}

/// The thread that owns one fixture. Dropping the owner ends the thread and
/// waits until it has dropped the fixture.
struct Owner {
    key: String,
    jobs: Option<mpsc::Sender<Job>>,
    thread: Option<JoinHandle<()>>,
}

impl Owner {
    fn spawn(key: &str) -> Self {
        let (jobs, queue) = mpsc::channel::<Job>();
        let thread = std::thread::Builder::new()
            .name("grouped-fixture".to_string())
            .spawn(move || {
                let mut fixture: Fixture = None;
                for job in queue {
                    job(&mut fixture);
                }
            })
            .expect("spawn grouped fixture thread");
        Self {
            key: key.to_string(),
            jobs: Some(jobs),
            thread: Some(thread),
        }
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        drop(self.jobs.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Live fixture owners, least recently used first. A family often alternates
/// between two fixture shapes, so one slot would rebuild each time.
static OWNERS: Mutex<VecDeque<Owner>> = Mutex::new(VecDeque::new());

fn capacity() -> usize {
    std::env::var("WOW_SIM_GROUPED_FIXTURE_CACHE")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(2)
}

/// Return the job queue of the owner for `key`, starting one when none is live.
fn owner_queue(key: &str) -> mpsc::Sender<Job> {
    let mut owners = OWNERS.lock().unwrap_or_else(|error| error.into_inner());
    let owner = match owners.iter().position(|owner| owner.key == key) {
        Some(index) => owners.remove(index).expect("cached fixture owner"),
        None => {
            while owners.len() >= capacity() {
                owners.pop_front();
            }
            Owner::spawn(key)
        }
    };
    let jobs = owner.jobs.clone().expect("fixture owner accepts jobs");
    owners.push_back(owner);
    jobs
}

/// Run `job` on the fixture thread behind `jobs` and wait for its result.
fn run_on_owner<T>(jobs: &mpsc::Sender<Job>, job: impl FnOnce(&mut Fixture) -> T) -> T {
    let mut result = None;
    let (done, finished) = mpsc::channel::<()>();
    let slot = &mut result;
    let task: Box<dyn FnOnce(&mut Fixture) + '_> = Box::new(move |fixture: &mut Fixture| {
        *slot = Some(job(fixture));
        let _ = done.send(());
    });
    // SAFETY: this thread blocks on `finished` until the task has run or has been
    // dropped, so every borrow inside `task` outlives it. Only the fixture
    // thread touches the captured values while this thread waits.
    let task: Job = unsafe { std::mem::transmute(task) };
    jobs.send(task)
        .expect("grouped fixture thread accepts jobs");
    let _ = finished.recv();
    result.expect("grouped fixture thread ended without a result")
}

fn fixture_key(
    shape: &str,
    ui_dir: &Path,
    roots: &[&str],
    overrides: &[BlizzardAddonOverride<'_>],
) -> String {
    let mut key = String::new();
    let _ = write!(key, "shape={shape}|ui={}|roots={roots:?}", ui_dir.display());
    for entry in overrides {
        let _ = write!(key, "|override={}+{:?}", entry.addon, entry.extra_roots);
    }
    let _ = write!(
        key,
        "|profile={}",
        wow_ui_sim::client_profile::ACTIVE.subdir()
    );
    let mut environment: Vec<(String, String)> = std::env::vars()
        .filter(|(name, _)| name.starts_with("WOW_SIM_") || name == "XDG_DATA_HOME")
        .collect();
    environment.sort();
    let _ = write!(key, "|env={environment:?}");
    key
}

/// Only Linux can fork a test child.
#[cfg(target_os = "linux")]
fn fork_available() -> Result<(), &'static str> {
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn fork_available() -> Result<(), &'static str> {
    Err("fork is unavailable on this platform")
}

fn fork_enabled<R: 'static>() -> Result<(), &'static str> {
    if let Err(reason) = fork_available() {
        return Err(reason);
    }
    if TypeId::of::<R>() != TypeId::of::<()>() {
        return Err("assertions return a value");
    }
    if matches!(std::env::var(ENABLE_ENV).as_deref(), Ok("0")) {
        return Err("disabled by WOW_SIM_GROUPED_FIXTURE=0");
    }
    let family = std::thread::current()
        .name()
        .unwrap_or("<unknown>")
        .split("::")
        .next()
        .unwrap_or("<unknown>")
        .to_string();
    let verified = std::env::var(FAMILIES_ENV).unwrap_or_default();
    if !verified.split(',').any(|entry| entry.trim() == family) {
        return Err("family is not verified for grouped fixtures");
    }
    if std::env::var("RUST_TEST_THREADS").as_deref() != Ok("1") {
        return Err("test process is not single-threaded");
    }
    Ok(())
}

fn record(reason: &str) {
    let Some(path) = std::env::var_os(REPORT_ENV) else {
        return;
    };
    let name = std::thread::current()
        .name()
        .unwrap_or("<unknown>")
        .to_string();
    let line = format!("{name}\t{reason}\n");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = file.write_all(line.as_bytes());
    }
}

#[cfg(target_os = "linux")]
fn child_deadline() -> Duration {
    std::env::var(DEADLINE_ENV)
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .map(Duration::from_secs)
        .unwrap_or(CHILD_DEADLINE)
}

/// Run `assertions` against a fixture built once per process for this key.
pub fn with_fixture<R, B, F>(
    shape: &str,
    ui_dir: &Path,
    roots: &[&str],
    overrides: &[BlizzardAddonOverride<'_>],
    build: B,
    assertions: F,
) -> R
where
    R: Default + 'static,
    B: FnOnce() -> (WowLuaEnv, Vec<String>),
    F: FnOnce(&WowLuaEnv, &[String]) -> R,
{
    if let Err(reason) = fork_enabled::<R>() {
        record(reason);
        let (env, loaded) = build();
        return assertions(&env, &loaded);
    }
    let key = fixture_key(shape, ui_dir, roots, overrides);
    if let Err(failure) = run_grouped(&key, Box::new(build), Box::new(assertions)) {
        panic!("{failure}");
    }
    R::default()
}

/// Build or reuse the fixture for `key` on its own thread and fork this test from it.
fn run_grouped<R>(
    key: &str,
    build: Box<dyn FnOnce() -> (WowLuaEnv, Vec<String>) + '_>,
    assertions: Box<dyn FnOnce(&WowLuaEnv, &[String]) -> R + '_>,
) -> Result<(), String> {
    let current = std::thread::current();
    let test = TestRun {
        name: current.name().unwrap_or("<unknown>"),
        key,
    };
    let jobs = owner_queue(key);
    run_on_owner(&jobs, |fixture| {
        build_and_fork(fixture, &test, build, assertions)
    })
}

/// Run a body against a fixture built once per process, without the `loaded` list.
pub fn with_env<R, B, F>(shape: &str, build: B, body: F) -> R
where
    R: Default + 'static,
    B: FnOnce() -> WowLuaEnv,
    F: FnOnce(&WowLuaEnv) -> R,
{
    with_fixture(
        shape,
        Path::new("grouped-env"),
        &[],
        &[],
        || (build(), Vec::new()),
        |env, _| body(env),
    )
}

/// Build the fixture on first use, then run `assertions` in a forked child.
/// Runs on the fixture thread; a failure carries the output of the build and child.
#[cfg(target_os = "linux")]
fn build_and_fork<R, B, F>(
    fixture: &mut Fixture,
    test: &TestRun<'_>,
    build: B,
    assertions: F,
) -> Result<(), String>
where
    B: FnOnce() -> (WowLuaEnv, Vec<String>),
    F: FnOnce(&WowLuaEnv, &[String]) -> R,
{
    let capture = OutputCapture::start();
    let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
        let (env, loaded) = &*fixture.get_or_insert_with(build);
        run_in_child(test, || {
            assertions(env, loaded);
        })
    }));
    let output = capture.map(OutputCapture::finish).unwrap_or_default();
    match outcome {
        Ok(Ok(())) => Ok(()),
        Ok(Err(failure)) => Err(format!("{failure}\n{output}")),
        Err(payload) => Err(format!(
            "grouped fixture: building fixture {} panicked for test `{}`: {}\n{output}",
            test.key,
            test.name,
            panic_text(payload.as_ref())
        )),
    }
}

/// Message of a caught panic.
#[cfg(target_os = "linux")]
fn panic_text(payload: &(dyn std::any::Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("<panic payload is not text>")
}

/// Panic hook of a forked child. The fixture thread inherits a libtest capture
/// buffer that dies with the child, so the report goes to the stderr descriptor.
#[cfg(target_os = "linux")]
fn report_child_panic(info: &panic::PanicHookInfo<'_>) {
    let text = format!("{info}\n");
    // SAFETY: writing a live buffer to this process's own stderr descriptor.
    unsafe { libc::write(2, text.as_ptr().cast(), text.len()) };
}

/// `fork_available` rejects every non-Linux process, so `with_fixture` builds the
/// fixture in-process and never reaches this path.
#[cfg(not(target_os = "linux"))]
fn build_and_fork<R, B, F>(
    _fixture: &mut Fixture,
    _test: &TestRun<'_>,
    _build: B,
    _assertions: F,
) -> Result<(), String>
where
    B: FnOnce() -> (WowLuaEnv, Vec<String>),
    F: FnOnce(&WowLuaEnv, &[String]) -> R,
{
    unreachable!("grouped fixture: fork is unavailable on this platform")
}

fn flush_std_streams() {
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
}

/// Sends this process's stdout and stderr to a file while a fixture job runs.
///
/// libtest captures output per test thread only, so descriptor-level output of
/// a child would reach the terminal even for a passing test, and a failing
/// test would not show the panic report of its child.
#[cfg(target_os = "linux")]
struct OutputCapture {
    file: std::fs::File,
    saved: [libc::c_int; 2],
}

#[cfg(target_os = "linux")]
impl OutputCapture {
    /// Returns `None` when the caller asked libtest to show test output.
    fn start() -> Option<Self> {
        let visible = std::env::args().any(|argument| {
            matches!(
                argument.as_str(),
                "--nocapture" | "--no-capture" | "--show-output"
            )
        });
        if visible || std::env::var_os("RUST_TEST_NOCAPTURE").is_some() {
            return None;
        }
        let file = tempfile::tempfile().ok()?;
        flush_std_streams();
        // SAFETY: duplicating and replacing this process's own standard descriptors.
        let saved = unsafe { [libc::dup(1), libc::dup(2)] };
        // SAFETY: `file` is open, and descriptors 1 and 2 belong to this process.
        unsafe {
            libc::dup2(file.as_raw_fd(), 1);
            libc::dup2(file.as_raw_fd(), 2);
        }
        Some(Self { file, saved })
    }

    /// Restore stdout and stderr and return everything written meanwhile.
    fn finish(mut self) -> String {
        flush_std_streams();
        // SAFETY: restoring and closing the descriptors that `start` saved.
        unsafe {
            libc::dup2(self.saved[0], 1);
            libc::dup2(self.saved[1], 2);
            libc::close(self.saved[0]);
            libc::close(self.saved[1]);
        }
        let mut bytes = Vec::new();
        let _ = self
            .file
            .rewind()
            .and_then(|()| self.file.read_to_end(&mut bytes));
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// Fork, run `body` in the child, and report how the child ended.
#[cfg(target_os = "linux")]
fn run_in_child(test: &TestRun<'_>, body: impl FnOnce()) -> Result<(), String> {
    flush_std_streams();
    // SAFETY: libtest runs one test at a time here, and that test waits for this
    // fixture thread, so every other thread is parked and holds no lock. The
    // child only runs `body` and exits.
    let pid = unsafe { libc::fork() };
    if pid == 0 {
        wow_ui_sim::loader::enter_bytecode_cache_read_only_mode();
        panic::set_hook(Box::new(report_child_panic));
        let outcome = panic::catch_unwind(AssertUnwindSafe(body));
        flush_std_streams();
        // SAFETY: skip atexit handlers and parent-owned buffers in the child.
        unsafe { libc::_exit(if outcome.is_ok() { 0 } else { 101 }) };
    }
    if pid < 0 {
        return Err(format!(
            "grouped fixture: fork failed for test `{}`",
            test.name
        ));
    }
    let status = wait_for_child(pid, test)?;
    child_result(status, test)
}

/// Wait for the child, killing it when it exceeds the deadline.
#[cfg(target_os = "linux")]
fn wait_for_child(pid: libc::pid_t, test: &TestRun<'_>) -> Result<libc::c_int, String> {
    let deadline = Instant::now() + child_deadline();
    let mut status = 0;
    loop {
        // SAFETY: `pid` is our child and `status` is a valid out-parameter.
        let waited = unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) };
        if waited == pid {
            return Ok(status);
        }
        if waited < 0 {
            let name = test.name;
            return Err(format!("grouped fixture: waitpid failed for test `{name}`"));
        }
        if Instant::now() >= deadline {
            // SAFETY: killing and then reaping our own timed-out child.
            unsafe {
                libc::kill(pid, libc::SIGKILL);
                libc::waitpid(pid, &mut status, 0);
            }
            let (name, limit) = (test.name, child_deadline());
            return Err(format!(
                "grouped fixture: child for test `{name}` exceeded {limit:?}"
            ));
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[cfg(target_os = "linux")]
fn child_result(status: libc::c_int, test: &TestRun<'_>) -> Result<(), String> {
    if libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0 {
        return Ok(());
    }
    let detail = if libc::WIFSIGNALED(status) {
        format!("signal {}", libc::WTERMSIG(status))
    } else {
        format!("exit {}", libc::WEXITSTATUS(status))
    };
    Err(format!(
        "grouped fixture: child for test `{}` failed ({detail}, fixture {})",
        test.name, test.key
    ))
}
