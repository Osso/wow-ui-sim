#!/usr/bin/env python3
"""Count the globals that Wrath vendor code calls and that a running program does not have.

1. wrath_missing_globals.py lua --ui DIR > scan.lua
2. wow-sim --no-addons --no-saved-vars --exec-lua @scan.lua dump-tree --filter NoSuchFrame > scan.log 2>&1
3. wrath_missing_globals.py report --ui DIR --log scan.log

DIR holds FrameXML and AddOns, for example ~/.cache/wow-ui-sim/blizzard-ui/wrath.
The scan is textual: it can contain dead vendor code and false names.
"""
import argparse
import re
from collections import defaultdict
from pathlib import Path

COMMENT = re.compile(r"--\[\[.*?\]\]|--[^\n]*|<!--.*?-->", re.S)
STRING = re.compile(r'"(?:[^"\\\n]|\\.)*"')
CALL = re.compile(r'(?<![\w.:"\\])([A-Z][A-Za-z_0-9]*)\s*\(')
DEFINITIONS = (
    re.compile(r"function\s+([A-Za-z_]\w*)\s*\("),
    re.compile(r"(?m)^\s*(?:local\s+)?([A-Za-z_]\w*)\s*=\s*"),
)
MARK = "WRATH_MISSING_GLOBAL"


def read_source(path):
    text = path.read_text(errors="replace")
    text = COMMENT.sub(lambda match: "\n" * match.group().count("\n"), text)
    return STRING.sub('""', text) if path.suffix.lower() == ".lua" else text


def called_globals(root):
    """Map each global that no vendor file defines to its first call site."""
    calls, defined = {}, set()
    for folder in ("FrameXML", "AddOns"):
        for path in sorted((root / folder).rglob("*")):
            if path.suffix.lower() not in (".lua", ".xml"):
                continue
            text = read_source(path)
            for pattern in DEFINITIONS:
                defined.update(pattern.findall(text))
            for match in CALL.finditer(text):
                line = text.count("\n", 0, match.start()) + 1
                calls.setdefault(match.group(1), f"{path.name}:{line}")
    return {name: site for name, site in calls.items() if name not in defined}


def print_lua(calls):
    print("for name in ([[" + "\n".join(sorted(calls)) + ']]):gmatch("%S+") do')
    print(f'  if _G[name] == nil then print("{MARK} " .. name) end')
    print("end")
    print(f'print("{MARK}_DONE")')


def print_report(calls, log):
    lines = log.read_text(errors="replace").splitlines()
    if f"{MARK}_DONE" not in lines:
        raise SystemExit("the log has no complete scan")
    missing = {line.split()[1] for line in lines if line.startswith(MARK + " ")}
    by_file = defaultdict(list)
    for name in sorted(missing):
        by_file[calls[name].split(":")[0]].append(name)
    print(f"{len(missing)} of {len(calls)} called globals are missing")
    for file, names in sorted(by_file.items(), key=lambda item: -len(item[1])):
        print(f"{len(names):4} {file}: {' '.join(names)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("mode", choices=("lua", "report"))
    parser.add_argument("--ui", type=Path, required=True)
    parser.add_argument("--log", type=Path)
    options = parser.parse_args()
    calls = called_globals(options.ui)
    if options.mode == "lua":
        print_lua(calls)
    elif options.log is None:
        parser.error("report needs --log")
    else:
        print_report(calls, options.log)


if __name__ == "__main__":
    main()
