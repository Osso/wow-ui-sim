"""Writes the passive spells that no spellbook lists, for the condition `a<ID>` of the spell texts (Retail, PTR, Mists).

CLASS_PASSIVES, `(class ID, spell ID)`: SkillRaceClassInfo gives the class skill line (category 7, one class). Its rows
of SkillLineAbility with AcquireMethod 2 whose spell is passive and hidden and has no level in SpellLevels.
SPECIALIZATION_PASSIVES of Mists, `(ChrSpecialization ID, spell ID)`: the passive spells of SpecializationSpells. Retail
and PTR use `crates/sim-data/data/blizzard/spec_display_spells.rs`.
"""

import argparse
from pathlib import Path

from classic_db2 import Tables
from spell_durations import PASSIVE, has

OUTPUT = Path(__file__).resolve().parent.parent / "crates/sim-data-profile/data/blizzard"
CLASS_CATEGORY = "7"
AUTOMATIC = "2"
HIDDEN = (0, 0x80)


def by_spell(tables, table):
    return {row["SpellID"]: row for row in tables.rows(table) if row["DifficultyID"] == "0"}


def class_lines(tables):
    """The skill lines of one class and the ID of the class."""
    categories = {row["ID"]: row["CategoryID"] for row in tables.rows("SkillLine")}
    masks = {
        row["SkillID"]: int(row["ClassMask"])
        for row in tables.rows("SkillRaceClassInfo")
        if categories.get(row["SkillID"]) == CLASS_CATEGORY
    }
    return {line: mask.bit_length() for line, mask in masks.items() if mask > 0 and mask.bit_count() == 1}


def class_passives(tables):
    lines, misc, levels = class_lines(tables), by_spell(tables, "SpellMisc"), by_spell(tables, "SpellLevels")
    return sorted(
        {
            (lines[row["SkillLine"]], int(row["Spell"]))
            for row in tables.rows("SkillLineAbility")
            if row["SkillLine"] in lines
            and row["AcquireMethod"] == AUTOMATIC
            and has(misc.get(row["Spell"]), PASSIVE)
            and has(misc.get(row["Spell"]), HIDDEN)
            and row["Spell"] not in levels
        }
    )


def specialization_passives(tables):
    misc = by_spell(tables, "SpellMisc")
    return sorted(
        {
            (int(row["SpecID"]), int(row["SpellID"]))
            for row in tables.rows("SpecializationSpells")
            if has(misc.get(row["SpellID"]), PASSIVE)
        }
    )


def table(name, key, rows):
    return [
        "",
        f"/// `({key} ID, spell ID)`, sorted.",
        f"pub static {name}: &[(u32, u32)] = &[",
        *(f"    ({owner}, {spell})," for owner, spell in rows),
        "];",
    ]


def write_client(client, cache):
    tables = Tables(client, cache)
    found = {("CLASS_PASSIVES", "class"): class_passives(tables)}
    if client == "mists":
        found["SPECIALIZATION_PASSIVES", "specialization"] = specialization_passives(tables)
    header = tables.header("Passive spells that no spellbook lists, by tools/gen_passive_auras.py.")
    lines = [line.replace("#", "//!", 1) for line in header]
    for (name, key), rows in found.items():
        lines += table(name, key, rows)
        print(client, name, len(rows), "rows")
    (OUTPUT / f"passive_auras_{client}.rs").write_text("\n".join(lines) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", help="directory of the DB2 CSV files; missing files are downloaded")
    cache = parser.parse_args().cache
    for client in ("retail", "ptr", "mists"):
        write_client(client, cache)


if __name__ == "__main__":
    main()
