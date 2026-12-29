#!/usr/bin/env python3
"""Generate the garrison follower catalogue: followers, classes, abilities and their links.

Usage: tools/gen_garrison_followers.py [--cache DIR]
Writes crates/sim-data/data/garrison_followers.tsv. Retail and PTR have the same rows; the
other clients have none of the Garr* tables.

Rows (tab-separated; `\\n` is a line break in a text):
  F  follower: ID, garrison type, follower type, title, quality, level, weapon and armor item
     level, ChrClasses ID, flags, gender, covenant
  S  side of a follower: ID, faction (0 Horde, 1 Alliance, 2 both), creature, name, display,
     race, class spec, source text, source type, icon, item set, texture kit
  T  follower type: ID, garrison type, soft cap, building-type cap, item level cap, level bias,
     item level bias, flags
  Q  quality: follower type, quality, class spec, XP to the next one, abilities, traits
  C  class spec: ID, name, male name, female name, atlas, item set, limit, flags
  A  ability: ID, name, description, category, follower type, icon, other faction's ability, flags
  G  ability category: ID, name
  M  mechanic type: ID, name, description, icon, category
  E  ability effect with a mechanic: ability, action, target type, mechanic type
  X  abilities of a follower in order: follower, faction (0 or 1), ability IDs with commas
  I  item of an item set: set, slot, minimum item level, item
"""

import argparse
from pathlib import Path

from classic_db2 import Tables

OUTPUT = Path(__file__).resolve().parent.parent / "crates/sim-data/data/garrison_followers.tsv"
PLAIN_ROWS = (
    ("T", "GarrFollowerType", "ID GarrTypeID MaxFollowers MaxFollowerBuildingType MaxItemLevel LevelRangeBias ItemLevelRangeBias Flags"),
    ("Q", "GarrFollowerQuality", "GarrFollowerTypeID Quality ClassSpecID XpToNextQuality AbilityCount TraitCount"),
    ("A", "GarrAbility", "ID Name_lang Description_lang GarrAbilityCategoryID GarrFollowerTypeID IconFileDataID FactionChangeGarrAbilityID Flags"),
    ("G", "GarrAbilityCategory", "ID Name_lang"),
    ("M", "GarrMechanicType", "ID Name_lang Description_lang IconFileDataID Category"),
    ("I", "GarrFollItemSetMember", "GarrFollItemSetID ItemSlot MinItemLevel ItemID"),
)
FOLLOWER = "ID GarrTypeID GarrFollowerTypeID TitleName_lang Quality FollowerLevel ItemLevelWeapon ItemLevelArmor ChrClassID Flags Gender CovenantID"
BOTH_FACTIONS = 2
EFFECT = "GarrAbilityID AbilityAction AbilityTargetType GarrMechanicTypeID"


def line(tag, values):
    texts = (str(value).replace("\r", "").replace("\t", " ").replace("\n", "\\n") for value in values)
    return "\t".join((tag, *texts))


def pick(row, columns):
    return [row[column] for column in columns.split()]


def name_of(rows, key, column):
    """Text of a linked row; the link 0 has none. A broken link is an error."""
    return rows[int(key)][column] if int(key) else ""


def side_values(tables, follower, side):
    creature = follower[f"{side}CreatureID"]
    creatures = tables.by_id("Creature")
    return [
        creature,
        name_of(creatures, creature, "Name_lang"),
        name_of(creatures, creature, "DisplayID_0") or 0,
        follower[f"{side}GarrFollRaceID"],
        follower[f"{side}GarrClassSpecID"],
        follower[f"{side}SourceText_lang"],
        follower[f"{side}SourceTypeEnum"],
        follower[f"{side}IconFileDataID"],
        follower[f"{side}GarrFollItemSetID"],
        name_of(tables.by_id("UiTextureKit"), follower[f"{side}UITextureKitID"], "KitPrefix"),
    ]


def side_rows(tables, follower):
    horde, alliance = (side_values(tables, follower, side) for side in ("Horde", "Alliance"))
    if horde == alliance:
        return [line("S", [follower["ID"], BOTH_FACTIONS, *horde])]
    return [line("S", [follower["ID"], faction, *values]) for faction, values in enumerate((horde, alliance))]


def ability_link_rows(tables):
    links = {}
    for row in sorted(tables.rows("GarrFollowerXAbility"), key=lambda row: (int(row["OrderIndex"]), int(row["ID"]))):
        key = (int(row["GarrFollowerID"]), int(row["FactionIndex"]))
        links.setdefault(key, []).append(row["GarrAbilityID"])
    return [line("X", [*key, ",".join(abilities)]) for key, abilities in sorted(links.items())]


def class_spec_row(tables, row):
    atlas = name_of(tables.by_id("UiTextureAtlasMember"), row["UiTextureAtlasMemberID"], "CommittedName")
    names = pick(row, "ID ClassSpec_lang ClassSpec_Male_lang ClassSpec_Female_lang")
    return line("C", [*names, atlas, *pick(row, "GarrFollItemSetID FollowerClassLimit Flags")])


def catalogue(tables):
    for _, follower in sorted(tables.by_id("GarrFollower").items()):
        yield line("F", pick(follower, FOLLOWER))
        yield from side_rows(tables, follower)
    for _, row in sorted(tables.by_id("GarrClassSpec").items()):
        yield class_spec_row(tables, row)
    for tag, table, columns in PLAIN_ROWS:
        for _, row in sorted(tables.by_id(table).items()):
            yield line(tag, pick(row, columns))
    for _, row in sorted(tables.by_id("GarrAbilityEffect").items()):
        if int(row["GarrMechanicTypeID"]):
            yield line("E", pick(row, EFFECT))
    yield from ability_link_rows(tables)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--cache", default="/tmp/garrison-followers-db2")
    cache = parser.parse_args().cache
    retail, ptr = Tables("retail", cache), Tables("ptr", cache)
    rows = list(catalogue(retail))
    if rows != list(catalogue(ptr)):
        raise ValueError("Retail and PTR differ: write one file for each client")
    header = retail.header("Garrison followers. Generated by tools/gen_garrison_followers.py, which lists the columns.")
    OUTPUT.write_text("\n".join([*header, *rows, ""]), encoding="utf-8")
    print(f"{len(rows)} rows in {OUTPUT}")


if __name__ == "__main__":
    main()
