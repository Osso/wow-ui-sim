#!/usr/bin/env python3
"""Places for heavy work on this machine: build places for Cargo, run places for tests and pictures.

A place is a locked file. The lock ends with the process that took it, so nothing must be cleaned up.
Work without a place waits. A place is given only while the machine has 6 GiB of memory available.
The setting ~/.config/wow-ui-sim/places.json changes the numbers, for example {"build": 2, "run": 4}.
Default: 1 build place and 4 run places.
A measurement that runs one sealed program at a time takes its run place before the workload lock.
A test runner holds the workload lock while it waits for a run place. So "run" is at least 2, and fewer
measurements than run places may run or wait at the same time; with as many, all would wait for ever.
Do not wrap an asynchronous build: the launcher worker takes its own place.
"""
import argparse
from contextlib import contextmanager, nullcontext
import fcntl
import json
import os
from pathlib import Path
import subprocess
import sys
import time

# 12 -> 6 GiB by user decision (2026-12-23).
MIN_MEM_AVAILABLE_GIB = 6
LOWEST = {"build": 1, "run": 2}
DEFAULTS = {"build": 1, "run": 4, "folder": "/tmp"}
POLL_SECONDS = 1


def read_settings():
    path = Path(os.environ.get("WOW_UI_SIM_PLACES", Path.home() / ".config/wow-ui-sim/places.json"))
    settings = dict(DEFAULTS, **(json.loads(path.read_text()) if path.exists() else {}))
    unknown = settings.keys() - DEFAULTS.keys()
    if unknown or not all(type(settings[kind]) is int and settings[kind] >= lowest for kind, lowest in LOWEST.items()):
        raise ValueError(f"{path}: build must be a whole number from 1, run from 2; unknown names: {sorted(unknown)}")
    return settings


def place_files(kind):
    settings = read_settings()
    folder = Path(settings["folder"])
    # The first build place is the compile lock that scripts took before the launcher did.
    names = {"build": "wow-ui-sim-compile", "run": "wow-ui-sim-run"}
    return [folder / (names[kind] + (f"-{number}" if number > 1 else "") + ".lock")
            for number in range(1, settings[kind] + 1)]


def mem_available_bytes():
    for line in Path("/proc/meminfo").read_text().splitlines():
        if line.startswith("MemAvailable:"):
            return int(line.split()[1]) * 1024
    raise ValueError("MemAvailable missing from /proc/meminfo")


def enough_memory():
    return mem_available_bytes() >= MIN_MEM_AVAILABLE_GIB * 1024**3


def lock_free_file(files):
    """An open locked file, or None when all are locked."""
    for path in files:
        stream = open(path, "a")
        try:
            fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return stream
        except BlockingIOError:
            stream.close()
    return None


RUN_PLACE = "WOW_UI_SIM_HAS_RUN_PLACE"


@contextmanager
def place(kind):
    """Wait for a place of this kind and hold it for the time of the block."""
    files = place_files(kind)
    told = False
    while not (stream := lock_free_file(files) if enough_memory() else None):
        if not told:
            print(f"waits for a {kind} place ({', '.join(map(str, files))}) "
                  f"and {MIN_MEM_AVAILABLE_GIB} GiB of available memory", file=sys.stderr, flush=True)
            told = True
        time.sleep(POLL_SECONDS)
    with stream:
        yield Path(stream.name)


def sealed_run_place():
    """A sequential measurement already holds a place while it takes the workload lock."""
    return nullcontext() if RUN_PLACE in os.environ else place("run")


def main(argv=None):
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("kind", choices=("build", "run"), help="the kind of place that COMMAND needs")
    parser.add_argument("command", nargs="+", metavar="-- COMMAND")
    args = parser.parse_args(argv)
    with place(args.kind):
        env = dict(os.environ)
        if args.kind == "run":
            env[RUN_PLACE] = "1"
        return subprocess.call(args.command, env=env)


if __name__ == "__main__":
    sys.exit(main())
