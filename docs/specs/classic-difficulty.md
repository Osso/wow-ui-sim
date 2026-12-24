# Difficulty selection of Mists, Era and Anniversary

Evidence: clean room answer 112 (Mists 5.5.4.70631 image, 5.5.4.71089 rows). For Era and Anniversary the behavior is INFERRED from their vendor callers (`Blizzard_UnitPopup`, `DifficultyUtil.lua`); their rows are their own exports. Known mix of builds: the Mists behavior comes from 5.5.4.70631 and its rows from 5.5.4.71089; the Anniversary rows come from 2.5.6.70577, while the Anniversary profile reports 1.15.9. Wrath has [its own functions](wrath-unit-menus.md); Retail, PTR and Forever do not use this contract.

## What it must do

- [ ] `GetDifficultyInfo(id)` returns 11 values from the `Difficulty` rows of the client; value 11 is the user-selectable flag. Challenge mode is only ID 8 and LFR only IDs 7 and 17 (VERIFIED for Mists). An unknown ID returns nothing.
- [ ] A new character has dungeon 1 and legacy raid 0 (VERIFIED for Mists). The raid value is the highest raid row marked as default: 4 on Mists and Anniversary, 0 on Era, which has no such row (INFERRED).
- [ ] The getters return the selection. The difficulty of the current instance does not change them (INFERRED).
- [ ] The setters accept only a user-selectable ID, and the raid setters only a raid row. Any other ID does nothing. Without a number they raise an error.
- [ ] A group member who is not the leader gets `ERR_NOT_LEADER` as a system line, and nothing changes.
- [ ] A changed dungeon or raid value prints `ERR_DUNGEON_DIFFICULTY_CHANGED_S` or `ERR_RAID_DIFFICULTY_CHANGED_S`. A legacy change and an equal value print nothing. `PLAYER_DIFFICULTY_CHANGED` is not sent.
- [ ] `GetBaseDifficultyID` maps 233 to 16 and returns every other ID unchanged.
- [ ] `ResetInstances` sends one request and prints nothing.

The simulator is also the server. It accepts a valid request at once. INFERRED: it refuses a difficulty change and a reset inside an instance, and a reset from a member who is not the leader.

## Known gaps

- The change of a running raid (toggle, `force`) is not modeled. `force` is ignored.

## Implementation inventory

- `src/lua_api/globals/real/classic_difficulty.rs`: selection. `difficulty_info.rs`: rows, shared with Retail.
- `data/db2/{mists-5.5.4.71089,era-1.15.9.70576,anniversary-2.5.6.70577}/Difficulty.csv` with `difficulty-provenance.json`.

## Tests

- `tests/classic_difficulty.rs`
- `tests/native_fallback_providers.rs::raid_difficulty_queries_follow_two_supplied_instances`
