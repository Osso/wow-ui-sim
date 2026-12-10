use wow_ui_sim::font::WowFontSystem;
#[cfg(target_os = "linux")]
use wow_ui_sim::logging;

pub(super) fn time_load_step<T>(name: &str, action: impl FnOnce() -> T) -> T {
    wow_ui_sim::logging::eprintln_elapsed(&format!("[Startup] begin {name}"));
    let started = std::time::Instant::now();
    let result = action();
    wow_ui_sim::logging::eprintln_elapsed(&format!(
        "[Startup] end {name} in {:.2?}",
        started.elapsed()
    ));
    result
}

pub(super) fn print_process_started() {
    eprintln!(
        "[  0.000s] [startup] wow-sim process started pid={}",
        std::process::id()
    );
}

pub(super) fn font_system_for_command(args: &super::Args) -> WowFontSystem {
    if matches!(args.command, Some(super::Commands::LuaErrors)) {
        WowFontSystem::new_without_casc()
    } else {
        WowFontSystem::new()
    }
}

#[cfg(target_os = "linux")]
pub(super) fn apply_resource_limits() {
    let max_cores: usize = std::env::var("WOW_SIM_MAX_CORES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2);
    match limit_cpu_affinity(max_cores) {
        Ok(count) => logging::eprintln_elapsed(&format!("Resource limits: {count} CPU core(s)")),
        Err(error) => logging::eprintln_elapsed(&format!("Resource affinity failed: {error}")),
    }
}

#[cfg(target_os = "linux")]
fn read_cpu_affinity() -> std::io::Result<libc::cpu_set_t> {
    let mut mask = unsafe { std::mem::zeroed() };
    let result =
        unsafe { libc::sched_getaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &mut mask) };
    if result != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(mask)
}

#[cfg(target_os = "linux")]
fn set_cpu_affinity(mask: &libc::cpu_set_t) -> std::io::Result<()> {
    let result =
        unsafe { libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), mask) };
    if result != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn available_cpus(mask: &libc::cpu_set_t) -> impl DoubleEndedIterator<Item = usize> + '_ {
    (0..libc::CPU_SETSIZE as usize).filter(move |cpu| unsafe { libc::CPU_ISSET(*cpu, mask) })
}

#[cfg(target_os = "linux")]
fn limit_cpu_affinity(max_cores: usize) -> std::io::Result<usize> {
    let inherited = read_cpu_affinity()?;
    let cpus: Vec<_> = available_cpus(&inherited).take(max_cores).collect();
    let mut mask = unsafe { std::mem::zeroed() };
    for &cpu in &cpus {
        unsafe { libc::CPU_SET(cpu, &mut mask) };
    }
    set_cpu_affinity(&mask)?;
    Ok(cpus.len())
}

#[cfg(all(test, target_os = "linux"))]
#[test]
fn resource_limit_preserves_inherited_cpu_affinity() {
    std::thread::spawn(|| {
        let allowed = read_cpu_affinity().unwrap();
        let cpu = available_cpus(&allowed).next_back().unwrap();
        let mut mask = unsafe { std::mem::zeroed() };
        unsafe { libc::CPU_SET(cpu, &mut mask) };
        set_cpu_affinity(&mask).unwrap();
        assert_eq!(limit_cpu_affinity(2).unwrap(), 1);
        let actual = read_cpu_affinity().unwrap();
        assert_eq!(available_cpus(&actual).collect::<Vec<_>>(), [cpu]);
    })
    .join()
    .unwrap();
}

#[cfg(not(target_os = "linux"))]
pub(super) fn apply_resource_limits() {
    // Linux builds pin CPU usage; other platforms currently run unconstrained.
}
