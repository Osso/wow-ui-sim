# Pet-battle PvP queue runtime state

## What it must do

- [ ] Publish the four PvP queue calls from the Rust pet-battle runtime: `GetPVPMatchmakingInfo`, `CanAcceptQueuedPVPMatch`, `StartPVPMatchmaking`, `AcceptQueuedPVPMatch`.
- [ ] VERIFIED (Retail, clean-room): idle publishes `nil` as the first of 3 values. INFERRED (clean-room): `GetPVPMatchmakingInfo` always returns 3 values. VERIFIED (consumer, `QueueStatusFrame.lua`, same code on Retail and PTR): the third value is compared with `GetTime()`, so publish seconds. The unit of the second value is UNKNOWN; publish the host value unchanged.
- [ ] VERIFIED (consumer strings): states publish `"queued"`, `"suspended"`, `"proposal"`, `"entry"` as the first value.
- [ ] INFERRED (clean-room): `StartPVPMatchmaking()` alone does not change queue state. It records a host request only; it is not an acknowledgement.
- [ ] VERIFIED (clean-room): only proposal (state 3) transitions on accept, to entry (state 4). INFERRED: accept elsewhere does nothing and raises no error.
- [ ] On PTR, do not publish the fabricated `C_PetBattles.GetPetInfoByPetID` or `C_PetBattles._state`. VERIFIED (Retail): `GetPetInfoByPetID` belongs to `C_PetJournal` only. INFERRED: `_state` is not a native member (no such member was found). No Blizzard consumer in the retail, ptr, or wowforever caches reads either name on `C_PetBattles`.
- [ ] INFERRED (simulator choice): PTR publication rests on PTR's own consumers only. The PTR API documentation declares none of the four queue calls, so consumers support PTR publication. Native PTR return parity is UNKNOWN; the simulator's PTR return values are INFERRED from PTR consumers, not native parity.
- [ ] Every client but Wrath publishes the same calls from Rust. The wowless lists of all six name them, and `StopPVPMatchmaking`, `DeclineQueuedPVPMatch` and `CancelPVPDuel`. No battle, roster or queue place exists until the host supplies it. Wrath has no `C_PetBattles`.
- [ ] Every client but Wrath answers `UnitCanPetBattle(unit, target)` from the pairs of `A_Admin.SetPetBattleDuelEligibility`. The stock unit menu of the modern clients reads it (`UnitPopupSharedButtonMixins.lua`); that of Mists, Era and Anniversary never offers the battle (`Classic/UnitPopupButtons_Shared.lua:373`).

## How it works

- The Rust state is `PetBattleState.runtime.matchmaking` in `crates/sim-base/src/c_api/pet_battle_runtime_model.rs`. `crates/sim-housing/src/c_api/c_pet_battles.rs` registers the namespace. `A_Admin.SetPetBattleMatchmakingInfo` supplies host state in tests.

## Implementation inventory

- `crates/sim-housing/src/c_api/pet_battle_queue.rs` — the four queue calls.
- `src/c_api/pet_battle_runtime.rs`, `pet_battle_runtime_queries.rs`, `pet_battle_stats.rs` — the other calls.
- `tests/pet_battle_queue_ptr_consumers.rs` — PTR original-consumer selectors.

## Tests asserting this spec

- `original_queue_consumers_track_rust_matchmaking_on_ptr` (PTR): original QueueStatusFrame entry setup and PetBattleQueueReadyFrame OnUpdate/OnClick track supplied Rust queue state; Start publishes no state change and records one StartMatchmaking host request; popup Accept moves proposal to entry, returns zero values for the successful Accept call, and records one AcceptMatch host request.
- `ptr_pet_battles_has_no_fabricated_members` (PTR): `_state` and `C_PetBattles.GetPetInfoByPetID` are absent while the four queue calls are functions.
- `original_queue_frame_uses_admin_supplied_matchmaking_records` and `original_queue_entry_tracks_supplied_pet_matchmaking` (Retail, Forever); `pet_battles_actions_and_queue_state_are_mutable` (every client but Wrath).
- `the_unit_menu_never_offers_a_pet_battle` (Mists, Era, Anniversary) and `wrath_has_no_pet_battles` (Wrath).

## Known gaps (current cycle)

- [ ] UNKNOWN: native meaning and unit of the second `GetPVPMatchmakingInfo` return.
- [ ] UNKNOWN: PTR native parity for queue returns; simulator PTR return values are INFERRED from PTR consumers only.
- [ ] UNKNOWN: `CanAcceptQueuedPVPMatch` final return count; INFERRED boolean read-only guard.
- [ ] UNKNOWN: `GetXP` required-XP value for an absent pet; unchanged by this lane.
- [ ] UNKNOWN: `GetPetInfoByPetID` publication on PTR/Forever `C_PetBattles`; VERIFIED absent on Retail only.

## Out of scope

Pet-battle combat, server matchmaking replies and queue transport.
