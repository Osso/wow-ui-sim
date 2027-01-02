#!/usr/bin/env python3
"""Write the spell tables: `crates/sim-data-profile/data/blizzard/spells_<client>.bin`.

Usage: gen_spell_table.py --cache DIR [--out DIR] [CLIENT ...]

Without CLIENT all tables are written. The build of each client is in `classic_db2.py`.
A table has each spell of `SpellName` with its name, its subtext (`Spell`), the icon, the school
mask and five attributes of its `SpellMisc` row, the first target of its `SpellEffect` row 0, the
size of its effect list, the units, items and places of its target mask (`unit_flags`) and its class: harmful, helpful
or neither, for a query of the spell and for `IsHarmfulAction` (`classify`, `classify_action`).
The rows are those of difficulty 0. A value is 0 or empty without its row. Layout, little endian,
no compression:

    u32 number of spells, u32 number of different icons, u32 number of different detail records
    u32 spell IDs, ascending
    u32 offsets of the names of the spells
    u32 icon file IDs, ascending
    u16 icon of each spell, an index into the icon file IDs
    u16 detail record of each spell, an index
    detail records: u32 offset of the subtext, u8 school mask, u8 target, u32 flags (`FLAGS`,
        `TARGET_BITS` and the constants after it), u8 number of effects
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
DETAIL = struct.Struct("<IBBIB")
AUTO_REPEAT, NOT_FOUND_BY_NAME, NO_BOOK_ROW = 32768, 262144, 524288
# (column of `SpellMisc`, its bit, the flag): passive, trade spell, ranged auto attack (VERIFIED,
# clean room answer 324, D), can have a dead target (VERIFIED, clean room answer 329, B; its name is
# INFERRED), auto repeat (VERIFIED, clean room answer 335), not found by name (VERIFIED, clean room
# answers 243 and 275), no row in the book (VERIFIED for Mists and the pet lists, answers 274 and 279).
FLAGS = (
    ("Attributes_0", 0x40, 1),
    ("Attributes_0", 0x20, 2),
    ("Attributes_4", 1 << 24, 4),
    ("Attributes_2", 1, 64),
    ("Attributes_2", 0x20, AUTO_REPEAT),
    ("Attributes_4", 0x8000, NOT_FOUND_BY_NAME),
    ("Attributes_7", 0x10000, NO_BOOK_ROW),
)
CORPSE_ALLY, CORPSE_ENEMY, DEAD_UNIT, FRIENDLY_UNIT, ENEMY_UNIT, ANY_UNIT = 8, 16, 32, 128, 256, 512
ITEM, ITEM_ID, PLACE = 65536, 131072, 1048576
# (mask of `SpellTargetRestrictions.Targets`, the flag). A friendly unit: raid, party or ally. INFERRED
# from the spells that have them: 0x10 an item (enchant, prospect), 0x4000 an item or an object (open a
# lock), 0x200000 the ID of an item (heirloom upgrade).
TARGET_BITS = (
    (0x8000, CORPSE_ALLY),
    (0x200, CORPSE_ENEMY),
    (0x400, DEAD_UNIT),
    (0x10C, FRIENDLY_UNIT),
    (0x80, ENEMY_UNIT),
    (0x2, ANY_UNIT),
    (0x4010, ITEM),
    (0x200000, ITEM_ID),
    # A place on the ground: VERIFIED, clean room answer 718, A.
    (0x40, PLACE),
)
# The class of a spell: harmful, helpful or no flag. Two flags for a query of the spell, two for
# `IsHarmfulAction`.
HARMFUL, HELPFUL, HARMFUL_ACTION, FRIENDLY_ACTION = 1024, 2048, 4096, 8192
# `IsHarmfulAction` accepts the spell in each kind of slot (VERIFIED, clean room answer 324, B4): the
# first effect is Attack, or `SpellMisc` has both attributes.
ATTACK_ACTION = 16384
ATTACK_EFFECT = 78
ATTACK_ATTRIBUTES = (("Attributes_0", 0x2), ("Attributes_2", 0x20))
# The bit that a target of an effect adds to the mask. The friendly targets are VERIFIED on Retail,
# PTR, Forever and Mists (answer 329, B), the enemy targets on Retail, PTR and Forever for the first
# effect (answer 324, B4). INFERRED: the other clients and effects, and any unit for 25.
MASK_OF_TARGET = {6: 0x80, 53: 0x80, 25: 0x2, 35: 0x8, 57: 0x4}
MASK_OF_TARGET |= dict.fromkeys((21, 45, 118, 132), 0x100)
# The targets that decide the class (VERIFIED, answer 324, A1; Era, Anniversary and Wrath as Mists,
# INFERRED for Era and Anniversary, UNKNOWN for Wrath).
HARMFUL_TARGETS = {2, 6, 15, 16, 24, 28, 54, 93, 104, 129, 134}
HELPFUL_TARGETS = {1, 3, 4, 5, 20, 21, 27, 29, 30, 31, 33, 34, 35, 45, 56, 57, 58, 59}
HELPFUL_TARGETS |= {118, 119, 121, 128, 132, 133, 136}
HARMFUL_EFFECT_ATTRIBUTE = 0x1000
CLIENTS = (*BUILDS, *MAINLINE_BUILDS)
DATA = Path(__file__).resolve().parent.parent / "crates/sim-data-profile/data/blizzard"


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


class Effect(NamedTuple):
    kind: int
    attributes: int
    targets: tuple


def misc_values(row):
    flags = sum(flag for column, bit, flag in FLAGS if int(row[column]) & bit)
    if all(int(row[column]) & bit for column, bit in ATTACK_ATTRIBUTES):
        flags |= ATTACK_ACTION
    icon, school = int(row["SpellIconFileDataID"]), int(row["SchoolMask"])
    return {"icon": icon, "school": school, "flags": flags}


def read_effects(tables):
    """`{spell ID: {effect index: Effect}}` of difficulty 0."""
    effects = {}
    for row in tables.rows("SpellEffect"):
        targets = int(row["ImplicitTarget_0"]), int(row["ImplicitTarget_1"])
        effect = Effect(int(row["Effect"]), int(row["EffectAttributes"]), targets)
        if row["DifficultyID"] == "0":
            effects.setdefault(int(row["SpellID"]), {})[int(row["EffectIndex"])] = effect
    return effects


def read_masks(tables):
    """`{spell ID: Targets}` of difficulty 0."""
    masks = {}
    for row in tables.rows("SpellTargetRestrictions"):
        mask = int(row["Targets"])
        if row["DifficultyID"] == "0":
            masks.setdefault(int(row["SpellID"]), mask)
    return masks


def mask_of_target(client, target):
    """The target 153 adds a raid member on PTR and Forever (VERIFIED, answer 324, B4)."""
    if target == 153 and client in ("ptr", "wowforever"):
        return 0x4
    return MASK_OF_TARGET.get(target, 0)


def unit_flags(client, mask, targets):
    """The units and items that the spell can have: the mask and the targets of all effects."""
    for target in targets:
        mask |= mask_of_target(client, target)
    # VERIFIED: 121 adds the corpse of an ally on Retail, PTR and Forever, not on Mists (answer 329,
    # B). INFERRED: not on Era, Anniversary and Wrath.
    if 121 in targets and client in MAINLINE_BUILDS:
        mask |= 0x8000
    return sum(flag for bits, flag in TARGET_BITS if mask & bits)


def classify(client, mask, effects, targets):
    """`HARMFUL`, `HELPFUL` or 0. VERIFIED on Retail, PTR, Forever and Mists (answer 324, A1). Not
    read: the target graph of an effect, which six spells of Retail have."""
    for bit, result in ((0x100, HELPFUL), (0x80, HARMFUL), (0x2, 0)):
        if mask & bit:
            return result
    harmful = HARMFUL_TARGETS | ({53} if client in MAINLINE_BUILDS else set())
    only_there = {"ptr": {153}, "wowforever": {153}, "retail": set()}
    helpful = HELPFUL_TARGETS | only_there.get(client, {61})
    if targets & harmful or any(e.attributes & HARMFUL_EFFECT_ATTRIBUTE for e in effects):
        return HARMFUL
    return HELPFUL if targets & helpful else 0


def classify_action(client, mask, first):
    """The class for `IsHarmfulAction` on Retail, PTR and Forever: the mask and the first target of
    the first effect only (VERIFIED, answer 324, B4)."""
    mask |= mask_of_target(client, first.targets[0]) if first else 0
    if mask & 0x80:
        return HARMFUL_ACTION
    return FRIENDLY_ACTION if mask & 0x10C else 0


def target_flags(tables):
    """`{spell ID: flags}` of the target mask and of the effects."""
    client, masks, effects = tables.client, read_masks(tables), read_effects(tables)
    found = {}
    for spell in masks.keys() | effects.keys():
        mask, rows = masks.get(spell, 0), effects.get(spell, {})
        targets = {target for effect in rows.values() for target in effect.targets}
        first = rows.get(0)
        kind = classify(client, mask, rows.values(), targets)
        if client in MAINLINE_BUILDS:
            action = classify_action(client, mask, first)
        else:
            action = {HARMFUL: HARMFUL_ACTION, HELPFUL: FRIENDLY_ACTION, 0: 0}[kind]
        attack = ATTACK_ACTION if first and first.kind == ATTACK_EFFECT else 0
        found[spell] = unit_flags(client, mask, targets) | kind | action | attack
    return found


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
    flags = target_flags(tables)
    subtexts = {int(row["ID"]): row["NameSubtext_lang"] for row in tables.rows("Spell")}
    names = {int(row["ID"]): row["Name_lang"] for row in tables.rows("SpellName")}
    if len(names) != len(tables.rows("SpellName")):
        raise ValueError(f"{tables.client}: SpellName has two rows with the same ID")

    def values(spell):
        found = {"subtext": subtexts.get(spell, ""), "target": targets.get(spell, 0)}
        found |= {"effects": counts.get(spell, 0)} | misc.get(spell, {})
        found["flags"] = found.get("flags", 0) | flags.get(spell, 0)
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
        "harmful": sum(bool(spell.flags & HARMFUL) for spell in spells.values()),
        "helpful": sum(bool(spell.flags & HELPFUL) for spell in spells.values()),
        "auto_repeat": sum(bool(spell.flags & AUTO_REPEAT) for spell in spells.values()),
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
