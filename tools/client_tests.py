#!/usr/bin/env python3
"""Build and run named tests of one client, and compare the reds with tests/known-reds.tsv.

A name is the path of a test (module::test) or its last part. All tests run only with --release.

A test runs in a process with up to 14 others of its program. A test that does not pass there runs again
alone, and that result counts. Exit 1: a red that is not in the list, or a line of the list that is not red.
The tests get the UI files of this client from the user's cache; --sync downloads them first.
Results in OUT: report.md (names and short messages) and results.tsv. Complete logs stay in OUT/logs."""
import argparse
import json
import os
import re
import signal
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
KNOWN_REDS = ROOT / "tests/known-reds.tsv"
CLIENTS = ("retail", "ptr", "wowforever", "mists", "era", "anniversary", "wrath")
PREFORK_CLIENTS = ("retail", "mists")
# The downloads that the tests of a client need: parts of `wow-cli casc`.
SYNC = {client: ["sync-blizzard-ui"] for client in CLIENTS}
for mainline in ("retail", "ptr"):
    SYNC[mainline].append("sync-dungeon-score-rarity")
BATCH = 15
BATCH_SECONDS, TEST_SECONDS, PREFORK_SECONDS = 1800, 600, 7200
PREFORK = "prefork_full_ui"  # own main: all cases fork from one loaded UI
OWN_MAIN = "frame_positions"  # own main without --list: one process runs all checks
# Other processes would change the result of these tests.
ALONE = re.compile(r"_perf::|_stays?_under_budget|host_call_depth|original_quest_(?:detail|list)_text_renders|the_login_names_no_unknown_function"
                   r"|\b(?:callback_warnings|cooldown_probes|patch_4_3_4_session_clock|gc_pacing|rilua_rows|workload_gate|timeout_reexec|execution_budget)::")
SKIP = re.compile(r"(?i)\bskip(?:ping|ped)\b(?! *[:=]? *0\b)")
RESULT_LINE = re.compile(r"(?m)^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED)$")


@dataclass
class Result:
    passed: bool
    seconds: float
    message: str = ""


@dataclass
class Run:
    """The programs of one client and the results so far; a key is "program test"."""
    programs: dict
    environment: dict
    logs: Path
    results: dict = field(default_factory=dict)
    skips: dict = field(default_factory=dict)


# --- build ---

def cargo_test_call(client):
    prefork = ",prefork-full-ui" if client in PREFORK_CLIENTS else ""
    return ["cargo", "test", "--no-run", "--locked", "--message-format=json", "--workspace", "--exclude", "wow-ui-sim-dylib",
            "--exclude", "iced-dynamic", "--tests", "--bins", "--no-default-features",
            "--features", f"sound,gui,casc,tools,client-{client},optional-tests{prefork}"]


def program_name(target):
    name = target["name"].replace("-", "_")
    return f"{name}_unit" if target["kind"] == ["bin"] else name


def test_programs(records):
    """From Cargo's messages: {program: file} of the test programs, the file of the plain wow-cli, and the folders of the shared libraries."""
    programs, wow_cli, libraries = {}, None, set()
    for line in records.splitlines():
        record = json.loads(line) if line.startswith("{") else {}
        if record.get("reason") != "compiler-artifact":
            continue
        libraries.update(str(Path(name).parent) for name in record["filenames"] if name.endswith(".so"))
        if not record.get("executable"):
            continue
        if record["profile"]["test"]:
            name = program_name(record["target"])
            if programs.setdefault(name, record["executable"]) != record["executable"]:
                sys.exit(f"STOP: two test programs have the name {name}")
        elif record["target"]["name"] == "wow-cli":
            wow_cli = record["executable"]
    return programs, wow_cli, sorted(libraries)


def build(client):
    done = subprocess.run(cargo_test_call(client), cwd=ROOT, stdout=subprocess.PIPE, text=True)
    if done.returncode:
        sys.exit(f"STOP: the build of {client} failed, exit {done.returncode}")
    programs, wow_cli, libraries = test_programs(done.stdout)
    if not programs or not wow_cli:
        sys.exit("STOP: Cargo named no test programs or no wow-cli")
    return programs, wow_cli, libraries


def data_folder(out):
    """An empty data folder: the tests start from the same settings on each machine."""
    folder = out / "data"
    folder.mkdir()
    return folder


