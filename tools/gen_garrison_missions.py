#!/usr/bin/env python3
"""Generate the garrison mission catalogue: missions, their encounters and mechanics.

Usage: tools/gen_garrison_missions.py [--cache DIR]
Writes crates/sim-data/data/blizzard/garrison_missions.tsv (format: tools/garrison_rows.py).

  M  mission: ID, name, location, description, map x, y, world x, y, garrison type, mission type,
     follower type, followers at most, cost, cost currency, offered texture, texture kit,
     environment mechanic, environment mechanic type, player condition, mission set, level,
     item level, duration, offer duration, base chance, base XP, overmax reward pack, follower
     death chance, area, flags, auto-combat scalar, its curve, environment caster
     (TravelDuration is 0 in all rows and is left out)
  Y  mission type: ID, name, atlas
  L  encounter of a mission: mission, order, board index, encounter or 0, encounter set or 0
  S  encounter set: ID, encounters
  N  encounter: ID, name, creature, portrait, texture kit, scale, height, flags, auto combatant,
     mechanics, mechanic sets
  H  mechanic: ID, mechanic type, factor, ability
  Z  mechanic set: ID, mechanics
  P  position of an offered mission: ID, x, y, texture kit
  F  follower that a mission names: mission, follower, follower set
"""

from garrison_rows import atlas, id_list, line, pick, plain_rows, texture_kit, write_catalogue

PLAIN_ROWS = (
    ("L", "GarrMissionXEncounter", "GarrMissionID OrderIndex BoardIndex GarrEncounterID GarrEncounterSetID"),
    ("H", "GarrMechanic", "ID GarrMechanicTypeID Factor GarrAbilityID"),
    ("F", "GarrMissionXFollower", "GarrMissionID GarrFollowerID GarrFollowerSetID"),
)
MISSION_TEXT = "ID Name_lang Location_lang Description_lang MapPos_0 MapPos_1 WorldPos_0 WorldPos_1 GarrTypeID GarrMissionTypeID GarrFollowerTypeID MaxFollowers MissionCost MissionCostCurrencyTypesID OfferedGarrMissionTextureID"
MISSION_RULES = "EnvGarrMechanicID EnvGarrMechanicTypeID PlayerConditionID GarrMissionSetID TargetLevel TargetItemLevel MissionDuration OfferDuration BaseCompletionChance BaseFollowerXP OvermaxRewardPackID FollowerDeathChance AreaID Flags AutoMissionScalar AutoMissionScalarCurveID AutoCombatantEnvCasterID"


def linked_ids(tables, table, owner, column):
    """The nonzero IDs of `column` for each owner, in the order of the row IDs."""
    links = {}
    for _, row in sorted(tables.by_id(table).items()):
        if int(row[column]):
            links.setdefault(int(row[owner]), []).append(row[column])
    return links


def list_rows(tag, links):
    return [line(tag, [owner, id_list(ids)]) for owner, ids in sorted(links.items())]


def mission_row(tables, row):
    return line("M", [*pick(row, MISSION_TEXT), texture_kit(tables, row["UiTextureKitID"]), *pick(row, MISSION_RULES)])


def encounter_rows(tables, encounter_sets):
    """The encounters that a mission can have."""
    used = {int(row["GarrEncounterID"]) for row in tables.rows("GarrMissionXEncounter")}
    used.update(int(encounter) for encounters in encounter_sets.values() for encounter in encounters)
    mechanics, mechanic_sets = (
        linked_ids(tables, "GarrEncounterXMechanic", "GarrEncounterID", column)
        for column in ("GarrMechanicID", "GarrMechanicSetID")
    )
    for encounter, row in sorted(tables.by_id("GarrEncounter").items()):
        if encounter in used:
            yield line("N", [
                *pick(row, "ID Name_lang CreatureID PortraitFileDataID"),
                texture_kit(tables, row["UiTextureKitID"]),
                *pick(row, "UiAnimScale UiAnimHeight Flags AutoCombatantID"),
                id_list(mechanics.get(encounter, [])),
                id_list(mechanic_sets.get(encounter, [])),
            ])


def catalogue(tables):
    for _, row in sorted(tables.by_id("GarrMission").items()):
        yield mission_row(tables, row)
    for _, row in sorted(tables.by_id("GarrMissionType").items()):
        yield line("Y", [*pick(row, "ID Name_lang"), atlas(tables, row["UiTextureAtlasMemberID"])])
    encounter_sets = linked_ids(tables, "GarrEncounterSetXEncounter", "GarrEncounterSetID", "GarrEncounterID")
    yield from list_rows("S", encounter_sets)
    yield from encounter_rows(tables, encounter_sets)
    yield from list_rows("Z", linked_ids(tables, "GarrMechanicSetXMechanic", "GarrMechanicSetID", "GarrMechanicID"))
    for _, row in sorted(tables.by_id("GarrMissionTexture").items()):
        yield line("P", [*pick(row, "ID Pos_0 Pos_1"), texture_kit(tables, row["UiTextureKitID"])])
    yield from plain_rows(tables, PLAIN_ROWS)


if __name__ == "__main__":
    write_catalogue(__doc__, "missions", catalogue)
