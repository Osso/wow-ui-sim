"""Inspect the linked PTR test binaries, then run their tests that depend on the platform."""

import json
import os
from pathlib import Path
import re
import subprocess
import sys

NATIVE_TESTS = "intl_native::tests::"
# Test filter -> proof log. The bytecode cache reads and replaces its pack file
# with code of its own for Windows.
TEST_LOGS = {
    NATIVE_TESTS: "ptr-icu-tests.txt",
    "loader::bytecode_cache::tests::": "bytecode-cache-tests.txt",
}
FRONT_END = "sim_gui"


def read_test_binaries(build_log):
    """Library name -> test binary, for the parts of the simulator core."""
    executables = {}
    for line in build_log.read_text(encoding="utf-8-sig").splitlines():
        event = json.loads(line)
        target = event.get("target", {})
        if (
            event.get("reason") == "compiler-artifact"
            and "lib" in target.get("kind", [])
            and target.get("name") != FRONT_END
            and target.get("test") is not False
            and event.get("profile", {}).get("test")
            and event.get("executable")
        ):
            executables[target["name"]] = Path(event["executable"]).resolve(strict=True)
    if not executables:
        raise RuntimeError("No simulator library test binary in the build log")
    return executables


def run_capture(argv, timeout):
    result = subprocess.run(
        [str(arg) for arg in argv],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=timeout,
        check=False,
    )
    print(result.stdout, end="", flush=True)
    return result


def find_dumpbin():
    vswhere = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft Visual Studio/Installer/vswhere.exe"
    result = run_capture(
        [vswhere, "-latest", "-products", "*", "-requires",
         "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "-find",
         "VC/Tools/MSVC/*/bin/Hostx64/x64/dumpbin.exe"],
        30,
    )
    result.check_returncode()
    paths = result.stdout.strip().splitlines()
    if not paths:
        raise RuntimeError("Visual Studio dumpbin.exe was not found")
    return Path(paths[0]).resolve(strict=True)


def inspect_linkage(executable):
    if sys.platform == "win32":
        command = [find_dumpbin(), "/DEPENDENTS", executable]
    elif sys.platform == "darwin":
        command = ["otool", "-L", executable]
    elif sys.platform.startswith("linux"):
        command = ["ldd", executable]
    else:
        raise RuntimeError(f"Unsupported linkage probe platform: {sys.platform}")
    result = run_capture(command, 30)
    result.check_returncode()
    if sys.platform == "win32":
        if re.search(r"\bicu[^\s]*\.dll\b", result.stdout, re.IGNORECASE):
            raise RuntimeError("ICU DLL import found; Windows must link static ICU")
    else:
        if "libicu" not in result.stdout or "not found" in result.stdout:
            raise RuntimeError("Expected resolvable shared ICU imports")
    return result.stdout


def list_tests(executable, test_filter):
    listing = run_capture([executable, test_filter, "--list"], 30)
    listing.check_returncode()
    return listing.stdout if any(line.endswith(": test") for line in listing.stdout.splitlines()) else ""


def find_tests(executables, test_filter):
    """Each test binary that has tests of the filter -> their list. Several parts of the core can have the same module."""
    found = {path: listing for path in executables.values() if (listing := list_tests(path, test_filter))}
    if not found:
        raise RuntimeError(f"No test binary of {sorted(executables)} has tests of {test_filter!r}")
    return found


def run_tests(executables, test_filter, log):
    found = find_tests(executables, test_filter)
    if test_filter == NATIVE_TESTS:
        Path("ptr-icu-linkage.txt").write_text("".join(map(inspect_linkage, found)), encoding="utf-8")
    output, codes = "", []
    for executable, listing in found.items():
        result = run_capture([executable, test_filter, "--nocapture", "--test-threads=1"], 90)
        output += f"{executable.name}\n{listing}{result.stdout}"
        codes.append(result.returncode)
    Path(log).write_text(output, encoding="utf-8")
    return max(codes, key=abs)


def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: run_ptr_icu_tests.py <cargo-build-jsonl>")
    executables = read_test_binaries(Path(sys.argv[1]))
    codes = {test_filter: run_tests(executables, test_filter, log)
             for test_filter, log in TEST_LOGS.items()}
    if any(codes.values()):
        raise SystemExit(f"Tests failed, exit code by filter: {codes}")


if __name__ == "__main__":
    main()