def test_environment(libraries, data):
    """Without settings of the caller for the simulator, except the font for a machine without game fonts, and with the shared libraries of the build."""
    sysroot = subprocess.run(["rustc", "--print", "sysroot"], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()
    libraries = [*libraries, *Path(sysroot).glob("lib/rustlib/*/lib")]
    kept = {key: value for key, value in os.environ.items() if not key.startswith("WOW_") or key == "WOW_SIM_FALLBACK_FONT"}
    return {**kept, "XDG_DATA_HOME": str(data), "LD_LIBRARY_PATH": ":".join(map(str, libraries)),
            "RUST_BACKTRACE": "0", "RUST_TEST_NOCAPTURE": "1"}


# --- run ---

def run_process(run, name, call, limit):
    """Exit code (None after the time limit) and output of one test process."""
    log = run.logs / f"{name}.log"
    with open(log, "w") as output:
        process = subprocess.Popen(call, cwd=ROOT, env=run.environment, stdout=output, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            code = process.wait(timeout=limit)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
            code = None
    return code, log.read_text(errors="replace")


def listed_tests(run, program):
    def names(*more):
        done = subprocess.run([run.programs[program], "--list", *more], cwd=ROOT, env=run.environment, capture_output=True, text=True)
        if done.returncode:
            sys.exit(f"STOP: {program} --list: exit {done.returncode}: {done.stderr[-400:]}")
        return re.findall(r"(?m)^(\S+): test$", done.stdout)
    ignored = set() if program == PREFORK else set(names("--ignored"))
    return [name for name in names() if name not in ignored]


def short_message(code, text):
    """The first panic, or how the process ended."""
    if code is None:
        return "stopped at the time limit"
    panic = re.search(r"panicked at [^\n]*\n([^\n]*(?:\n(?!note:)[^\n]+){0,2})", text)
    return " / ".join(panic[1].split("\n"))[:300] if panic else f"exit {code}, no panic message"


def key_of(program, test):
    """The number of an integration program can change with its source files, so it is not part of the key."""
    return f"{re.sub(r'^integration_[0-9]+$', 'integration', program)} {test}"


def file_name(text):
    return re.sub(r"[^A-Za-z0-9_.-]+", "_", text)[-170:]


def note_skips(run, program, test, text):
    """A test that says that it skipped its work is no proof."""
    for line in text.splitlines():
        if start := re.match(r"test (\S+)(?: - should panic)? \.\.\. (.*)", line):
            test, line = start.groups()
        if SKIP.search(line) and "[Startup]" not in line:
            run.skips.setdefault(key_of(program, test), line.strip()[:200])


def run_alone(run, program, test):
    call = [run.programs[program], "--exact", test, "--test-threads=1"]
    started = time.monotonic()
    code, text = run_process(run, file_name(f"{program}_{test}"), call, TEST_SECONDS)
    passed = code == 0 and re.search(r"\b1 passed", text) is not None
    run.results[key_of(program, test)] = Result(passed, time.monotonic() - started, "" if passed else short_message(code, text))
    note_skips(run, program, test, text)


def run_batch(run, number, program, tests):
    started = time.monotonic()
    code, text = run_process(run, f"batch-{number:05}", [run.programs[program], "--exact", *tests, "--test-threads=1"], BATCH_SECONDS)
    passed = {test for test, result in RESULT_LINE.findall(text) if result == "ok"}
    if code == 0 and f"test result: ok. {len(tests)} passed; 0 failed" in text:
        passed = set(tests)  # the output of a test can hide its result line
    note_skips(run, program, f"batch {number}", text)
    seconds = (time.monotonic() - started) / len(tests)
    for test in tests:
        if test in passed:
            run.results[key_of(program, test)] = Result(True, seconds)
        else:
            run_alone(run, program, test)


def run_prefork(run, tests):
    started = time.monotonic()
    code, text = run_process(run, PREFORK, [run.programs[PREFORK], "--test-threads", "2"], PREFORK_SECONDS)
    found = dict(RESULT_LINE.findall(text))
    seconds = (time.monotonic() - started) / max(len(found), 1)
    for test in tests:
        if test not in found:
            run.results[key_of(PREFORK, test)] = Result(False, 0, f"did not run: {short_message(code, text)}")
        elif found[test] == "ok":
            run.results[key_of(PREFORK, test)] = Result(True, seconds)
        else:
            run_alone(run, PREFORK, test)


def run_own_main(run):
    started = time.monotonic()
    code, text = run_process(run, OWN_MAIN, [run.programs[OWN_MAIN]], BATCH_SECONDS)
    passed = code == 0 and any(result == "ok" for _, result in RESULT_LINE.findall(text))
    run.results[key_of(OWN_MAIN, "all")] = Result(passed, time.monotonic() - started, "" if passed else short_message(code, text))


def batches(tests_of):
    return [(program, tests[start:start + BATCH]) for program, tests in tests_of.items() for start in range(0, len(tests), BATCH)]


def named_tests(tests_of, names):
    """The tests with one of the names. A name that no program has stops the run."""
    def matches(test, name):
        return test == name or test.endswith(f"::{name}")
    chosen = {program: [test for test in tests if any(matches(test, name) for name in names)] for program, tests in tests_of.items()}
    found = [test for tests in chosen.values() for test in tests]
    if absent := [name for name in names if not any(matches(test, name) for test in found)]:
        sys.exit(f"STOP: no test has the name {', '.join(absent)}")
    return chosen


def run_named(run, jobs, names):
    """Each named test in its own process."""
    chosen = named_tests({program: listed_tests(run, program) for program in sorted(run.programs) if program != OWN_MAIN}, names)
    tests = [(program, test) for program, tests in chosen.items() for test in tests]
    with ThreadPoolExecutor(jobs) as pool:
        list(pool.map(lambda item: run_alone(run, *item), [item for item in tests if not ALONE.search(item[1])]))
    for program, test in tests:
        if ALONE.search(test):
            run_alone(run, program, test)


def run_all(run, jobs):
    tests_of = {program: listed_tests(run, program) for program in sorted(run.programs) if program != OWN_MAIN}
    for program, tests in tests_of.items():
        print("NAMES", program, len(tests), flush=True)
        if program.startswith("integration_") and not tests:
            sys.exit(f"STOP: {program} has no tests")
    prefork = tests_of.pop(PREFORK, [])
    alone = [(program, test) for program, tests in tests_of.items() for test in tests if ALONE.search(test)]
    together = batches({program: [test for test in tests if not ALONE.search(test)] for program, tests in tests_of.items()})
    with ThreadPoolExecutor(jobs) as pool:
        list(pool.map(lambda item: run_batch(run, item[0], *item[1]), enumerate(together)))
    print("together:", len(run.results), "tests", flush=True)
    for program, test in alone:
        run_alone(run, program, test)
    run_own_main(run)
    if prefork:
        run_prefork(run, prefork)


# --- compare ---

def known_reds(text, client):
    """{key: reason} of one client. Columns: client, program, test, reason."""
    known = {}
    for number, line in enumerate(text.splitlines(), 1):
        if not line or line.startswith("#"):
            continue
        columns = line.split("\t")
        if len(columns) != 4 or columns[0] not in CLIENTS or not all(columns):
            sys.exit(f"STOP: {KNOWN_REDS.name} line {number}: client, program, test and reason, with tabs between them")
        if columns[0] == client:
            known[f"{columns[1]} {columns[2]}"] = columns[3]
    return known


def compare(results, known):
    """New reds, known reds that pass now, and known reds that no program has."""
    reds = {key for key, result in results.items() if not result.passed}
    return sorted(reds - known.keys()), sorted((known.keys() & results.keys()) - reds), sorted(known.keys() - results.keys())


def report(client, run, known):
    new, green, absent = compare(run.results, known)
    reds = sum(not result.passed for result in run.results.values())
    lines = [f"# {client}: {'RED' if new or green or absent else 'as expected'}", "",
             f"{len(run.results)} tests, {reds} red, {len(known)} in the list of known reds, {len(run.skips)} say that they skipped work.", ""]
    for title, keys, text_of in (("New reds", new, lambda key: run.results[key].message),
                                 ("Known reds that pass now: remove the line", green, known.get),
                                 ("Known reds without a test of this name: correct the line", absent, known.get),
                                 ("Skipped work, not a proof", sorted(run.skips), run.skips.get)):
        if keys:
            lines += [f"## {title} ({len(keys)})", "", *(f"- `{key}`: {text_of(key)}" for key in keys), ""]
    return "\n".join(lines), bool(new or green or absent)


def write_results(folder, run):
    rows = [f"{'PASS' if result.passed else 'FAIL'}\t{result.seconds:.1f}\t{key}\t{result.message}" for key, result in sorted(run.results.items())]
    (folder / "results.tsv").write_text("\n".join(rows) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("client", choices=CLIENTS)
    parser.add_argument("names", nargs="*", metavar="NAME", help="test to run: module::test or its last part")
    parser.add_argument("--release", action="store_true", help="run all tests: only as the gate of a release and in the weekly workflow")
    parser.add_argument("--out", type=Path, required=True, help="new folder for the results")
    parser.add_argument("--jobs", type=int, default=4, help="test processes at the same time (default 4)")
    parser.add_argument("--sync", action="store_true", help="download the UI files and the score colours of the client into the user's cache first")
    options = parser.parse_args()
    if bool(options.names) == options.release:
        parser.error("give the names of the tests, or --release for all tests")
    known = known_reds(KNOWN_REDS.read_text(), options.client)
    logs = options.out.resolve() / "logs"
    logs.mkdir(parents=True)
    programs, wow_cli, libraries = build(options.client)
    run = Run(programs, test_environment(libraries, data_folder(options.out.resolve())), logs)
    if options.sync:
        for part in SYNC[options.client]:
            subprocess.run([wow_cli, "casc", part], cwd=ROOT, env=run.environment, check=True)
    if options.release:
        run_all(run, options.jobs)
    else:
        run_named(run, options.jobs, options.names)
        known = {key: reason for key, reason in known.items() if key in run.results}
    text, failed = report(options.client, run, known)
    (options.out / "report.md").write_text(text)
    write_results(options.out, run)
    print(text)
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
