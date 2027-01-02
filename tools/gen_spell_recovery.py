#!/usr/bin/env python3
"""Generate data/blizzard/spell_recovery/<client>.bin and data/blizzard/{spell_power,power_types,class_power}/<client>.rs.

The first two have all spells of the client. Anniversary uses the files of Era.

Recovery: SpellCooldowns, SpellCategories, SpellCategory and SpellMisc, difficulty 0, one
record for each spell with a cooldown, a cooldown category, charges or the global cooldown.
Many spells have the same values, so a file stores each set of values one time. Layout,
little endian, no compression:

    u32 number of spells, u32 number of value sets
    u32 spell IDs, ascending
    8 x i32 of each value set (`Values`)
    u16 value set of each spell

`src/spell_recovery/table.rs` reads it. Builds, counts and hashes are in
data/blizzard/spell_recovery/provenance.json.

Power: SpellPower without the rows of other difficulties, in the units of the table. A slice,
sorted by spell ID. A row of a PowerDisplay or UnitPowerBar has the name or the cost text of it.
data/blizzard/power_types/<client>.rs has the PowerType rows that the costs use.
data/blizzard/class_power/<client>.rs has the ID and the DisplayPower of each ChrClasses row.

The recovery table is compared with its CSV files before it is written.
"""

import argparse
import hashlib
import json
import struct
from typing import NamedTuple

from classic_db2 import MAINLINE_BUILDS, Tables
from gen_cast_times import ROOT

CLIENTS = ("era", "wrath", "mists", *MAINLINE_BUILDS)
# The other clients have no table SpellPowerDifficulty.
CLIENTS_WITH_POWER_DIFFICULTIES = ("wrath", "mists", "retail", "ptr")
# The StartRecoveryCategory of the global cooldown.
GLOBAL_CATEGORY = 133
# Haste does not change the global cooldown of these spells (clean room answer
# 147, item 2): SpellCategories.DefenseType and bits of SpellMisc.Attributes_0.
UNHASTED_DEFENSE_TYPES = ("2", "3")
UNHASTED_ATTRIBUTES = 0x02 | 0x10
HEADER = struct.Struct("<2I")


class Values(NamedTuple):
    """The times are milliseconds. The global cooldown is -1 without its start category."""

    own_ms: int = 0
    category: int = 0
    category_ms: int = 0
    global_ms: int = -1
    is_hasted: int = 0
    charge_category: int = 0
    max_charges: int = 0
    charge_ms: int = 0


NO_RECOVERY = Values()
VALUES = struct.Struct(f"<{len(Values._fields)}i")


def default_rows(tables, table):
    return {int(row["SpellID"]): row for row in tables.rows(table) if row["DifficultyID"] == "0"}


def charge_values(categories, category):
    """(category, charges, milliseconds of one charge), or zeros without charges."""
    row = categories.get(int(category), {})
    charges, time = int(row.get("MaxCharges", 0)), int(row.get("ChargeRecoveryTime", 0))
    return (int(category), charges, time) if charges > 0 and time > 0 else (0, 0, 0)


def is_hasted(groups, misc):
    attributes = int(misc.get("Attributes_0", 0))
    return groups.get("DefenseType") not in UNHASTED_DEFENSE_TYPES and not attributes & UNHASTED_ATTRIBUTES


def recovery_values(tables):
    """`{spell ID: Values}` of the spells that have a recovery."""
    cooldowns = default_rows(tables, "SpellCooldowns")
    categories = default_rows(tables, "SpellCategories")
    misc = default_rows(tables, "SpellMisc")
    charge_categories = tables.by_id("SpellCategory")
    spells = {}
    for spell in sorted(cooldowns.keys() | categories.keys()):
        times, groups = cooldowns.get(spell, {}), categories.get(spell, {})
        uses_global = int(groups.get("StartRecoveryCategory", 0)) == GLOBAL_CATEGORY
        values = Values(
            int(times.get("RecoveryTime", 0)),
            int(groups.get("Category", 0)),
            int(times.get("CategoryRecoveryTime", 0)),
            int(times.get("StartRecoveryTime", 0)) if uses_global else -1,
            int(uses_global and is_hasted(groups, misc.get(spell, {}))),
            *charge_values(charge_categories, groups.get("ChargeCategory", "0")),
        )
        if values != NO_RECOVERY:
            spells[spell] = values
    return spells


def build_recovery(spells):
    sets = sorted(set(spells.values()))
    index = {values: position for position, values in enumerate(sets)}
    count = len(spells)
    return b"".join(
        [
            HEADER.pack(count, len(sets)),
            struct.pack(f"<{count}I", *spells),
            *(VALUES.pack(*values) for values in sets),
            struct.pack(f"<{count}H", *(index[values] for values in spells.values())),
        ]
    )


def read_recovery(data):
    count, set_count = HEADER.unpack_from(data)
    sets_start = HEADER.size + 4 * count
    indexes_start = sets_start + VALUES.size * set_count
    ids = struct.unpack_from(f"<{count}I", data, HEADER.size)
    sets = [Values(*row) for row in VALUES.iter_unpack(data[sets_start:indexes_start])]
    indexes = struct.unpack(f"<{count}H", data[indexes_start:])
    return dict(zip(ids, (sets[index] for index in indexes), strict=True))


