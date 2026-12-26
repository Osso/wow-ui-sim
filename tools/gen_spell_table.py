#!/usr/bin/env python3
"""Write the spell tables: `crates/sim-data-profile/data/spells_<client>.bin`.

Usage: gen_spell_table.py --cache DIR [--out DIR] [CLIENT ...]

Without CLIENT all tables are written. The build of each client is in `classic_db2.py`.
A table has each spell of `SpellName` with its name and the icon of its `SpellMisc` row of
difficulty 0. The icon is 0 without such a row. Layout, little endian, no compression:

    u32 number of spells, u32 number of different icons
    u32 spell IDs, ascending
    u32 offsets of the names of the spells
    u32 icon file IDs, ascending
    u16 icon of each spell, an index into the icon file IDs
    names in UTF-8, each with a zero byte at its end; equal names are stored one time

`crates/sim-data-profile/src/spell_table.rs` reads it. Each table is read back and compared
with its CSV files before it is written.
"""

import argparse
import hashlib
import json
import struct
from pathlib import Path

from classic_db2 import BUILDS, MAINLINE_BUILDS, Tables

HEADER = struct.Struct("<2I")
CLIENTS = (*BUILDS, *MAINLINE_BUILDS)
DATA = Path(__file__).resolve().parent.parent / "crates/sim-data-profile/data"


def source_rows(tables):
    """`{spell ID: (name, icon)}` of the CSV files."""
    icons = {
        int(row["SpellID"]): int(row["SpellIconFileDataID"])
        for row in tables.rows("SpellMisc")
        if row["DifficultyID"] == "0"
    }
    names = tables.rows("SpellName")
    spells = {int(row["ID"]): (row["Name_lang"], icons.get(int(row["ID"]), 0)) for row in names}
    if len(spells) != len(names):
        raise ValueError(f"{tables.client}: SpellName has two rows with the same ID")
    return spells


def store_names(names):
    """The bytes of the names and the offset of each name."""
    data, offsets = bytearray(), {}
    for name in names:
        if "\0" in name:
            raise ValueError(f"zero byte in the name {name!r}")
        if name not in offsets:
            offsets[name] = len(data)
            data += name.encode() + b"\0"
    return bytes(data), offsets


def build_table(spells):
    ids = sorted(spells)
    names, offsets = store_names(spells[spell][0] for spell in ids)
    icons = sorted({icon for _, icon in spells.values()})
    icon_index = {icon: index for index, icon in enumerate(icons)}
    count = len(ids)
    return b"".join(
        [
            HEADER.pack(count, len(icons)),
            struct.pack(f"<{count}I", *ids),
            struct.pack(f"<{count}I", *(offsets[spells[spell][0]] for spell in ids)),
            struct.pack(f"<{len(icons)}I", *icons),
            struct.pack(f"<{count}H", *(icon_index[spells[spell][1]] for spell in ids)),
            names,
        ]
    )


def read_table(data):
    """`[(spell ID, name, icon)]` in the order of the table."""
    count, icon_count = HEADER.unpack_from(data)
    position = HEADER.size

    def column(code, length):
        nonlocal position
        layout = struct.Struct(f"<{length}{code}")
        values = layout.unpack_from(data, position)
        position += layout.size
        return values

    ids, offsets = column("I", count), column("I", count)
    icons, indexes = column("I", icon_count), column("H", count)
    names = [
        data[position + offset : data.index(b"\0", position + offset)].decode()
        for offset in offsets
    ]
    return list(zip(ids, names, (icons[index] for index in indexes)))


def check_table(data, spells):
    """Fail if a spell, a name or an icon of the table is not that of the CSV files."""
    rows = read_table(data)
    expected = [(spell, *spells[spell]) for spell in sorted(spells)]
    if len(rows) != len(expected):
        raise ValueError(f"the table has {len(rows)} spells, the CSV files have {len(expected)}")
    different = [pair for pair in zip(rows, expected) if pair[0] != pair[1]]
    if different:
        raise ValueError(f"{len(different)} spells are different, the first is {different[0]}")


def provenance(tables, data, spells):
    return {
        "build": tables.build,
        "source": "https://wago.tools/db2",
        "generator": "tools/gen_spell_table.py",
        "csv_sha256": dict(sorted(tables.used.items())),
        "spells": len(spells),
        "without_icon": sum(icon == 0 for _, icon in spells.values()),
        "without_name": sum(not name for name, _ in spells.values()),
        "sha256": hashlib.sha256(data).hexdigest(),
    }


def write_table(client, cache, out):
    tables = Tables(client, cache)
    spells = source_rows(tables)
    data = build_table(spells)
    check_table(data, spells)
    (out / f"spells_{client}.bin").write_bytes(data)
    text = json.dumps(provenance(tables, data, spells), indent=2) + "\n"
    (out / f"spells_{client}.provenance.json").write_text(text)
    print(client, len(spells), "spells,", len(data), "bytes, all names and icons read back equal")


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("clients", nargs="*", metavar="CLIENT", help=", ".join(CLIENTS))
    parser.add_argument("--cache", required=True, help="directory of the CSV files")
    parser.add_argument("--out", type=Path, default=DATA)
    options = parser.parse_args()
    unknown = set(options.clients) - set(CLIENTS)
    if unknown:
        parser.error(f"unknown client: {', '.join(sorted(unknown))}")
    for client in options.clients or CLIENTS:
        write_table(client, options.cache, options.out)


if __name__ == "__main__":
    main()
