"""Generate data/blizzard/range_modifiers.tsv: the spells that change the range of other spells.

A line is: client, spell, its effect from 1, flat or percent, the spells whose range it changes.
Tables: the auras 107 (flat) and 108 (percent) with the modifier 5 (range) of SpellEffect, and the
families of SpellClassOptions. Only spells with a range in data/blizzard/spell_ranges count.
See docs/specs/spell-tooltip-cost.md.
"""

from classic_db2 import Tables, cache_argument
from gen_cast_times import ROOT
from gen_item_use import effect_build
from gen_spell_ranges import NO_RANGE, spell_sets

CLIENTS = ("retail", "ptr", "wowforever")
KINDS = {"107": "flat", "108": "percent"}
RANGE = "5"


def family_mask(row, column):
    return sum((int(row[f"{column}_{part}"]) & 0xFFFFFFFF) << (32 * part) for part in range(4))


def families(tables):
    """Each spell with a range by its family: (spell, mask)."""
    with_range = {spell for spell, (_, *numbers) in spell_sets(tables).items() if tuple(numbers) != NO_RANGE}
    found = {}
    for row in tables.rows("SpellClassOptions"):
        if int(row["SpellID"]) in with_range:
            member = int(row["SpellID"]), family_mask(row, "SpellClassMask")
            found.setdefault(row["SpellClassSet"], []).append(member)
    return found


def client_lines(tables):
    members = families(tables)
    family_of = {row["SpellID"]: row["SpellClassSet"] for row in tables.rows("SpellClassOptions")}
    for row in tables.rows("SpellEffect"):
        if row["EffectAura"] not in KINDS or row["EffectMiscValue_0"] != RANGE or row["DifficultyID"] != "0":
            continue
        family, wanted = family_of.get(row["SpellID"], "0"), family_mask(row, "EffectSpellClassMask")
        changed = sorted(spell for spell, mask in members.get(family, ()) if mask & wanted)
        if family != "0" and changed:
            yield int(row["SpellID"]), int(row["EffectIndex"]) + 1, KINDS[row["EffectAura"]], *changed


def main():
    cache = cache_argument(__doc__)
    lines = ["# Range modifiers of https://wago.tools/db2, tools/gen_range_modifiers.py"]
    for client in CLIENTS:
        tables = Tables(client, cache, effect_build(client))
        rows = sorted(client_lines(tables))
        lines.append(f"# {client} build {tables.build}, sha256 {tables.used['SpellClassOptions']}")
        lines += ["\t".join(map(str, [client, *row])) for row in rows]
    (ROOT / "data/blizzard/range_modifiers.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
