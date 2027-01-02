#!/usr/bin/env python3
"""Write the item values of one client: `crates/sim-data-profile/data/blizzard/item_values_<client>.bin`.

Usage: gen_item_values.py CLIENT --cache DIR [--out DIR]

The clients have two sources for damage and armor (clean room answers 369 and 379 to 381): the item row on
Era, Anniversary and Wrath, and tables by item level on the others. All files have the same layout, little
endian, and a section that the client does not use has the length 0. Each section starts with its number of
entries as u32:

    WEAPON       weapons, and on Forever also ammunition, sorted by ID
    MODIFIER     `QualityModifier` that is not 0, sorted by ID: weapons, and on the row clients also armor,
                 because the armor of the row adds it (answer 381) and the armor of the tables does not
    DAMAGE       damages of the row, sorted by ID and place
    ARMOR        armor of the row, sorted by ID
    RESISTANCE   resistances of the row (arcane, fire, nature, frost, shadow), sorted by ID
    STAT_LIST    the stats of an item, sorted by ID: 16 x the place of the first in the next sections + their number.
                 Items with the same stats share them
    STAT_KIND    type of a stat, and its share of the cost of a socket as f32
    allocations  the part of the budget of a stat, in 1/10000 (not on the row clients)
    amounts      the finished number of a stat in the row (row clients and Mists)
    LEVEL_TABLES in their order; an entry is a level (a slot for ArmorLocation), and all numbers are f32
    block        Forever: the block of a shield for the qualities 0 to 4, an entry is a level
    budget       RandPropPoints, an entry is a level: the slot groups 0 to 4 of Epic, Superior and Good
    GAME_TABLES  in their order, an entry is a level
    professions  Retail and PTR: ProfessionPropPoints, an entry is a level: tool and accessory of Epic, Superior and Good

`crates/sim-data-profile/src/item_value_table.rs` reads it.
"""

import argparse
import hashlib
import json
import math
import struct
from pathlib import Path

from classic_db2 import BUILDS, MAINLINE_BUILDS, Tables
from spell_amounts import GAME_TABLES, read_game_table

# ID, delay in milliseconds, 100 x variance, school, flags.
WEAPON = struct.Struct("<I2H2B")
MODIFIER = struct.Struct("<If")
# ID, minimum, maximum, place from 0, school.
DAMAGE = struct.Struct("<I2H2B")
ARMOR = struct.Struct("<Ih")
RESISTANCE = struct.Struct("<I5h")
STAT_LIST = struct.Struct("<2I")
STAT_KIND = struct.Struct("<Bf")
STAT_NUMBER = struct.Struct("<i")

CASTER, REDUCED = 1, 2
WEAPON_CLASS, ARMOR_CLASS, AMMO_CLASS = 2, 4, 6
ROW_CLIENTS = ("era", "wrath")
# Only Forever reads these tables (answer 369, A4).
RANGED_TABLES = ("ItemDamageRanged", "ItemDamageThrown", "ItemDamageWand", "ItemDamageAmmo")
QUALITIES = [f"Quality_{quality}" for quality in range(7)]
LEVEL_TABLES = (
    [(name, QUALITIES) for name in ("ItemDamageOneHand", "ItemDamageOneHandCaster")]
    + [(name, QUALITIES) for name in ("ItemDamageTwoHand", "ItemDamageTwoHandCaster")]
    + [(name, QUALITIES) for name in RANGED_TABLES]
    + [
        ("ItemArmorTotal", ["Cloth", "Leather", "Mail", "Plate"]),
        ("ItemArmorQuality", [f"Qualitymod_{quality}" for quality in range(7)]),
        ("ItemArmorShield", QUALITIES),
        ("ArmorLocation", ["Clothmodifier", "Leathermodifier", "Chainmodifier", "Platemodifier"]),
    ]
)
BLOCK_CURVE = 35
BLOCK_QUALITIES = 5
# The columns `Resistances_N` in the order of the tooltip.
RESISTANCES = (6, 2, 3, 4, 5)
STATS = 10
# VERIFIED (2026-12-31): with this column, 49,520 of 49,713 row amounts of Mists items from level 400 are the
# calculated ones. There, the column `StatPercentEditor` has the finished costs of the sockets.
MISTS_ALLOCATION = "Field_1_15_3_55112_014"
BUDGET_GROUPS = ("Epic", "Superior", "Good")
SOCKET_COST = "ItemSocketCostPerLevel"
MULTIPLIERS = ("CombatRatingsMultByILvl", "StaminaMultByILvl")
DATA = Path(__file__).resolve().parent.parent / "crates/sim-data-profile/data/blizzard"


def whole(text):
    value = float(text)
    if value != int(value):
        raise ValueError(f"not a whole number: {text}")
    return int(value)


def section(entries):
    return struct.pack("<I", len(entries)) + b"".join(entries)


