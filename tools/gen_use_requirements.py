#!/usr/bin/env python3
"""Write what a player must have to use an item, a set or an enchantment: `data/blizzard/use_requirements/`.

Usage: gen_use_requirements.py CACHE_DIR [CLIENT...]

The build of each client is in `classic_db2.py`. Each client has seven files, sorted by ID, with the columns of
`item_effect_texts.rs`. A value without a requirement is 0:

- `CLIENT-items.tsv`: item, races, `skill rank ability faction standing`. The races are "", `A` (Alliance only), `H`
  (Horde only), `!A` or `!H` (the same by a flag of the item) or a hexadecimal mask of `ChrRaces.PlayableRaceBit`.
  Wrath has only masks: it has no string for a side;
- `CLIENT-sets.tsv`: item set, an empty column, `skill rank`;
- `CLIENT-enchantments.tsv`: enchantment, an empty column, `skill rank level`;
- `CLIENT-races.tsv`: `PlayableRaceBit`, side (`A`, `H` or `N`), name;
- `CLIENT-skills.tsv`: skill line, `r` for a riding skill, name;
- `CLIENT-abilities.tsv`: spell, the riding skill that it gives or an empty column, name;
- `CLIENT-factions.tsv`: faction, an empty column, name.

The last three files have only the names that the first three need.
"""

import argparse
import json

from classic_db2 import BUILDS, MAINLINE_BUILDS, Tables
from gen_item_effect_texts import ROOT, write_rows

OUTPUT = ROOT / "data/blizzard/use_requirements"
CLIENTS = sorted(BUILDS | MAINLINE_BUILDS)
SIDES = {0: "A", 1: "H", 2: "N"}
# `ChrRaces.Flags`: no player can have the race (VERIFIED, clean room answer 627: the race list leaves it out).
NOT_PLAYABLE = 0x1
# `ItemSparse.Flags_1`, which counts only for an item of all races. VERIFIED (clean room answer 627): Mists does not
# read it. INFERRED: Wrath, Era and Anniversary do as Mists.
SIDE_FLAGS = {0x1: "!H", 0x2: "!A"}
# Spells of the skill line Riding, with the skill that each gives.
RIDING = {33388: 75, 33391: 150, 34090: 225, 34091: 300, 90265: 375}
# A riding skill of one race, for example Wolf Riding, has one spell.
RACE_RIDING = 75
RIDING_NAME = " Riding"


def race_rows(tables):
    """`(bit, side, name)` of each race that a player can have."""
    for row in tables.rows("ChrRaces"):
        bit = int(row["PlayableRaceBit"])
        if bit >= 0 and not int(row["Flags"]) & NOT_PLAYABLE:
            yield bit, SIDES[int(row["Alliance"])], row["Name_lang"]


def race_mask(row):
    """The 64 bits of the item. Wrath has one column, the other clients have two."""
    columns = sorted(name for name in row if name.startswith("AllowableRace"))
    return sum((int(row[name]) & 0xFFFFFFFF) << 32 * place for place, name in enumerate(columns))


def allowed_races(row, races, reads_flags, names_sides):
    """The race column of `CLIENT-items.tsv`."""
    every = sum(1 << bit for bit, _, _ in races)
    mask = race_mask(row) & every
    if mask in (0, every):
        return SIDE_FLAGS.get(int(row["Flags_1"]) & 0x3, "") if reads_flags else ""
    if not names_sides:
        return f"{mask:x}"
    of_side = {sum(1 << bit for bit, owner, _ in races if owner == side): side for side in "AH"}
    return of_side.get(mask, f"{mask:x}")


def skill(row, column, names):
    """`(skill line, rank)`; a skill line without a name is no requirement."""
    line = int(row[column])
    return (line, int(row["RequiredSkillRank"])) if line in names else (0, 0)


def item_rows(tables, races, names, reads_flags, names_sides):
    for row in tables.rows("ItemSparse"):
        faction = int(row["MinFactionID"])
        values = [*skill(row, "RequiredSkill", names), int(row["RequiredAbility"])]
        values += [faction, int(row["MinReputation"]) if faction else 0]
        allowed = allowed_races(row, races, reads_flags, names_sides)
        if allowed or any(values):
            yield int(row["ID"]), allowed, values


def owner_rows(tables, table, column, names):
    """The requirements of the sets or of the enchantments."""
    for row in tables.rows(table):
        values = [*skill(row, column, names)]
        if table == "SpellItemEnchantment":
            values.append(int(row["MinLevel"]))
        if any(values):
            yield int(row["ID"]), "", values


def riding_skill(spell, name):
    return RIDING.get(spell) or (RACE_RIDING if name.endswith(RIDING_NAME) else "")


def riding_flag(_line, name):
    return "r" if name.endswith("Riding") else ""


def used_names(tables, table, column, used, flag=lambda _key, _name: ""):
    rows = tables.by_id(table)
    return [(key, flag(key, rows[key][column]), rows[key][column]) for key in sorted(used - {0})]


def read_client(tables, reads_flags, names_sides=True):
    """The rows of each file."""
    lines = {key for key, row in tables.by_id("SkillLine").items() if row["DisplayName_lang"]}
    races = sorted(race_rows(tables))
    items = sorted(item_rows(tables, races, lines, reads_flags, names_sides))
    sets = sorted(owner_rows(tables, "ItemSet", "RequiredSkill", lines))
    enchantments = sorted(owner_rows(tables, "SpellItemEnchantment", "RequiredSkillID", lines))
    skills = {values[0] for _, _, values in items + sets + enchantments}
    return {
        "items": items,
        "sets": sets,
        "enchantments": enchantments,
        "races": races,
        "skills": used_names(tables, "SkillLine", "DisplayName_lang", skills, riding_flag),
        "abilities": used_names(tables, "SpellName", "Name_lang", {row[2][2] for row in items}, riding_skill),
        "factions": used_names(tables, "Faction", "Name_lang", {row[2][3] for row in items}),
    }


def text(value):
    return " ".join(map(str, value)) if isinstance(value, list) else value


def write_client(client, cache):
    tables = Tables(client, cache)
    files = read_client(tables, client in MAINLINE_BUILDS, names_sides=client != "wrath")
    for name, rows in files.items():
        write_rows(OUTPUT / f"{client}-{name}.tsv", [(key, flag, text(value)) for key, flag, value in rows])
    print(client, {name: len(rows) for name, rows in files.items()})
    return {
        "build": tables.build,
        "source": "https://wago.tools/db2",
        "sha256": dict(sorted(tables.used.items())),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", metavar="CACHE_DIR")
    parser.add_argument("clients", metavar="CLIENT", nargs="*", help=", ".join(CLIENTS))
    args = parser.parse_args()
    if unknown := set(args.clients) - set(CLIENTS):
        parser.error(f"unknown client: {', '.join(sorted(unknown))}")
    OUTPUT.mkdir(exist_ok=True)
    path = OUTPUT / "provenance.json"
    provenance = json.loads(path.read_text()) if path.exists() else {}
    for client in args.clients or CLIENTS:
        provenance[client] = write_client(client, args.cache)
    path.write_text(json.dumps(provenance, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
