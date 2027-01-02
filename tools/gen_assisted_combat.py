"""Generate data/blizzard/assisted_combat.tsv: the spells of the combat rotation of each specialization.

Retail and PTR have the same rows; Forever has none. A step with a rule of type 70 is not in
`C_AssistedCombat.GetRotationSpells`. VERIFIED on Retail and Forever (clean-room answer 656, Q2).
"""

from pathlib import Path

from classic_db2 import Tables, cache_argument

OUTPUT = Path(__file__).resolve().parent.parent / "data/blizzard/assisted_combat.tsv"
HIDING_RULE = "70"


def main():
    tables = Tables("retail", cache_argument(__doc__))
    hidden = {row["AssistedCombatStepID"] for row in tables.rows("AssistedCombatRule") if row["ConditionType"] == HIDING_RULE}
    spells = {}
    for step in tables.rows("AssistedCombatStep"):
        if step["ID"] not in hidden:
            spells.setdefault(step["AssistedCombatID"], set()).add(int(step["SpellID"]))
    lines = tables.header("Rotation spells: specialization, spells")
    for row in sorted(tables.rows("AssistedCombat"), key=lambda row: int(row["ChrSpecializationID"])):
        rotation = ",".join(map(str, sorted(spells.get(row["ID"], ()))))
        lines.append(f"{row['ChrSpecializationID']}\t{rotation}")
    OUTPUT.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
