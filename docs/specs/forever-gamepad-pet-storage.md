# Forever gamepad pet storage

The pet action array of PTR and Forever has a part for the gamepad after the ten slots of the normal pet bar. The numbers are those of the client (clean room answers 235 and 236, Forever 1.60.1.70707 and PTR 12.1.7.70668). They replace the simulator allocation of 2026-10-16, where the gamepad shared slots 1–8.

## What it must do

- [ ] VERIFIED: the array has slots 1–18 on PTR and Forever: `GetPetActionInfo` accepts them. The other clients keep ten slots.
- [ ] VERIFIED: `C_GamepadUI.GetFirstGamepadPetActionStorageSlotIndex()` returns **11**. INFERRED: 1–10 is the normal pet bar and 11–18 the gamepad part.
- [ ] `C_GamepadUI.IsValidGamepadPossessBarStorageSlotIndex` accepts exactly 11–18: VERIFIED on PTR and Forever.
- [ ] INFERRED: `C_ActionBar.GetPetActionPetBarIndices` and `HasPetActionPetBarIndices` split the array at slot 11 for `Enum.ActionBarSet`. `FindPetActionButtons` and `HasPetActionButtons` split the player slots at the [player storage](forever-gamepad-player-storage.md).
- [ ] VERIFIED: 11–18 are separate entries from the server and never a copy of 1–8. `GetPetActionInfo` gives no values for an empty entry or without a pet. `PickupPetAction` accepts 1–18.
- [ ] VERIFIED: the name `GetNumPetActions` is not in the PTR and Forever images. No cached stock Lua of any client uses it, so the simulator does not have it.

The gamepad possess buttons use slots 11–18 with the pet queries, cooldowns, pickup and casts. A write to a pet slot does not change a player action slot.

## Known gaps

- UNKNOWN: what the server sends in 11–18 for a normal pet. The simulator leaves them empty, so the possess bar is empty after a summon.

## Implementation inventory

- `src/lua_api/state/support_types.rs`: `PET_ACTION_SLOT_COUNT`.
- `src/c_api/c_gamepad_ui.rs`: first slot and validator.
- `crates/sim-combat/src/lua_api/globals/action_bar_api/pet_actions.rs`: searches in a bar set.

## Tests asserting this spec

- `gamepad_storage_has_the_numbers_and_the_bar_set_of_the_client`, `gamepad_storage_is_profile_scoped` (`tests/wowforever_gamepad_constants.rs`).
- `the_pet_action_array_has_eight_slots_after_the_normal_bar` (`tests/c_pet_bar_globals.rs`).
- `abandoning_the_pet_empties_the_slots_and_keeps_their_number` (`tests/c_pet_bar_globals.rs`).
- `forever_gamepad_pet_storage_follows_the_normal_pet_bar` (`tests/wowforever_gamepad_constants.rs`).
- `forever_pet_searches_split_at_the_gamepad_part_of_the_pet_array`, `forever_original_gamepad_slot_clear_validates_storage_ranges` (`tests/wowforever_batch5_surface.rs`).
