# Garrison adventures

The covenant adventure calls and the Cypher equipment level of `C_Garrison` on Retail, PTR and Forever. Evidence: clean-room answer 510 (Retail 12.1.5.70688, Forever 1.60.1.70707) and the DB2 tables of the client builds. The stock callers are `Blizzard_CovenantMissionUI.lua`, `Blizzard_AdventuresCompleteScreen.lua` and `Blizzard_OrderHallTalents.lua`.

## What it must do

- [ ] The simulator has no owned followers, thus a mission has no members. For this state VERIFIED:
  - `AddFollowerToMission` returns false and `RemoveFollowerFromMission` returns nothing; neither sends an event.
  - `GetAutoMissionBoardState`, `GetAutoMissionTargetingInfo`, `GetAutoMissionTargetingInfoForSpell`, `GetAutoTroops` and `GetMissionCompleteEncounters` return an empty table.
  - `GetAutoMissionEnvironmentEffect` and `GetFollowerAutoCombatStats` return nil.
  - `IsEnvironmentCountered`, `IsFollowerOnCompletedMission` and `RegenerateCombatLog` return false.
  - `RushHealFollower`, `RushHealAllFollowers` and `SetAutoCombatSpellFastForward` return nothing and send no local event.
- [ ] `GetFollowerMissionCompleteInfo` without the follower returns a default record (INFERRED for Retail, VERIFIED for Forever). INFERRED: the record has the documented fields that are not nilable, with zero, false or empty values.
- [ ] VERIFIED: `GetFollowerAutoCombatSpells` with a `GarrFollower` ID returns the ability and passive spells of its `GarrAutoCombatant` row, and the auto attack or nil. It returns nothing without the follower or the row. INFERRED: the supplied level does not change the spells.
- [ ] VERIFIED: the Cypher equipment level starts at 1 and each condition of `GlobalPlayerConditionSet` `What` 27 adds one. On Retail and PTR the conditions are 740, 1480, 2220, 2960 and 3700 Cyphers spent in talent tree 474. INFERRED: the spent Cyphers are the costs of the researched ranks.
- [ ] VERIFIED: Forever has no such condition set, thus its levels are 0 and `GetCyphersToNextEquipmentLevel` returns nil. That function also returns nil at the highest level.
- [ ] `HasAdventures` is true with the covenant garrison (type 111), a covenant and a researched talent of an Adventures tree (VERIFIED). INFERRED: the tree of each covenant counts, because the catalog does not name the covenant of a tree.

## Implementation inventory

- `src/c_api/c_garrison_adventures.rs` and `src/c_api/c_garrison_talents/covenant_progress.rs`
- `tools/gen_garrison_auto_followers.py` writes `crates/sim-data/data/garrison_auto_followers.rs` (139 followers, 4 KB).

## Tests asserting this spec

- `tests/garrison_adventures.rs`

## Out of scope

Owned followers, mission members, target selection (UNKNOWN in answer 510) and the combat simulation.
