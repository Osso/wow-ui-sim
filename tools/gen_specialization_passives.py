"""Writes the passive spells of each specialization of Mists for the conditions of the spell texts.

Rows of SpecializationSpells whose spell has the passive attribute, as `(ChrSpecialization ID, spell ID)`. Retail and
PTR use `crates/sim-data/data/spec_display_spells.rs`.
"""

import argparse
from pathlib import Path

from classic_db2 import Tables
from spell_amounts import PASSIVE, has

OUTPUT = Path(__file__).resolve().parent.parent / "crates/sim-data-profile/data/specialization_passives_mists.rs"


def passives(tables):
    misc = {row["SpellID"]: row for row in tables.rows("SpellMisc") if row["DifficultyID"] == "0"}
    return sorted(
        {
            (int(row["SpecID"]), int(row["SpellID"]))
            for row in tables.rows("SpecializationSpells")
            if has(misc.get(row["SpellID"]), PASSIVE)
        }
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", help="directory of the DB2 CSV files; missing files are downloaded")
    tables = Tables("mists", parser.parse_args().cache)
    rows = passives(tables)
    header = tables.header("The passive spells of the specializations, by tools/gen_specialization_passives.py.")
    lines = [
        *(line.replace("#", "//!", 1) for line in header),
        "",
        "/// `(specialization ID, spell ID)`, sorted.",
        "pub static SPECIALIZATION_PASSIVES: &[(u32, u32)] = &[",
        *(f"    ({specialization}, {spell})," for specialization, spell in rows),
        "];",
    ]
    OUTPUT.write_text("\n".join(lines) + "\n")
    print(len(rows), "rows")


if __name__ == "__main__":
    main()
