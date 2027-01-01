# Garrison target queries

Four global functions of Retail, PTR and Forever tell whether the waiting spell, or the item on the cursor, can target a garrison follower or a mission. The stock UI calls them after each `CURRENT_SPELL_CAST_CHANGED`, also after an ordinary failed cast.

Source: clean room answer 398. VERIFIED means on Retail, PTR and Forever. How a spell waits is in [the targeting cursor](spell-targeting-cursor.md).

## What it must do

- [ ] VERIFIED: the three clients have `SpellCanTargetGarrisonFollower(followerID)`, `SpellCanTargetGarrisonFollowerAbility(followerID, garrAbilityID)`, `SpellCanTargetGarrisonMission()` and `ItemCanTargetGarrisonFollowerAbility(followerID, garrAbilityID)`. The other clients do not have them here.
- [ ] VERIFIED: without a waiting spell, or with one that does not target followers or missions, the results are `false, 2` for the follower, `false, 3` for the ability and `false` for the mission.
- [ ] VERIFIED: `SpellCanTargetGarrisonFollower` and `SpellCanTargetGarrisonMission` raise no error for any argument.
- [ ] VERIFIED (answer 543): `GetEquipmentNameFromSpell()` and `GetFollowerTypeIDFromSpell()` read no argument. Without such a spell they give no value.
- [ ] VERIFIED: the ability ID, and for the item function also the follower ID, must be a number or a numeric string. If not, the function raises `Usage: <name>(followerID, garrAbilityID)`.
- [ ] VERIFIED: after that check, the item function returns no values without an item on the cursor. INFERRED: an item ID from `C_Item.PickupItem` is no item for it.
- [ ] INFERRED: an item without a use spell gives `false, 2`.
- [ ] A failed cast gives no Lua error in the stock UI.
- [ ] VERIFIED (answer 523-E), without an applicable spell: `C_Garrison.TargetSpellHasFollowerItemLevelUpgrade()` and `TargetSpellHasFollowerTemporaryAbility()` give false, `TargetSpellHasFollowerReroll()` gives false three times, `CanSpellTargetFollowerIDWithAddAbility(followerID)` gives false.
- [ ] VERIFIED: `CastSpellOnFollower(followerID)`, `CastSpellOnFollowerAbility(followerID, abilityID)` and `CastItemSpellOnFollowerAbility(followerID, abilityID)` raise a usage error for an invalid ID text, give nothing for a follower that the player does not own, and false for an owned one. The item function gives nothing without an item on the cursor; with one it also clears the cursor.

The second value is a reason code. The names of the codes are UNKNOWN.

## Not modelled

- A success, and each code that needs an applicable spell: the client spell table has no bit for followers and missions and no effect types. A spell that targets a follower does not wait here, and one that the host supplies with `A_Admin.SetPendingTargetSpell` gives the results above.
- An item whose use spell gives a follower ability also gives `false, 2`. The client examines the spell.
- The follower records and the garrison abilities, so the codes about them.

## Implementation inventory

- `crates/sim-quests/src/c_api/garrison_spell_targets.rs`
- `src/c_api/target_spell.rs`: `PendingTargetSpell`, the waiting spell

## Tests asserting this spec

- `tests/garrison_spell_targets.rs`
- `tests/garrison_recruiter.rs`: `no_waiting_spell_takes_a_follower`
- `tests/spell_casting.rs`: `ui_error_message_wired_with_blizzard_ui`
