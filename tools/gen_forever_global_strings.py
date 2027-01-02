#!/usr/bin/env python3
"""Generate the string table of Forever and PTR from the CSV file of the build, or of Wrath from its FrameXML."""

import argparse
import csv
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "crates/sim-data-profile/data/blizzard"
# The source, the output and the name of each client.
PROFILES = {
    "forever": (
        ROOT / "data/blizzard/db2/wowforever-1.60.1.70707/GlobalStrings.csv",
        DATA / "global_strings_wowforever.rs",
        "Forever 1.60.1.70707",
    ),
    "ptr": (
        ROOT / "data/blizzard/db2/ptr-12.1.7.70493/GlobalStrings.csv",
        DATA / "global_strings_ptr.rs",
        "PTR 12.1.7.70493",
    ),
    "wrath": (
        Path.home() / ".cache/wow-ui-sim/blizzard-ui/wrath/FrameXML/GlobalStrings.lua",
        DATA / "global_strings_wrath.rs",
        "Wrath",
    ),
}
ASSIGNMENT = re.compile(r'([A-Za-z_]\w*) = "((?:[^"\\]|\\.)*)";')


def read_lua_strings(source):
    """The texts keep their Lua escapes, as the ones of the CSV files."""
    strings = {}
    for line in source.read_text(encoding="utf-8-sig").splitlines():
        if not line.strip() or line.startswith("--"):
            continue
        found = ASSIGNMENT.fullmatch(line.strip())
        if not found or found[1] in strings:
            raise ValueError(f"{source}: unknown line or duplicate name: {line[:80]!r}")
        strings[found[1]] = found[2]
    return strings


def read_strings(source):
    strings = {}
    with source.open(encoding="utf-8", newline="") as handle:
        reader = csv.DictReader(handle)
        if reader.fieldnames != ["ID", "BaseTag", "TagText_lang", "Flags"]:
            raise ValueError(f"{source}: unexpected GlobalStrings columns")
        for row in reader:
            tag = row["BaseTag"]
            if not tag or tag in strings:
                raise ValueError(f"{source}: empty or duplicate tag {tag!r}")
            strings[tag] = row["TagText_lang"]
    return strings


def rust_string(value):
    # JSON escapes match Rust for this UTF-8 dataset except control \u escapes.
    return json.dumps(value, ensure_ascii=False).replace("\\u00", "\\x")


def generate(source, output, client="Forever 1.60.1.70707", option=""):
    strings = read_lua_strings(source) if source.suffix == ".lua" else read_strings(source)
    lines = [
        f"//! Generated from {client} {source.name}.",
        f"//! Regenerate: python3 tools/gen_forever_global_strings.py{option}",
        "use phf::phf_map;",
        "pub fn get_global_string(name: &str) -> Option<&'static str> {",
        "    GLOBAL_STRINGS.get(name).copied()",
        "}",
        "pub static GLOBAL_STRINGS: phf::Map<&'static str, &'static str> = phf_map! {",
    ]
    lines.extend(f"    {rust_string(tag)} => {rust_string(value)}," for tag, value in sorted(strings.items()))
    lines.append("};")
    output.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"Generated {len(strings)} strings: {output}")
    print(f"Next, for a faster build: wow-cli generate direct-maps {output}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--profile", choices=PROFILES, default="forever")
    parser.add_argument("--source", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    source, output, client = PROFILES[args.profile]
    option = "" if args.profile == "forever" else f" --profile {args.profile}"
    generate(args.source or source, args.output or output, client, option)
