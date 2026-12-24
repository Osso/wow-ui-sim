# Pet-battle PvP queue runtime state on PTR

## What it must do

- [ ] On PTR, publish the four PvP queue calls from the Rust pet-battle runtime instead of the temporary Lua state: `GetPVPMatchmakingInfo`, `CanAcceptQueuedPVPMatch`, `StartPVPMatchmaking`, `AcceptQueuedPVPMatch`.
- [ ] VERIFIED (Retail, clean-room): idle publishes `nil` as the first of 3 values. INFERRED (clean-room): `GetPVPMatchmakingInfo` always returns 3 values. VERIFIED (consumer, `QueueStatusFrame.lua`, same code on Retail and PTR): the third value is compared with `GetTime()`, so publish seconds. The unit of the second value is UNKNOWN; publish the host value unchanged.
- [ ] VERIFIED (consumer strings): states publish `"queued"`, `"suspended"`, `"proposal"`, `"entry"` as the first value.
- [ ] INFERRED (clean-room): `StartPVPMatchmaking()` alone does not change queue state. It records a host request only; it is not an acknowledgement.
- [ ] VERIFIED (clean-room): only proposal (state 3) transitions on accept, to entry (state 4). INFERRED: accept elsewhere does nothing and raises no error.
- [ ] On PTR, do not publish the fabricated `C_PetBattles.GetPetInfoByPetID` or `C_PetBattles._state`. VERIFIED (Retail): `GetPetInfoByPetID` belongs to `C_PetJournal` only. INFERRED: `_state` is not a native member (no such member was found). No Blizzard consumer in the retail, ptr, or wowforever caches reads either name on `C_PetBattles`.
- [ ] INFERRED (simulator choice): PTR publication rests on PTR's own consumers only. The PTR API documentation declares none of the four queue calls, so consumers support PTR publication. Native PTR return parity is UNKNOWN; the simulator's PTR return values are INFERRED from PTR consumers, not native parity.
- [ ] Keep publication equal to base on every other profile. Retail and Forever already publish these calls from Rust. Mists, Wrath, Era, and Anniversary keep the temporary Lua runtime unchanged.

## How it works

- The Rust state is `PetBattleState.runtime.matchmaking` in `src/c_api/pet_battle_runtime_model.rs`. On Retail and Forever it is registered by `src/c_api/pet_battle_runtime.rs`; on PTR by `src/c_api/pet_battle_queue.rs` through `src/lua_api/globals/missing_surface.rs`. The admin setter `A_Admin.SetPetBattleMatchmakingInfo` supplies host state in tests.
- The temporary Lua file `src/lua_api/workarounds/temporary/pet_battle_runtime_state.rs` keeps all other items on PTR and the whole runtime on Mists, Wrath, Era, and Anniversary.

## Implementation inventory

- `src/c_api/pet_battle_queue.rs` — shared queue registrations for Retail, PTR, and Forever.
- `src/c_api/pet_battle_runtime.rs` — Retail/Forever registration that delegates the queue calls to `pet_battle_queue`.
- `src/lua_api/workarounds/temporary/pet_battle_runtime_state.rs` — PTR-skip of the retired queue block and fabricated members.
- `tests/pet_battle_queue_ptr_consumers.rs` — PTR original-consumer selectors.

## Tests asserting this spec

- `original_queue_consumers_track_rust_matchmaking_on_ptr` (PTR): original QueueStatusFrame entry setup and PetBattleQueueReadyFrame OnUpdate/OnClick track supplied Rust queue state; Start publishes no state change and records one StartMatchmaking host request; popup Accept moves proposal to entry, returns zero values for the successful Accept call, and records one AcceptMatch host request.
- `ptr_pet_battles_has_no_fabricated_members` (PTR): `_state` and `C_PetBattles.GetPetInfoByPetID` are absent while the four queue calls are functions.
- Existing selectors also guard this lane: `original_queue_frame_uses_admin_supplied_matchmaking_records`, `original_queue_entry_tracks_supplied_pet_matchmaking`, and `pet_battles_actions_and_queue_state_are_mutable` on Retail/Forever; the Mists/Wrath/Era/Anniversary temporary path keeps its existing selectors.

## Known gaps (current cycle)

- [ ] UNKNOWN: native meaning and unit of the second `GetPVPMatchmakingInfo` return.
- [ ] UNKNOWN: PTR native parity for queue returns; simulator PTR return values are INFERRED from PTR consumers only.
- [ ] UNKNOWN: `CanAcceptQueuedPVPMatch` final return count; INFERRED boolean read-only guard.
- [ ] UNKNOWN: `GetXP` required-XP value for an absent pet; unchanged by this lane.
- [ ] UNKNOWN: `GetPetInfoByPetID` publication on PTR/Forever `C_PetBattles`; VERIFIED absent on Retail only.

## Out of scope

Pet-battle engine, server matchmaking replies, queue transport, and all other temporary pet-battle items (stats, abilities, auras, selected action, duels, reports, forfeit, and the seeded sample roster). `CanPetSwapIn`/`CanActivePetSwapOut` legality belongs to lane retire-workarounds-89c and is untouched.
