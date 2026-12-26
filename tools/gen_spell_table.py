#!/usr/bin/env python3
"""Write the spell tables: `crates/sim-data-profile/data/spells_<client>.bin`.

Usage: gen_spell_table.py --cache DIR [--out DIR] [CLIENT ...]

Without CLIENT all tables are written. The build of each client is in `classic_db2.py`.
A table has each spell of `SpellName` with its name, its subtext (`Spell`), the icon, the school
mask and four attributes of its `SpellMisc` row, the first target of its `SpellEffect` row 0, the
size of its effect list and four bits of its target mask (`target_flags`).
The rows are those of difficulty 0. A value is 0 or empty without its row. Layout, little endian,
no compression:

    u32 number of spells, u32 number of different icons, u32 number of different detail records
    u32 spell IDs, ascending
    u32 offsets of the names of the spells
    u32 icon file IDs, ascending
    u16 icon of each spell, an index into the icon file IDs
    u16 detail record of each spell, an index
    detail records: u32 offset of the subtext, u8 school mask, u8 target, u8 flags (`FLAGS` and
        `target_flags`), u8 number of effects
    names and subtexts in UTF-8, each with a zero byte at its end; equal texts are stored one time

`crates/sim-data-profile/src/spell_table.rs` reads it. Each table is read back and compared
with its CSV files before it is written.
"""

import argparse
import hashlib
import json
import struct
from pathlib import Path
from typing import NamedTuple

from classic_db2 import BUILDS, MAINLINE_BUILDS, Tables, effect_counts

HEADER = struct.Struct("<3I")
DETAIL = struct.Struct("<I4B")
# (column of `SpellMisc`, its bit, the flag): passive, trade spell, ranged auto attack, can have
# a dead target (VERIFIED, clean room answer 329, B; its name is INFERRED).
FLAGS = (
    ("Attributes_0", 0x40, 1),
    ("Attributes_0", 0x20, 2),
    ("Attributes_9", 0x1000000, 4),
    ("Attributes_2", 1, 64),
)
TARGETS_CORPSE_ALLY, TARGETS_CORPSE_ENEMY, TARGETS_DEAD_UNIT, TARGETS_FRIEND = 8, 16, 32, 128
# (mask of `SpellTargetRestrictions.Targets`, the flag). A friend: any unit, raid, party or ally.
TARGET_BITS = (
    (0x8000, TARGETS_CORPSE_ALLY),
    (0x200, TARGETS_CORPSE_ENEMY),
    (0x400, TARGETS_DEAD_UNIT),
    (0x10E, TARGETS_FRIEND),
)
# The targets of an effect that add an ally, a party or a raid member to the mask (clean room answer
# 329, B: VERIFIED on Retail, PTR, Forever and Mists).
FRIENDLY_TARGETS = {21, 45, 118, 132, 35, 57}
# VERIFIED on Retail, PTR and Forever: this one adds the corpse of an ally. VERIFIED: not on Mists.
# INFERRED: not on Era, Anniversary and Wrath.
CORPSE_ALLY_TARGET = 121
CLIENTS = (*BUILDS, *MAINLINE_BUILDS)
DATA = Path(__file__).resolve().parent.parent / "crates/sim-data-profile/data"


class Spell(NamedTuple):
    name: str
    icon: int = 0
    subtext: str = ""
    school: int = 0
    target: int = 0
    flags: int = 0
    effects: int = 0

    def detail(self):
        return self[2:]


def misc_values(row):
    flags = sum(flag for column, bit, flag in FLAGS if int(row[column]) & bit)
    icon, school = int(row["SpellIconFileDataID"]), int(row["SchoolMask"])
    return {"icon": icon, "school": school, "flags": flags}


def target_flags(tables):
    """`{spell ID: flags}`: the bits of the target mask that decide about dead units."""
    flags = {}
    for row in tables.rows("SpellTargetRestrictions"):
        if row["DifficultyID"] == "0":
            mask = int(row["Targets"])
            found = sum(flag for bits, flag in TARGET_BITS if mask & bits)
            flags.setdefault(int(row["SpellID"]), found)
    for row in tables.rows("SpellEffect"):
        if row["DifficultyID"] != "0":
            continue
        spell = int(row["SpellID"])
        targets = {int(row["ImplicitTarget_0"]), int(row["ImplicitTarget_1"])}
        if targets & FRIENDLY_TARGETS:
            flags[spell] = flags.get(spell, 0) | TARGETS_FRIEND
        if CORPSE_ALLY_TARGET in targets and tables.client in MAINLINE_BUILDS:
            flags[spell] = flags.get(spell, 0) | TARGETS_CORPSE_ALLY
    return flags


