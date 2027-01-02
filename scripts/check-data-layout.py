#!/usr/bin/env python3
"""Fail if a tracked file of a data folder is outside the folders by origin.

`data/` and each `crates/*/data/` hold only `blizzard/`, `third-party/<project>/` and
`project/`. Each third-party folder has a README.md that states the license.
See docs/data-origin.md.
"""

import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PLACE = re.compile(r"(?:data|crates/[^/]+/data)/(?:(?:blizzard|project)/|(third-party/[^/]+)/).+")


def problems(files):
    data = [path for path in files if re.match(r"(?:crates/[^/]+/)?data/", path)]
    found = [f"{path}: outside blizzard/, third-party/<project>/ and project/" for path in data if not PLACE.fullmatch(path)]
    folders = {path[: match.end(1)] for path in data if (match := PLACE.fullmatch(path)) and match[1]}
    return found + [f"{folder}: no README.md with the license" for folder in sorted(folders) if f"{folder}/README.md" not in data]


def main():
    argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter).parse_args()
    listed = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, check=True, capture_output=True, text=True).stdout
    found = problems(listed.split("\0")[:-1])
    print("\n".join(found) or "data layout: ok")
    return bool(found)


if __name__ == "__main__":
    sys.exit(main())
