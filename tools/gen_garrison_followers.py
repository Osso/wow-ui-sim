#!/usr/bin/env python3
"""Generate the garrison follower catalogue: followers, classes, abilities and their links.

Usage: tools/gen_garrison_followers.py [--cache DIR]
Writes crates/sim-data/data/blizzard/garrison_followers.tsv (format: tools/garrison_rows.py).

  F  follower: ID, garrison type, follower type, title, quality, level, weapon and armor item
     level, ChrClasses ID, flags, gender, covenant, vitality, flavor text
  S  side of a follower: ID, faction (0 Horde, 1 Alliance, 2 both), creature, name, display,
     race, class spec, source text, source type, icon, item set, texture kit, abilities in order
  T  follower type: ID, garrison type, soft cap, building-type cap, item level cap, level bias,
     item level bias, flags
  Q  quality: follower type, quality, class spec, XP to the next one, abilities, traits
  C  class spec: ID, name, male name, female name, atlas, item set, limit, flags
  A  ability: ID, name, description, category, follower type, icon, other faction's ability, flags
  G  ability category: ID, name
  M  mechanic type: ID, name, description, icon, category
  E  ability effect with a mechanic or one of PLAIN_ACTIONS: ability, action, target type, mechanic
     type, weight at no and at full bias, value, record
  I  item of an item set: set, slot, minimum item level, item
  P  spell that waits for a follower or a mission: ID, 1 for a mission, its FOLLOWER_EFFECTS, and of each one
     the first value (effect 244: the ability that it gives), the follower type or 0, and the amount
"""

import ast
import operator
import re

from garrison_rows import atlas, id_list, line, link_text, pick, plain_rows, texture_kit, write_catalogue

PLAIN_ROWS = (
    ("T", "GarrFollowerType", "ID GarrTypeID MaxFollowers MaxFollowerBuildingType MaxItemLevel LevelRangeBias ItemLevelRangeBias Flags"),
    ("Q", "GarrFollowerQuality", "GarrFollowerTypeID Quality ClassSpecID XpToNextQuality AbilityCount TraitCount"),
    ("G", "GarrAbilityCategory", "ID Name_lang"),
    ("M", "GarrMechanicType", "ID Name_lang Description_lang IconFileDataID Category"),
    ("I", "GarrFollItemSetMember", "GarrFollItemSetID ItemSlot MinItemLevel ItemID"),
)
FOLLOWER = "ID GarrTypeID GarrFollowerTypeID TitleName_lang Quality FollowerLevel ItemLevelWeapon ItemLevelArmor ChrClassID Flags Gender CovenantID Vitality"
ABILITY = "GarrAbilityCategoryID GarrFollowerTypeID IconFileDataID FactionChangeGarrAbilityID Flags"
EFFECT = "GarrAbilityID AbilityAction AbilityTargetType GarrMechanicTypeID CombatWeightBase CombatWeightMax ActionValueFlat ActionRecordID"
# Success chance, experience, currency reward, mission time, mentor, troop deaths, bonus loot,
# troop recovery, mission cost.
PLAIN_ACTIONS = ("2", "4", "8", "17", "18", "27", "29", "35", "39")
# The effects that the client tests (clean room answers 398 and 523-E): item level, durability,
# experience, other abilities, an ability, experience.
FOLLOWER_EFFECTS = ("80", "146", "231", "233", "244", "287")
FOLLOWER_TARGET, MISSION_TARGET = 0x100000, 0x4000000  # SpellTargetRestrictions.Targets
EFFECT_VALUES = {"a": "ActionValueFlat", "b": "CombatWeightBase", "m": "CombatWeightMax", "h": "ActionHours"}
OPERATORS = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul, ast.Div: operator.truediv}
BOTH_FACTIONS = 2


def side_values(tables, follower, side, abilities):
    creature = follower[f"{side}CreatureID"]
    creatures = tables.by_id("Creature")
    return [
        creature,
        link_text(creatures, creature, "Name_lang"),
        link_text(creatures, creature, "DisplayID_0") or 0,
        follower[f"{side}GarrFollRaceID"],
        follower[f"{side}GarrClassSpecID"],
        follower[f"{side}SourceText_lang"],
        follower[f"{side}SourceTypeEnum"],
        follower[f"{side}IconFileDataID"],
        follower[f"{side}GarrFollItemSetID"],
        texture_kit(tables, follower[f"{side}UITextureKitID"]),
        id_list(abilities),
    ]


