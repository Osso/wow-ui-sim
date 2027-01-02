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

## A spell that waits for a follower or a mission (Retail, PTR)

- [ ] VERIFIED: a spell with the target bit 0x100000 waits for a follower, one with 0x4000000 for a mission. The rows are in `garrison_followers.tsv`. The use of their items waits in the same way. INFERRED: a click on a unit changes nothing.
- [ ] VERIFIED: the follower query gives `true, 0` or the first failure in the order of the effects: 8 for an ability that is not temporary, 10 for one that the follower has, 11 for an item level or experience on a troop, 12 for durability on another follower, 13 for a full troop. Without the follower only 8 is possible.
- [ ] VERIFIED: the ability queries give `true, 1` or the first failure: 6 and 7 for a current ability that is fixed or temporary, then for each new one 5 (no record), 10 (other follower type), 11 (has it), 8 (temporary), 9 (trait against ability); 2 if the spell gives none. The item query reads the use spell of the item.
- [ ] VERIFIED: `SpellCanTargetGarrisonMission` is true while a spell waits for a mission.
- [ ] VERIFIED: `TargetSpellHasFollowerItemLevelUpgrade`, `...TemporaryAbility` and `...Reroll` read the effects 80, 244 and 233 of the spell.
- [ ] INFERRED: `CanSpellTargetFollowerIDWithAddAbility` is true if the spell gives an ability and the follower query has no failure. `GetEquipmentNameFromSpell` gives the name of that ability. `GetFollowerTypeIDFromSpell` gives the type in the effect, else the one of the ability, else 4 for the item levels of the champions and 1 for the others.
- [ ] VERIFIED: the three casts return true after the send. INFERRED: the follower then changes at once: a new ability takes the place of the named one or is added, experience, durability and item levels go up to their limit, and the events of the follower come.

## Not modelled

- Forever: its tables have no garrison rows, so each result is the one without an applicable spell.
- Code 14 (effects 274 and 275, which no such spell has), the unnamed status flag of code 11, the use spell of an enchantment on the item.
- On the follower: new random abilities (effect 233), the share of experience (effect 287) and the end of a temporary ability after its mission. `CastSpellOnMission` gives false: no such spell has its effect 246.
- A cast that the server refuses or keeps for a running cast changes the follower at once too.

## Implementation inventory

- `crates/sim-quests/src/c_api/garrison_spell_targets.rs`: the queries
- `crates/sim-quests/src/c_api/c_garrison_followers/spell_effects.rs`: what the cast does to the follower
- `src/c_api/garrison_spell_targets.rs`: the casts
- `tools/gen_garrison_followers.py`: the spells
- `src/c_api/target_spell.rs`: `PendingTargetSpell`, the waiting spell

## Tests asserting this spec

- `tests/garrison_spell_targets.rs`
- `tests/garrison_recruiter.rs`: `no_waiting_spell_takes_a_follower`
- `tests/spell_casting.rs`: `ui_error_message_wired_with_blizzard_ui`
