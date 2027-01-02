#!/usr/bin/env python3
"""Tell whether this computer has room for one more build or test run.

It tests the free memory, the load and the free disk. A project with a memory limit (/run/pi-project/cgroup) also needs
this memory below its limit. The file ~/.config/wow-ui-sim/build-permits holds one shell pattern in each line: only an
ID that matches a line may start. Without the file nothing may start.
Exit 0: there is room. Exit 1: no room, with the reason.
"""
import argparse
import fnmatch
import os
from pathlib import Path
import shutil
import sys

import places

PERMITS = Path.home() / ".config/wow-ui-sim/build-permits"
PROJECT = Path("/run/pi-project/cgroup")
MIN_DISK_FREE_GIB = 50


def has_permit(name):
    try:
        patterns = PERMITS.read_text().split()
    except FileNotFoundError:
        return False
    return any(fnmatch.fnmatchcase(name, pattern) for pattern in patterns)


def project_memory_left():
    """Bytes below the memory limit of the project, or None without a limit."""
    try:
        limit = (PROJECT / "memory.high").read_text().strip()
        stat = dict(line.split() for line in (PROJECT / "memory.stat").read_text().splitlines())
    except FileNotFoundError:
        return None
    if limit == "max":
        return None
    # The kernel can free the page cache and slab_reclaimable.
    return int(limit) - int(stat["anon"]) - int(stat["kernel"]) + int(stat["slab_reclaimable"])


def refusal(name):
    """The reason why `name` may not start now, or None."""
    if not has_permit(name):
        return f"{PERMITS} does not allow {name}; to allow it, add a line with this name or a pattern, * for all"
    needed = places.MIN_MEM_AVAILABLE_GIB * 1024**3
    left = project_memory_left()
    if not places.enough_memory() or left is not None and left < needed:
        return f"less than {places.MIN_MEM_AVAILABLE_GIB} GiB of memory are free"
    load, processors = os.getloadavg()[0], os.cpu_count()
    if load >= processors:
        return f"the load {load:.0f} is not below the {processors} processors"
    free = shutil.disk_usage(Path.home()).free // 1024**3
    if free < MIN_DISK_FREE_GIB:
        return f"{free} GiB of disk are free, {MIN_DISK_FREE_GIB} are needed"
    return None


def check(name):
    if reason := refusal(name):
        raise ValueError(f"capacity refused: {reason}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("id", help="the name of the build or run, for the permit file")
    reason = refusal(parser.parse_args().id)
    print(reason or "there is room")
    return 1 if reason else 0


if __name__ == "__main__":
    sys.exit(main())
