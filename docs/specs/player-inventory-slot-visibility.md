# Player inventory slot visibility

Retail and Forever `PlayerInfoDocumentation.lua:191` declare `C_PlayerInfo.HasVisibleInvSlot(slot)`. The model consumes a host-supplied slot visibility observation; an absent observation means not visible (INFERRED, native default UNKNOWN).

## What it must do
- [x] The original `Blizzard_TransmogShared/Blizzard_TransmogShared.lua:414–432` chooses the transmog skin when the relevant hands or feet inventory slot is not visible. Distinct supplied observations for the two slots change that selection independently.

## Implementation inventory
- `crates/sim-items/src/c_api/c_player_inventory_visibility.rs`: projection.
- `crates/sim-base/src/lua_api/state/sim_state.rs`: slot visibility map.

## Tests asserting this spec
- `tests/blizzard_transmog_shared_loads.rs::original_wardrobe_skin_choice_tracks_visible_slots`.

## Out of scope
3D character rendering and inference of native visibility from appearance geometry.

### Secondary appearance capability

- [x] `C_Transmog.CanHaveSecondaryAppearanceForSlotID` projects independently supplied slot capability in Retail and Forever (`TransmogDocumentation.lua:11`). The custom-set validation selects eligible secondary sources only for supported slots (Blizzard_TransmogShared.lua:477–514). An empty supplied capability set has no supported slots; native stock policy remains UNKNOWN.
- Test: `tests/blizzard_transmog_shared_loads.rs::original_custom_set_checks_supplied_secondary_slot_capability`.
