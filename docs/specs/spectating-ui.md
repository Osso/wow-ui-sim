# Spectating UI scenario state

This simulator scenario supplies the booleans read by `C_SpectatingUI.IsSpectating` and `C_Commentator.IsSpectating`. The `C_Commentator` state mapping is INFERRED (R88ek; native evidence pending); the native defaults are unknown. Generated Retail and PTR API documentation has no SpectatingUI entry.

## What it must do

- [ ] Publish `IsSpectating()` on Retail, PTR, and WowForever, whose pinned UI calls it.
- [ ] The login and character screens do not have `C_SpectatingUI`, neither in `_G` nor in the secure environment (answer 311). A change to the game brings it back.
- [x] Return the environment-local supplied boolean from `C_SpectatingUI.IsSpectating`. The initial `false` is a user-authorized simulator scenario default, not a native observation.
- [x] Publish `C_Commentator.IsSpectating` on Retail and WowForever from the supplied boolean; verify with the original `TimerTracker` event handler.
- [x] The original Retail game-menu Esc handler consumes both supplied values.

- [ ] `GetSpectateTargetInfo()` returns a table with `targetName` and `itemIds`; without a player the name and the list are empty (INFERRED, answer 548).
- [ ] `GetSpectatingPlayerSpellItemQuality(inventorySlot)` returns no value without a player, else the quality of the slot, or 0 (VERIFIED).
- [ ] `LeaveSpectateMode()` clears the player and fires `SPECTATE_END`, also without a player (VERIFIED).
- [ ] `SpectateChange(nextTarget)` sends a request and changes nothing itself (VERIFIED). The argument is required.
- [ ] `StartSpectating()` needs game rule 49. With a player it fires `SPECTATE_BEGIN` (VERIFIED). Without a player the client sends a request that the simulator does not record.
- [ ] The host supplies the player with `A_Admin.SetSpectateTarget(name, itemID, ...)`, which fires `SPECTATE_TARGET_INFO_UPDATED`, and the qualities with `A_Admin.SetSpectateItemQuality(slot, quality)`.

## How it works

- [Spectating UI scenario](../wiki/systems/spectating-ui.md)

## Implementation inventory

- `src/c_api/c_spectating_ui.rs`: `C_SpectatingUI`, its state and host inputs.
- `src/c_api/c_commentator.rs`: `C_Commentator.IsSpectating` query and `A_Admin.SetSpectating` input.
- `crates/sim-base/src/lua_api/state/sim_state.rs`: scenario fixture input.
- `src/lua_api/state.rs`: scenario default.

## Tests asserting this spec

`tests/chat_enter_binding.rs` exercises the original game-menu handler with an explicit Enter binding. `tests/commentator_spectating.rs` checks the original timer frame's parent for both supplied states. `tests/spectating_calls.rs` checks the target, the start, the end and the requests.

## Known gaps (current cycle)

- [x] WowForever, Mists, Wrath, and Retail `--lib --test integration --no-run` builds pass with zero warnings.

## Out of scope

The server side of a spectated match is not modeled.
