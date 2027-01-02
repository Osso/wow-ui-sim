#!/usr/bin/env python3
"""Generate each client's GlobalStrings screen flags from its DB2 CSV export.

A data file lists only the names whose `Flags & 3` is not 1 (Game only). The CSV
tags must cover exactly the keys of the client's committed PHF table. The Era
export (1.15.9.70003, 1.35 MB) is not committed, so its path is an argument:

    python3 tools/gen_global_strings_flags.py ERA_GLOBAL_STRINGS_CSV

Retail merges the guild/Discord subset from 12.1.5.70783 into its 70448 base:
13 new tags, and the one overlapping tag must agree on text and Flags.
"""

import csv
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DB2 = ROOT / "data/blizzard/db2"
DATA = ROOT / "crates/sim-data-profile/data/blizzard"
OUTPUT = DATA / "global_strings_flags"

# Client: (PHF table, CSV exports under data/blizzard/db2). Era takes its CSV as argument.
CLIENTS = {
    "retail": (
        "global_strings_retail.rs",
        (
            "retail-12.1.5.70448/GlobalStrings.csv",
            "retail-12.1.5.70783/GlobalStrings-guild-discord-subset.csv",
        ),
    ),
    "ptr": ("global_strings_ptr.rs", ("ptr-12.1.7.70493/GlobalStrings.csv",)),
    "wowforever": (
        "global_strings_wowforever.rs",
        ("wowforever-1.60.1.70707/GlobalStrings.csv",),
    ),
    "mists": ("global_strings_mists.rs", ("mists-5.5.4.70268/GlobalStrings.csv",)),
    "era": ("global_strings_classic.rs", ()),
}
ERA_LABEL = "era-1.15.9.70003/GlobalStrings.csv (not committed)"


def read_rows(source):
    rows = {}
    with source.open(encoding="utf-8", newline="") as handle:
        reader = csv.DictReader(handle)
        if reader.fieldnames != ["ID", "BaseTag", "TagText_lang", "Flags"]:
            raise ValueError(f"{source}: unexpected GlobalStrings columns")
        for row in reader:
            tag = row["BaseTag"]
            if not tag or tag in rows:
                raise ValueError(f"{source}: empty or duplicate tag {tag!r}")
            rows[tag] = (row["TagText_lang"], int(row["Flags"]))
    return rows


def merge_rows(base, subset):
    merged = dict(base)
    for tag, value in subset.items():
        existing = merged.get(tag)
        if existing is not None and existing != value:
            raise ValueError(f"subset row disagrees with base row for {tag!r}")
        merged[tag] = value
    return merged


def phf_keys(table):
    """The keys of a `phf_map!` table ("KEY" => …) or of direct data (("KEY", …))."""
    keys = set()
    source = (DATA / table).read_text(encoding="utf-8")
    for match in re.finditer(r'^\s*\(?"((?:[^"\\]|\\.)*)"(?:\s*=>|, ")', source, re.M):
        keys.add(json.loads(f'"{match.group(1)}"'))
    return keys


def merged_rows(table, sources):
    merged = {}
    for source in sources:
        merged = merge_rows(merged, read_rows(source))
    keys = phf_keys(table)
    if set(merged) != keys:
        missing = sorted(keys - set(merged))[:5]
        extra = sorted(set(merged) - keys)[:5]
        raise ValueError(f"{table}: CSV tags != PHF keys ({missing=}, {extra=})")
    return merged


def header_line(source, label):
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    return f"# {label} SHA256 {digest}"


def generate(client, table, sources, labels):
    rows = merged_rows(table, sources)
    lines = ["# tools/gen_global_strings_flags.py: NAME<tab>Flags&3, rows that are not 1."]
    lines.extend(header_line(source, label) for source, label in zip(sources, labels))
    lines.extend(
        f"{tag}\t{flags & 3}" for tag, (_, flags) in sorted(rows.items()) if flags & 3 != 1
    )
    output = OUTPUT / f"{client}.tsv"
    output.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{output}: {len(lines) - 1 - len(sources)} of {len(rows)} rows")


def main(era_csv):
    OUTPUT.mkdir(exist_ok=True)
    for client, (table, names) in CLIENTS.items():
        sources = [DB2 / name for name in names] or [era_csv]
        generate(client, table, sources, names or (ERA_LABEL,))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: gen_global_strings_flags.py ERA_GLOBAL_STRINGS_CSV")
    main(Path(sys.argv[1]))
