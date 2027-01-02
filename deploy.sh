#!/usr/bin/env python3
"""Link ~/bin/full-suite to the controller of this checkout; no simulator build or restart."""

from pathlib import Path

source = Path(__file__).resolve().parent / "tools/full_suite.py"
target = Path.home() / "bin/full-suite"
target.parent.mkdir(parents=True, exist_ok=True)
target.unlink(missing_ok=True)
target.symlink_to(source)
print(target)