def side_rows(tables, follower, links):
    sides = [
        side_values(tables, follower, side, links.get((follower["ID"], str(faction)), []))
        for faction, side in enumerate(("Horde", "Alliance"))
    ]
    if sides[0] == sides[1]:
        return [line("S", [follower["ID"], BOTH_FACTIONS, *sides[0]])]
    return [line("S", [follower["ID"], faction, *values]) for faction, values in enumerate(sides)]


def ability_links(tables):
    """The abilities of each (follower, faction) in their order."""
    links = {}
    for row in sorted(tables.rows("GarrFollowerXAbility"), key=lambda row: (int(row["OrderIndex"]), int(row["ID"]))):
        links.setdefault((row["GarrFollowerID"], row["FactionIndex"]), []).append(row["GarrAbilityID"])
    return links


def class_spec_row(tables, row):
    names = pick(row, "ID ClassSpec_lang ClassSpec_Male_lang ClassSpec_Female_lang")
    return line("C", [*names, atlas(tables, row["UiTextureAtlasMemberID"]), *pick(row, "GarrFollItemSetID FollowerClassLimit Flags")])


def calculate(node):
    if isinstance(node, ast.BinOp):
        return OPERATORS[type(node.op)](calculate(node.left), calculate(node.right))
    if isinstance(node, ast.UnaryOp):
        return -calculate(node.operand)
    return node.value


def described(tables, text):
    """The text with the values of the effects: `$a507` is a column of effect 507, `${...}` a calculation."""
    effects = tables.by_id("GarrAbilityEffect")

    def value(link):
        effect = effects.get(int(link[2]))  # some texts name an effect that has no row any more
        return effect[EFFECT_VALUES[link[1]]] if effect else "0"

    text = re.sub(r"\$([abmh])(\d+)", value, text)
    return re.sub(r"\$\{([^}$]*)\$?\}", lambda sum_: f"{calculate(ast.parse(sum_[1], mode='eval').body):.4g}", text)


def ability_row(tables, row):
    return line("A", [row["ID"], row["Name_lang"], described(tables, row["Description_lang"]), *pick(row, ABILITY)])


def is_used(effect):
    return int(effect["GarrMechanicTypeID"]) or effect["AbilityAction"] in PLAIN_ACTIONS


def spell_rows(tables):
    effects = {}
    for row in tables.rows("SpellEffect"):
        if row["DifficultyID"] == "0" and row["Effect"] in FOLLOWER_EFFECTS:
            effects.setdefault(row["SpellID"], []).append(row)
    masks = {row["SpellID"]: int(row["Targets"]) for row in tables.rows("SpellTargetRestrictions") if row["DifficultyID"] == "0"}
    for spell in sorted((spell for spell, mask in masks.items() if mask & (FOLLOWER_TARGET | MISSION_TARGET)), key=int):
        found = sorted(effects.get(spell, []), key=lambda row: int(row["EffectIndex"]))
        lists = (id_list(row[column] for row in found) for column in ("Effect", "EffectMiscValue_0", "EffectMiscValue_1", "EffectBasePointsF"))
        yield line("P", [spell, int(masks[spell] & MISSION_TARGET != 0), *lists])


def catalogue(tables):
    links = ability_links(tables)
    for _, follower in sorted(tables.by_id("GarrFollower").items()):
        flavor = link_text(tables.by_id("GarrString"), follower["HordeFlavorGarrStringID"], "Text_lang")
        yield line("F", [*pick(follower, FOLLOWER), flavor])
        yield from side_rows(tables, follower, links)
    for _, row in sorted(tables.by_id("GarrClassSpec").items()):
        yield class_spec_row(tables, row)
    for _, row in sorted(tables.by_id("GarrAbility").items()):
        yield ability_row(tables, row)
    yield from plain_rows(tables, PLAIN_ROWS)
    for _, row in sorted(tables.by_id("GarrAbilityEffect").items()):
        if is_used(row):
            yield line("E", pick(row, EFFECT))
    yield from spell_rows(tables)


if __name__ == "__main__":
    write_catalogue(__doc__, "followers", catalogue)