def spells_with_recovery(tables):
    """The spells that need a record, straight from the CSV files."""
    charges = {
        row["ID"]
        for row in tables.rows("SpellCategory")
        if int(row["MaxCharges"]) > 0 and int(row["ChargeRecoveryTime"]) > 0
    }
    timed = {
        int(row["SpellID"])
        for row in tables.rows("SpellCooldowns")
        if row["DifficultyID"] == "0" and (row["RecoveryTime"] != "0" or row["CategoryRecoveryTime"] != "0")
    }
    return timed | {
        int(row["SpellID"])
        for row in tables.rows("SpellCategories")
        if row["DifficultyID"] == "0"
        and (
            row["Category"] != "0"
            or row["StartRecoveryCategory"] == str(GLOBAL_CATEGORY)
            or row["ChargeCategory"] in charges
        )
    }


def check_spells(name, written, expected):
    """Stop if a spell of the CSV files has no row, or a row has no spell there."""
    if different := sorted(written ^ expected):
        raise SystemExit(f"{name}: {len(different)} spells are different, the first is {different[0]}")


def write_recovery(client, cache, folder):
    """Write the table and return its provenance."""
    tables = Tables(client, cache)
    spells = recovery_values(tables)
    data = build_recovery(spells)
    if read_recovery(data) != spells:
        raise SystemExit(f"{client}: the recovery table does not read back equal")
    check_spells(f"{client} recovery", spells.keys(), spells_with_recovery(tables))
    folder.mkdir(exist_ok=True)
    (folder / f"{client}.bin").write_bytes(data)
    print(client, "recovery", len(spells), "spells,", len(data), "bytes")
    sources = {f"{name} sha256": digest for name, digest in sorted(tables.used.items())}
    return {"build": tables.build, "spells": len(spells), "sha256": hashlib.sha256(data).hexdigest(), **sources}


def decimal(value):
    """The shortest text of a 32-bit float, as a Rust literal."""
    text = f"{float(value):.7g}"
    return text if "." in text else text + ".0"


def default_power_rows(client, tables):
    """The SpellPower rows of difficulty 0: SpellPowerDifficulty names the rows of the others."""
    rows = tables.rows("SpellPower")
    if client not in CLIENTS_WITH_POWER_DIFFICULTIES:
        return rows
    others = {row["ID"] for row in tables.rows("SpellPowerDifficulty") if row["DifficultyID"] != "0"}
    return [row for row in rows if row["ID"] not in others]


def cost_name(tables, row):
    """The name that a cost has instead of the name of its power type."""
    if row["PowerDisplayID"] != "0":
        display = tables.by_id("PowerDisplay").get(int(row["PowerDisplayID"]))
        return f".with_display({json.dumps(display['GlobalStringBaseTag'])})" if display else ""
    if row["AltPowerBarID"] != "0":
        bar = tables.by_id("UnitPowerBar").get(int(row["AltPowerBarID"]))
        return f".with_bar({json.dumps(bar['Cost_lang'])})" if bar else ""
    return ""


def power_text(tables, row):
    return (
        f"cost({row['SpellID']}, {row['PowerType']}, {row['ManaCost']}, "
        f"({decimal(row['PowerCostPct'])}, {decimal(row['PowerCostMaxPct'])}), "
        f"({row['ManaPerSecond']}, {decimal(row['PowerPctPerSecond'])}), "
        f"{row['RequiredAuraSpellID']}, {row['OptionalCost']}){cost_name(tables, row)}"
    )


def write_slice(client, tables, folder, title, rows):
    comments = [line.replace("#", "//", 1) for line in tables.header(f"{title} of {client}")]
    comments.append("// Generated by tools/gen_spell_recovery.py")
    output = ROOT / f"data/blizzard/{folder}/{client}.rs"
    output.parent.mkdir(exist_ok=True)
    output.write_text("\n".join([*comments, "&[", *(f"    {row}," for row in rows), "]"]) + "\n")
    print(client, folder, len(rows), "rows,", output.stat().st_size, "bytes")


def write_power(client, cache):
    tables = Tables(client, cache)
    source = default_power_rows(client, tables)
    rows = sorted(source, key=lambda row: (int(row["SpellID"]), int(row["OrderIndex"]), int(row["ID"])))
    texts = [power_text(tables, row) for row in rows]
    write_slice(client, tables, "spell_power", "Spell costs", texts)


def write_power_types(client, cache):
    tables = Tables(client, cache)
    types = [
        f"power_type({row['PowerTypeEnum']}, {json.dumps(row['NameGlobalStringTag'])}, "
        f"{json.dumps(row['CostGlobalStringTag'])}, {row['DisplayModifier']}, "
        f"{row['MaxBasePower']}, {row['DefaultPower']})"
        for row in sorted(tables.rows("PowerType"), key=lambda row: int(row["PowerTypeEnum"]))
    ]
    write_slice(client, tables, "power_types", "Power types", types)


def write_class_power(client, cache):
    tables = Tables(client, cache)
    classes = [f"({ident}, {row['DisplayPower']})" for ident, row in sorted(tables.by_id("ChrClasses").items())]
    write_slice(client, tables, "class_power", "Displayed power of the classes", classes)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", help="directory of the DB2 CSV files; missing files are downloaded")
    cache = parser.parse_args().cache
    folder = ROOT / "data/blizzard/spell_recovery"
    provenance = {client: write_recovery(client, cache, folder) for client in CLIENTS}
    (folder / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    for client in CLIENTS:
        write_power(client, cache)
        write_power_types(client, cache)
        write_class_power(client, cache)


if __name__ == "__main__":
    main()