def source_rows(tables):
    """`{spell ID: Spell}` of the CSV files."""
    misc = {
        int(row["SpellID"]): misc_values(row)
        for row in tables.rows("SpellMisc")
        if row["DifficultyID"] == "0"
    }
    targets = {
        int(row["SpellID"]): int(row["ImplicitTarget_0"])
        for row in tables.rows("SpellEffect")
        if row["DifficultyID"] == row["EffectIndex"] == "0"
    }
    counts = effect_counts(tables.rows("SpellEffect"))
    restrictions = target_flags(tables)
    subtexts = {int(row["ID"]): row["NameSubtext_lang"] for row in tables.rows("Spell")}
    names = {int(row["ID"]): row["Name_lang"] for row in tables.rows("SpellName")}
    if len(names) != len(tables.rows("SpellName")):
        raise ValueError(f"{tables.client}: SpellName has two rows with the same ID")

    def values(spell):
        found = {"subtext": subtexts.get(spell, ""), "target": targets.get(spell, 0)}
        found |= {"effects": counts.get(spell, 0)} | misc.get(spell, {})
        found["flags"] = found.get("flags", 0) | restrictions.get(spell, 0)
        return found

    return {spell: Spell(name, **values(spell)) for spell, name in names.items()}


def store_texts(texts):
    """The bytes of the texts and the offset of each text."""
    data, offsets = bytearray(), {}
    for text in texts:
        if "\0" in text:
            raise ValueError(f"zero byte in the text {text!r}")
        if text not in offsets:
            offsets[text] = len(data)
            data += text.encode() + b"\0"
    return bytes(data), offsets


def build_table(spells):
    ids = sorted(spells)
    rows = [spells[spell] for spell in ids]
    icons = sorted({row.icon for row in rows})
    details = sorted({row.detail() for row in rows})
    texts, offsets = store_texts([row.name for row in rows] + [detail[0] for detail in details])
    icon_index = {icon: index for index, icon in enumerate(icons)}
    detail_index = {detail: index for index, detail in enumerate(details)}
    count = len(ids)
    return b"".join(
        [
            HEADER.pack(count, len(icons), len(details)),
            struct.pack(f"<{count}I", *ids),
            struct.pack(f"<{count}I", *(offsets[row.name] for row in rows)),
            struct.pack(f"<{len(icons)}I", *icons),
            struct.pack(f"<{count}H", *(icon_index[row.icon] for row in rows)),
            struct.pack(f"<{count}H", *(detail_index[row.detail()] for row in rows)),
            *(DETAIL.pack(offsets[subtext], *numbers) for subtext, *numbers in details),
            texts,
        ]
    )


def read_table(data):
    """`[(spell ID, Spell)]` in the order of the table."""
    count, icon_count, detail_count = HEADER.unpack_from(data)
    position = HEADER.size

    def column(code, length):
        nonlocal position
        layout = struct.Struct(f"<{length}{code}")
        values = layout.unpack_from(data, position)
        position += layout.size
        return values

    ids, offsets = column("I", count), column("I", count)
    icons = column("I", icon_count)
    icon_indexes, detail_indexes = column("H", count), column("H", count)
    texts = position + detail_count * DETAIL.size
    details = DETAIL.iter_unpack(data[position:texts])

    def text(offset):
        return data[texts + offset : data.index(b"\0", texts + offset)].decode()

    details = [(text(subtext), *numbers) for subtext, *numbers in details]
    return [
        (spell, Spell(text(offset), icons[icon], *details[detail]))
        for spell, offset, icon, detail in zip(ids, offsets, icon_indexes, detail_indexes)
    ]


def check_table(data, spells):
    """Fail if a spell or one of its values in the table is not that of the CSV files."""
    rows = read_table(data)
    expected = sorted(spells.items())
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
        "without_icon": sum(spell.icon == 0 for spell in spells.values()),
        "with_subtext": sum(bool(spell.subtext) for spell in spells.values()),
        "passive": sum(spell.flags & 1 for spell in spells.values()),
        "without_name": sum(not spell.name for spell in spells.values()),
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
    print(client, len(spells), "spells,", len(data), "bytes, all values read back equal")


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
