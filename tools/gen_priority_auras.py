"""Generate data/blizzard/priority_auras.tsv: the spells of C_Spell.IsPriorityAura for each client.

A spell is in the list if SpellMisc.Attributes_14 has the mask 256 (clean room answer 496, Q1).
The client reads the row of the current difficulty. No spell has rows that differ in this bit;
the generator stops if one does. Anniversary reads the Era table.
"""

import sys
from pathlib import Path

from classic_db2 import Tables, cache_argument
from gen_item_use import effect_build

OUTPUT = Path(__file__).resolve().parent.parent / "data/blizzard/priority_auras.tsv"
CLIENTS = ("retail", "ptr", "wowforever", "mists", "wrath", "era")
PRIORITY_AURA = 0x100


def priority_auras(rows):
    flags = {}
    for row in rows:
        flags.setdefault(int(row["SpellID"]), set()).add(int(row["Attributes_14"]) & PRIORITY_AURA != 0)
    mixed = [spell for spell, values in flags.items() if len(values) > 1]
    if mixed:
        sys.exit(f"the difficulties of these spells differ: {mixed}")
    return sorted(spell for spell, values in flags.items() if True in values)


def main():
    cache = cache_argument(__doc__)
    lines = ["# Spells of C_Spell.IsPriorityAura: client, spells. SpellMisc of https://wago.tools/db2"]
    for client in CLIENTS:
        tables = Tables(client, cache, effect_build(client))
        spells = priority_auras(tables.rows("SpellMisc"))
        lines.append(f"# {client} build {tables.build}, sha256 {tables.used['SpellMisc']}")
        lines.append(f"{client}\t{','.join(map(str, spells))}")
    OUTPUT.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
