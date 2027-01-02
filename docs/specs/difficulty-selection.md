# Difficulty selection

First Mists, Era and Anniversary; then [Retail, PTR and Forever](#retail-ptr-and-forever). All share one module.

Evidence: clean room answer 112 (Mists 5.5.4.70631 image, 5.5.4.70268 rows). For Era and Anniversary the behavior is INFERRED from their vendor callers (`Blizzard_UnitPopup`, `DifficultyUtil.lua`); their rows are the Era export 1.15.9.70003, because the Anniversary profile is 1.15.9. Known mix of builds: the Mists behavior comes from 5.5.4.70631 and its rows from 5.5.4.70268. Wrath has [its own functions](wrath-unit-menus.md).

## What it must do

- [ ] `GetDifficultyInfo(id)` returns 11 values from the `Difficulty` rows of the client; value 11 is the user-selectable flag. Challenge mode is only ID 8 and LFR only IDs 7 and 17 (VERIFIED for Mists). An unknown ID returns nothing.
- [ ] A new character has dungeon 1 and legacy raid 0 (VERIFIED for Mists). The raid value is the highest raid row marked as default: 4 on Mists, 0 on Era and Anniversary, which have no such row (INFERRED).
- [ ] The getters return the selection. The difficulty of the current instance does not change them (INFERRED).
- [ ] The setters accept only a user-selectable ID, and the raid setters only a raid row. Any other ID does nothing. Without a number they raise an error.
- [ ] A group member who is not the leader gets `ERR_NOT_LEADER` as a system line, and nothing changes.
- [ ] A changed dungeon or raid value prints `ERR_DUNGEON_DIFFICULTY_CHANGED_S` or `ERR_RAID_DIFFICULTY_CHANGED_S`. A legacy change and an equal value print nothing. `PLAYER_DIFFICULTY_CHANGED` is not sent.
- [ ] `GetBaseDifficultyID` maps 233 to 16 and returns every other ID unchanged.
- [ ] `ResetInstances` sends one request and prints nothing.

The simulator is also the server. It accepts a valid request at once. INFERRED: it refuses a difficulty change and a reset inside an instance, and a reset from a member who is not the leader.

## Retail, PTR and Forever

Evidence: clean room answer 540, items 1 and 2, VERIFIED on the three clients unless marked.

- [ ] `SetDungeonDifficultyID` accepts 1, 2 and 23, `SetRaidDifficultyID` 14 to 16, `SetLegacyRaidDifficultyID` 3 to 6. On Forever a raid ID also needs a selectable row that the host supplied. Another ID does nothing, also for a member who is not the leader.
- [ ] A group member who is not the leader gets `ERR_NOT_LEADER` as a system line, and nothing changes.
- [ ] A changed value prints `ERR_DUNGEON_DIFFICULTY_CHANGED_S`, `ERR_RAID_DIFFICULTY_CHANGED_S` or `ERR_LEGACY_RAID_DIFFICULTY_CHANGED_S` with the name of its row. An equal value prints nothing.
- [ ] Each reply sends `PLAYER_DIFFICULTY_CHANGED` without a value, also for an equal value. INFERRED: inside an instance the server does not reply.
- [ ] A party that becomes a raid shows the raid line and then the legacy raid line with the present values, after `ERR_PARTY_CONVERTED_TO_RAID`. A raid that becomes a party shows the dungeon line (answer 459). See [party conversion](party-conversion.md).
- [ ] A value without a row prints no line. Forever has only the rows that the host supplies.

## Known gaps

- Retail, PTR and Forever: on a raid map, a raid value without a row gives the key `RAID_DIFFICULTY_ID_%d` in place of the name. What the client shows for a missing key is UNVERIFIED, so there is no line. The state that suppresses lines is not modeled.

- The change of a running raid (toggle, `force`) is not modeled. `force` is ignored.

## Implementation inventory

- `crates/sim-quests/src/lua_api/globals/real/difficulty_selection.rs`: selection. `difficulty_info.rs`: rows, shared with Retail.
- `data/blizzard/db2/{mists-5.5.4.70268,era-1.15.9.70003}/Difficulty.csv` with `difficulty-provenance.json`.

## Tests

- `tests/classic_difficulty.rs`, `tests/modern_difficulty.rs`
- `tests/named_script_functions.rs`: the lines of a conversion
- `tests/native_fallback_providers.rs::raid_difficulty_queries_follow_two_supplied_instances`
