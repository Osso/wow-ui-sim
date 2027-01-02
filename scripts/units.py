#!/usr/bin/env python3
"""Named commands that run on without their caller.

A unit has the state file UNIT.unit.json (start, process, exit code, CPU), the log UNIT.unit.log and the lock file
UNIT.unit.lock in one folder. Its supervisor leads an own session and holds the lock while it lives. So a taken lock
proves that the recorded process is still this unit, and not a later process with the same number.
"""
import contextlib
import fcntl
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

STATE_SUFFIX = ".unit.json"
# A stopped build still writes its records and releases its slot.
STOP_SECONDS = 60


class SupervisorLost(ValueError):
    """The supervisor exited without recording the child's exit or a start marker."""


def read_state(state):
    try:
        return json.loads(Path(state).read_text())
    except (FileNotFoundError, json.JSONDecodeError):
        return {}


def write_state(state, record):
    temporary = Path(f"{state}.tmp")
    temporary.write_text(json.dumps(record))
    temporary.replace(state)


def launch(folder, unit, argv, started=None):
    """Start argv without waiting for its end. With `started`, wait until argv made that file."""
    folder = Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    state = folder / (unit + STATE_SUFFIX)
    with open(state, "x") as file:  # A unit name is used once.
        json.dump({"start_ns": time.time_ns()}, file)
    with open(folder / f"{unit}.unit.log", "ab") as log:
        supervisor = subprocess.Popen(
            [sys.executable, str(Path(__file__).resolve()), str(state), "--", *argv],
            stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True)
    while started is not None and not Path(started).exists():
        gone = supervisor.poll() is not None
        record = read_state(state)
        if "end_ns" in record:
            raise ValueError(f"unit {unit} failed before worker entry: exit code {record.get('returncode')}")
        if gone:
            raise SupervisorLost(f"unit {unit} lost: supervisor exit code {supervisor.returncode} "
                                 "without a child exit record")
        time.sleep(0.05)


def lock_path(state):
    return Path(str(state).removesuffix(".json") + ".lock")


def supervise(state, argv):
    """Run argv at low priority and record its end."""
    with contextlib.suppress(PermissionError):  # Osso Kernel has no priorities.
        os.nice(10)
    # A stop goes to the whole group. The supervisor stays to record the end.
    signal.signal(signal.SIGTERM, lambda *_: None)
    with open(lock_path(state), "w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        record = dict(read_state(state), pid=os.getpid())
        write_state(state, record)
        child = subprocess.Popen(argv)
        # wait4 counts the CPU of every descendant that was waited for.
        _, status, usage = os.wait4(child.pid, 0)
        child.returncode = os.waitstatus_to_exitcode(status)
        write_state(state, dict(record, end_ns=time.time_ns(), returncode=child.returncode,
                                cpu_ns=round((usage.ru_utime + usage.ru_stime) * 1e9)))
    return child.returncode


def is_supervised(state):
    """Whether the recorded process lives and is still the supervisor of this unit."""
    try:
        with open(lock_path(state)) as lock:
            fcntl.flock(lock, fcntl.LOCK_SH | fcntl.LOCK_NB)
    except FileNotFoundError:
        return False
    except BlockingIOError:
        return True
    return False


def sub_state(state):
    """`running`, `exited`, or `failed` when the supervisor died without recording an exit."""
    record = read_state(state)
    if "end_ns" in record:
        return "exited"
    if "pid" in record and not is_supervised(state):
        # It can have recorded the end after the first look.
        return "exited" if "end_ns" in read_state(state) else "failed"
    return "running"


def signal_group(pid, number):
    """Send the signal to the group of the unit; 0 only asks. False: no process is left."""
    try:
        os.killpg(pid, number)
    except ProcessLookupError:
        return False
    return True


def stop(state, seconds=STOP_SECONDS):
    """End every process of the unit. False: the unit did not run."""
    if sub_state(state) != "running":
        return False
    record = read_state(state)
    if "pid" not in record:
        raise ValueError(f"{state}: the unit starts just now; ask again")
    signal_group(record["pid"], signal.SIGTERM)
    # The number of a group is not used again while it has a process.
    deadline = time.monotonic() + seconds
    while signal_group(record["pid"], 0):
        if time.monotonic() >= deadline:
            signal_group(record["pid"], signal.SIGKILL)
            break
        time.sleep(0.05)
    return True


def main(argv):
    if argv in (["--help"], ["-h"]):
        print(f"{__doc__}\nUsage: units.py STATE_FILE -- COMMAND...   (the supervisor; launch() starts it)")
        return 0
    if len(argv) < 3 or argv[1] != "--":
        raise SystemExit("usage: units.py STATE_FILE -- COMMAND...")
    return supervise(Path(argv[0]), argv[2:])


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