def has_bit(row, column, bit):
    return bool(int(row.get(column, 0)) & bit)


def weapon(row):
    variance = float(row["DmgVariance"]) * 100
    if abs(variance - round(variance)) > 0.001:
        raise ValueError(f"variance of item {row['ID']}: {row['DmgVariance']}")
    flags = CASTER * has_bit(row, "Flags_1", 0x200) | REDUCED * has_bit(row, "Flags_4", 0x100)
    return WEAPON.pack(
        int(row["ID"]), int(row["ItemDelay"]), round(variance), int(row["DamageType"]), flags
    )


def rows_of_classes(items, sparse, classes):
    return [
        (item_id, row)
        for item_id, row in sorted(sparse.items())
        if int(items[item_id]["ClassID"]) in classes
    ]


def weapons(items, sparse, classes):
    return [weapon(row) for _, row in rows_of_classes(items, sparse, classes)]


def modifiers(items, sparse, classes):
    rows = rows_of_classes(items, sparse, classes)
    values = ((item_id, float(row["QualityModifier"])) for item_id, row in rows)
    return [MODIFIER.pack(item_id, value) for item_id, value in values if value]


def row_damages(items, sparse):
    """VERIFIED (answer 380): the numbers are in `ItemSparse`, and the school of each is in `Item`."""
    entries = []
    for item_id, row in sorted(sparse.items()):
        for place in range(5):
            low, high = whole(row[f"MinDamage_{place}"]), whole(row[f"MaxDamage_{place}"])
            if low or high:
                school = int(items[item_id][f"DamageType_{place}"])
                entries.append(DAMAGE.pack(item_id, low, high, place, school))
    return entries


def row_armor(sparse):
    values = ((item_id, whole(row["Resistances_0"])) for item_id, row in sorted(sparse.items()))
    return [ARMOR.pack(item_id, value) for item_id, value in values if value]


def row_resistances(sparse):
    entries = []
    for item_id, row in sorted(sparse.items()):
        values = [whole(row[f"Resistances_{school}"]) for school in RESISTANCES]
        if any(values):
            entries.append(RESISTANCE.pack(item_id, *values))
    return entries


def stat_columns(client):
    """The columns of the allocation and of the finished amount; none if the client does not read it."""
    if client in ROW_CLIENTS:
        return None, "StatModifier_bonusAmount"
    if client == "mists":
        return MISTS_ALLOCATION, "StatModifier_bonusAmount"
    return "StatPercentEditor", None


def stats_of_row(row, allocation, amount):
    """Type, share of a socket, allocation and amount of each stat."""
    stats = []
    for place in range(STATS):
        kind = int(row[f"StatModifier_bonusStat_{place}"])
        numbers = [whole(row[f"{column}_{place}"]) if column else 0 for column in (allocation, amount)]
        if kind >= 0 and any(numbers):
            stats.append((kind, float(row[f"StatPercentageOfSocket_{place}"]), *numbers))
    return tuple(stats)


def item_stats(sparse, client):
    columns = stat_columns(client)
    places, lists, stats = {}, [], []
    for item_id, row in sorted(sparse.items()):
        wanted = stats_of_row(row, *columns)
        if not wanted:
            continue
        if wanted not in places:
            places[wanted] = len(stats)
            stats += wanted
        lists.append(STAT_LIST.pack(item_id, places[wanted] * 16 + len(wanted)))
    allocation, amount = columns
    return {
        "stat_lists": lists,
        "stat_kinds": [STAT_KIND.pack(*stat[:2]) for stat in stats],
        "stat_allocations": [STAT_NUMBER.pack(stat[2]) for stat in stats] if allocation else [],
        "stat_amounts": [STAT_NUMBER.pack(stat[3]) for stat in stats] if amount else [],
    }


def profession_budget(tables):
    """VERIFIED for Retail (answer 661, 14), INFERRED for PTR."""
    if tables.client not in ("retail", "ptr"):
        return []
    columns = [f"{quality}F_{group}" for quality in BUDGET_GROUPS for group in range(2)]
    return level_table(tables, "ProfessionPropPoints", columns)


def budget_columns(client):
    """VERIFIED for Retail, PTR and Forever, INFERRED for Mists: only Mists reads the whole numbers."""
    suffix = "" if client == "mists" else "F"
    return [f"{quality}{suffix}_{group}" for quality in BUDGET_GROUPS for group in range(5)]


def game_table(tables, name):
    """The rows of a game table, whose levels are 1, 2, 3 and so on."""
    (header, *rows), source = read_game_table(tables, name)
    if [int(row[0]) for row in rows] != list(range(1, len(rows) + 1)):
        raise ValueError(f"{name} has a gap")
    pack = struct.Struct(f"<{len(header) - 1}f").pack
    return [pack(*map(float, row[1:])) for row in rows], source


