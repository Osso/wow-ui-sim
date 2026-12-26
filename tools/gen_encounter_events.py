#!/usr/bin/env python3
"""Generate the Retail and PTR EncounterEvent tables from pinned DB2 CSVs.

Each table has the rows of the client and, apart from them, the SpellMisc icons of
their spells and the rows whose spell has no SpellName record. A full export of the
same build is only needed to rewrite its committed subset.
"""

import argparse
import csv
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "crates/sim-data/data/encounter_events.rs"
# (static name, label, data/db2 prefix, build)
TABLES = (
    ("RETAIL", "Retail", "retail", "12.1.5.70783"),
    ("PTR", "PTR", "ptr", "12.1.7.70493"),
)
# The export names some fields by position only: 004 is field 4 (bit 0 set means
# disabled) and Flags is field 5, the icon mask (clean-room 264).
STATE_COLUMN = "Field_12_0_0_64741_004"
COLUMNS = ("ID", "SpellID", "Severity", STATE_COLUMN, "Flags", "IconFileDataID")
MISC_COLUMNS = ("ID", "DifficultyID", "SpellIconFileDataID", "SpellID")
# table: (kept columns, sort columns with the spell ID first, selection)
SUBSETS = {
    "SpellMisc": (
        MISC_COLUMNS,
        ("SpellID", "DifficultyID"),
        "all difficulties of the spells in EncounterEvent.csv",
    ),
    "SpellName": (
        ("ID",),
        ("ID",),
        "the spells in EncounterEvent.csv that have a record",
    ),
}


def data_dir(prefix, build):
    return ROOT / f"data/db2/{prefix}-{build}"


def subset_path(prefix, build, table):
    return data_dir(prefix, build) / f"{table}-encounter-event-subset.csv"


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_csv(source, columns):
    with source.open(newline="", encoding="utf-8-sig") as handle:
        reader = csv.DictReader(handle)
        if not reader.fieldnames or not set(columns) <= set(reader.fieldnames):
            raise ValueError(f"{source}: missing required columns {columns}")
        yield from reader


def read_rows(source):
    rows = [parse_row(row) for row in read_csv(source, COLUMNS)]
    if not rows or len({row[0] for row in rows}) != len(rows):
        raise ValueError(f"{source}: rows must be nonempty with unique IDs")
    return sorted(rows)


def parse_row(row):
    event, spell, severity, state, icons, icon = (int(row[name]) for name in COLUMNS)
    return event, spell, severity, not state & 1, icons, icon


def extract_subset(full, prefix, build, table):
    """Rewrite one committed subset and its provenance from a full export."""
    columns, order, selection = SUBSETS[table]
    spells = {row[1] for row in read_rows(data_dir(prefix, build) / "EncounterEvent.csv")}
    rows = [row for row in read_csv(full, columns) if int(row[order[0]]) in spells]
    rows.sort(key=lambda row: [int(row[name]) for name in order])
    target = subset_path(prefix, build, table)
    with target.open("w", newline="", encoding="utf-8") as handle:
        writer = csv.writer(handle, lineterminator="\n")
        writer.writerow(columns)
        writer.writerows([row[name] for name in columns] for row in rows)
    provenance = {
        "url": f"https://wago.tools/db2/{table}/csv?build={build}",
        "full_csv_sha256": sha256(full),
        "subset_csv_sha256": sha256(target),
        "subset_rows": len(rows),
        "selection": selection,
    }
    text = json.dumps(provenance, indent=2) + "\n"
    target.with_suffix(".provenance.json").write_text(text, encoding="utf-8")


def read_spell_icons(source, spells):
    """The icon of the default difficulty; spells without one are absent."""
    icons = {}
    for row in read_csv(source, MISC_COLUMNS):
        spell = int(row["SpellID"])
        if spell not in spells:
            raise ValueError(f"{source}: spell {spell} has no encounter event")
        if int(row["DifficultyID"]) != 0:
            continue
        if spell in icons:
            raise ValueError(f"{source}: two default rows for spell {spell}")
        icons[spell] = int(row["SpellIconFileDataID"])
    return sorted((spell, icon) for spell, icon in icons.items() if icon)


