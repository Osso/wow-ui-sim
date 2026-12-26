"""Generate data/spell_recovery/<client>.rs and data/spell_power/<client>.rs.

Recovery: SpellCooldowns, SpellCategories, SpellCategory and SpellMisc,
difficulty 0, one row for each spell with a cooldown, a shared cooldown category,
charges or the global cooldown.
Power: SpellPower, in the units of the table. Both files are slices, sorted by
spell ID. Retail, PTR and Forever have rows only for the spells of the simulator
catalogue, and recovery rows also for the use spells of items. Anniversary uses the files of Era.

Usage: python3 tools/gen_spell_recovery.py CACHE_DIR
"""

import re
import sys

from classic_db2 import MAINLINE_BUILDS, Tables
from gen_cast_times import ROOT

CLIENTS = ("era", "wrath", "mists", *MAINLINE_BUILDS)
# The StartRecoveryCategory of the global cooldown.
GLOBAL_CATEGORY = 133
# Haste does not change the global cooldown of these spells (clean room answer
# 147, item 2): SpellCategories.DefenseType and bits of SpellMisc.Attributes_0.
UNHASTED_DEFENSE_TYPES = ("2", "3")
UNHASTED_ATTRIBUTES = 0x02 | 0x10
NO_CHARGES = "(0, 0, 0)"


def source_ids(path, pattern):
    ids = {int(spell) for spell in re.findall(pattern, (ROOT / path).read_text(), re.MULTILINE)}
    if not ids:
        raise SystemExit(f"{path}: no spell IDs")
    return ids


def catalogue_ids(client):
    """The spells of `src/spells.rs::get_spell` on Retail, PTR or Forever."""
    ids = source_ids("crates/sim-data/data/spells.rs", r"^ {12}(\d+),$")
    if client in ("retail", "ptr"):
        ids |= source_ids("data/db2/retail-12.1.5.70783/SpellMisc-class-spellbook-subset.csv", r",(\d+)$")
    if client == "wowforever":
        ids |= source_ids("src/forever_starter_spells.rs", r"^ +(\d+)u32 =>")
        ids |= source_ids("src/c_api/forever_talents/spell_catalog.rs", r"^ +(\d+)u32 =>")
        ids |= source_ids("data/forever-spell-ids.txt", r"^(\d+)$")
        ids |= source_ids("data/spellbook/wowforever.tsv", r"^S\t(\d+)\t")
    return ids


def use_spell_ids(client):
    """The use spells (trigger type 0) of the committed item effects."""
    return source_ids(f"crates/sim-data-profile/data/item_effects_{client}.rs", r"^\s*\(\d+, \d+, (\d+), 0, \d+\)")


def default_rows(tables, table):
    return {int(row["SpellID"]): row for row in tables.rows(table) if row["DifficultyID"] == "0"}


def charge_text(categories, category):
    """(category, charges, milliseconds of one charge), or zeros without charges."""
    row = categories.get(int(category), {})
    charges, time = int(row.get("MaxCharges", 0)), int(row.get("ChargeRecoveryTime", 0))
    return f"({category}, {charges}, {time})" if charges > 0 and time > 0 else NO_CHARGES


def is_hasted(groups, misc):
    attributes = int(misc.get("Attributes_0", 0))
    return groups.get("DefenseType") not in UNHASTED_DEFENSE_TYPES and not attributes & UNHASTED_ATTRIBUTES


def recovery_rows(tables, selected):
    """Yield (spell, own ms, category, category ms, global ms or -1, hasted, charges)."""
    cooldowns = default_rows(tables, "SpellCooldowns")
    categories = default_rows(tables, "SpellCategories")
    misc = default_rows(tables, "SpellMisc")
    charge_categories = tables.by_id("SpellCategory")
    rows = []
    for spell in sorted(filter(selected, cooldowns.keys() | categories.keys())):
        times, groups = cooldowns.get(spell, {}), categories.get(spell, {})
        uses_global = int(groups.get("StartRecoveryCategory", 0)) == GLOBAL_CATEGORY
        rows.append((
            spell,
            int(times.get("RecoveryTime", 0)),
            int(groups.get("Category", 0)),
            int(times.get("CategoryRecoveryTime", 0)),
            int(times.get("StartRecoveryTime", 0)) if uses_global else -1,
            uses_global and is_hasted(groups, misc.get(spell, {})),
            charge_text(charge_categories, groups.get("ChargeCategory", "0")),
        ))
    shared = {row[2] for row in rows if row[2] and row[3]}
    return [
        f"({', '.join(map(str, row[:5]))}, {str(row[5]).lower()}, {row[6]})"
        for row in rows
        if row[1] or row[3] or row[4] >= 0 or row[2] in shared or row[6] != NO_CHARGES
    ]


def decimal(value):
    """The shortest text of a 32-bit float, as a Rust literal."""
    text = f"{float(value):.7g}"
    return text if "." in text else text + ".0"


def power_rows(tables, selected):
    rows = [row for row in tables.rows("SpellPower") if selected(int(row["SpellID"]))]
    rows.sort(key=lambda row: (int(row["SpellID"]), int(row["OrderIndex"]), int(row["ID"])))
    for row in rows:
        yield (
            f"cost({row['SpellID']}, {row['PowerType']}, {row['ManaCost']}, "
            f"({decimal(row['PowerCostPct'])}, {decimal(row['PowerCostMaxPct'])}), {decimal(row['ManaPerSecond'])}, "
            f"{row['RequiredAuraSpellID']}, {row['OptionalCost']})"
        )


def write_slice(client, tables, folder, title, rows):
    comments = [line.replace("#", "//", 1) for line in tables.header(f"{title} of {client}")]
    comments.append("// Generated by tools/gen_spell_recovery.py")
    output = ROOT / f"data/{folder}/{client}.rs"
    output.parent.mkdir(exist_ok=True)
    output.write_text("\n".join([*comments, "&[", *(f"    {row}," for row in rows), "]"]) + "\n")
    print(client, folder, len(rows), "rows,", output.stat().st_size, "bytes")


def write_recovery(client, cache, catalogue):
    spells = catalogue and catalogue | use_spell_ids(client)
    tables = Tables(client, cache)
    rows = recovery_rows(tables, lambda spell: spells is None or spell in spells)
    write_slice(client, tables, "spell_recovery", "Spell recovery", rows)


def main(cache):
    for client in CLIENTS:
        catalogue = catalogue_ids(client) if client in MAINLINE_BUILDS else None
        write_recovery(client, cache, catalogue)
        tables = Tables(client, cache)
        selected = lambda spell: catalogue is None or spell in catalogue
        write_slice(client, tables, "spell_power", "Spell costs", list(power_rows(tables, selected)))


if __name__ == "__main__":
    main(sys.argv[1])