def level_table(tables, name, columns):
    """The rows of a table whose IDs are 1, 2, 3 and so on."""
    rows = tables.by_id(name)
    if sorted(rows) != list(range(1, len(rows) + 1)):
        raise ValueError(f"{name} has a gap")
    pack = struct.Struct(f"<{len(columns)}f").pack
    return [pack(*(float(rows[level][column]) for column in columns)) for level in range(1, len(rows) + 1)]


def curve_value(points, level):
    """Straight lines between the points; the first or the last value outside of them."""
    if level <= points[0][0]:
        return points[0][1]
    for (start, low), (end, high) in zip(points, points[1:]):
        if level <= end:
            return low + (high - low) * (level - start) / (end - start)
    return points[-1][1]


def block_table(tables):
    """VERIFIED (answer 369, A6): the curve of each quality, rounded."""
    curves = {
        int(row["Subtype"]): int(row["CurveID"])
        for row in tables.rows("GlobalCurve")
        if int(row["Type"]) == BLOCK_CURVE
    }
    points = {curve: [] for curve in curves.values()}
    for row in tables.rows("CurvePoint"):
        if int(row["CurveID"]) in points:
            points[int(row["CurveID"])].append((float(row["Pos_0"]), float(row["Pos_1"])))
    ordered = [sorted(points[curves[quality]]) for quality in range(BLOCK_QUALITIES)]
    last = max(math.ceil(curve[-1][0]) for curve in ordered)
    return [
        struct.pack("<5f", *(math.floor(curve_value(curve, level) + 0.5) for curve in ordered))
        for level in range(1, last + 1)
    ]


def needs_table(client, name):
    if client in ROW_CLIENTS:
        return False
    return client == "wowforever" or name not in RANGED_TABLES


def build_sections(tables):
    client = tables.client
    items, sparse = tables.by_id("Item"), tables.by_id("ItemSparse")
    has_rows = client in ROW_CLIENTS
    # Only Forever calculates the damage of ammunition (answer 369, A4).
    classes = (WEAPON_CLASS, AMMO_CLASS) if client == "wowforever" else (WEAPON_CLASS,)
    modified = (WEAPON_CLASS, ARMOR_CLASS) if has_rows else (WEAPON_CLASS,)
    sections = {
        "weapons": weapons(items, sparse, classes),
        "modifiers": modifiers(items, sparse, modified),
        "row_damages": row_damages(items, sparse) if has_rows else [],
        "row_armor": row_armor(sparse) if has_rows else [],
        # VERIFIED on Mists (answer 369, A8), INFERRED on Era and Wrath. The others do not show them.
        "row_resistances": row_resistances(sparse) if has_rows or client == "mists" else [],
    }
    sections |= item_stats(sparse, client)
    for name, columns in LEVEL_TABLES:
        sections[name] = level_table(tables, name, columns) if needs_table(client, name) else []
    sections["block"] = block_table(tables) if client == "wowforever" else []
    sections["budget"] = [] if has_rows else level_table(tables, "RandPropPoints", budget_columns(client))
    return sections


def game_sections(tables):
    """The entries of each game table, and the records of their sources."""
    sections, sources = {}, {}
    for name in (SOCKET_COST, *MULTIPLIERS):
        sections[name] = []
        # Mists has a file of the first factor but does not read it.
        if tables.client in GAME_TABLES[name][1]:
            sections[name], sources[name] = game_table(tables, name)
    return sections, sources


def build_table(tables):
    games, sources = game_sections(tables)
    sections = build_sections(tables) | games | {"professions": profession_budget(tables)}
    data = b"".join(section(entries) for entries in sections.values())
    return data, {name: len(entries) for name, entries in sections.items()}, sources


def provenance(tables, data, counts, game_tables):
    return {
        "build": tables.build,
        "source": "https://wago.tools/db2",
        "generator": "tools/gen_item_values.py",
        "csv_sha256": dict(sorted(tables.used.items())),
        "game_tables": game_tables,
        "entries": counts,
        "sha256": hashlib.sha256(data).hexdigest(),
    }


# Wrath: the build of the cached rows, as in `data/blizzard/item_effect_texts`. All values that this file reads are
# the same in 3.4.3.53788, the build of `items_wrath.bin` (compared 2026-12-27).
VALUE_BUILDS = BUILDS | MAINLINE_BUILDS | {"wrath": "3.4.3.54261"}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("client", choices=sorted(VALUE_BUILDS))
    parser.add_argument("--cache", required=True)
    parser.add_argument("--out", type=Path, default=DATA)
    options = parser.parse_args()
    tables = Tables(options.client, options.cache, VALUE_BUILDS[options.client])
    data, counts, game_tables = build_table(tables)
    (options.out / f"item_values_{options.client}.bin").write_bytes(data)
    text = json.dumps(provenance(tables, data, counts, game_tables), indent=2) + "\n"
    (options.out / f"item_values_{options.client}.provenance.json").write_text(text)


if __name__ == "__main__":
    main()