def read_rows_without_spell(source, rows):
    """IDs of the rows whose spell has no record."""
    known = {int(row["ID"]) for row in read_csv(source, ("ID",))}
    if not known <= {row[1] for row in rows}:
        raise ValueError(f"{source}: has a spell without an encounter event")
    return [row[0] for row in rows if row[1] not in known]


def load_table(name, label, prefix, build):
    events = data_dir(prefix, build) / "EncounterEvent.csv"
    misc = subset_path(prefix, build, "SpellMisc")
    names = subset_path(prefix, build, "SpellName")
    rows = read_rows(events)
    return {
        "name": name,
        "title": f"{label} {build}",
        "rows": rows,
        "icons": read_spell_icons(misc, {row[1] for row in rows}),
        "without_spell": read_rows_without_spell(names, rows),
        "rows_digest": sha256(events),
        "icons_digest": sha256(misc),
        "names_digest": sha256(names),
    }


def row_source(row):
    event, spell, severity, enabled, icons, icon = row
    flag = "true" if enabled else "false"
    return f"    ({event}, {spell}, {severity}, {flag}, {icons}, {icon}),"


def table_source(table):
    return [
        "",
        f"/// {table['title']}, ascending ID.",
        f"pub static {table['name']}: &[EncounterEventRow] = &[",
        *map(row_source, table["rows"]),
        "];",
        "",
        "/// `(spellID, iconFileID)` of the spells of these rows, ascending spellID.",
        f"pub static {table['name']}_SPELL_ICONS: &[(u32, u32)] = &[",
        *(f"    ({spell}, {icon})," for spell, icon in table["icons"]),
        "];",
        "",
        "/// IDs of the rows whose spell has no record, ascending.",
        f"pub static {table['name']}_ROWS_WITHOUT_SPELL: &[u32] = &[",
        *(f"    {event}," for event in table["without_spell"]),
        "];",
    ]


def render(tables):
    header = [
        "//! Generated by `tools/gen_encounter_events.py`. Do not edit.",
        "//! DB2 `EncounterEvent` (FileDataID 7571075), `SpellMisc` and `SpellName`,",
        "//! wago.tools CSV.",
    ]
    body = [
        "",
        "/// `(encounterEventID, spellID, severity, enabled, icons, iconFileID)`.",
        "pub type EncounterEventRow = (u32, u32, u32, bool, u32, u32);",
    ]
    for table in tables:
        title, rows, icons = table["title"], table["rows"], table["icons"]
        header.append(f"//! {title}: {len(rows)} rows, CSV SHA-256 {table['rows_digest']}")
        header.append(
            f"//! {title}: {len(icons)} spell icons, subset SHA-256 {table['icons_digest']}"
        )
        header.append(
            f"//! {title}: {len(table['without_spell'])} rows without a spell record, "
            f"subset SHA-256 {table['names_digest']}"
        )
        body.extend(table_source(table))
    return "\n".join([*header, *body, ""])


def summary(table):
    icons = dict(table["icons"])
    missing = sum(not row[5] and row[1] not in icons for row in table["rows"])
    return (
        f"{table['title']}: {len(table['rows'])} rows, {missing} without an icon, "
        f"{len(table['without_spell'])} without a spell record"
    )


def parse_args():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--output", type=Path, default=OUTPUT, help="Rust file to write")
    for _, label, prefix, build in TABLES:
        for table in SUBSETS:
            parser.add_argument(
                f"--{prefix}-{table.lower()}",
                type=Path,
                help=f"full {label} {build} {table} CSV; rewrites its subset",
            )
    return parser.parse_args()


def main():
    args = parse_args()
    for _, _, prefix, build in TABLES:
        for table in SUBSETS:
            full = getattr(args, f"{prefix}_{table.lower()}")
            if full:
                extract_subset(full, prefix, build, table)
    tables = [load_table(*table) for table in TABLES]
    args.output.write_text(render(tables), encoding="utf-8", newline="\n")
    subprocess.run(["rustfmt", "--edition", "2024", str(args.output)], check=True)
    print("\n".join(map(summary, tables)))


if __name__ == "__main__":
    main()
