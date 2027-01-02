# Unit pins on a map

A `UnitPositionFrame` (world map, battlefield map) shows the player and the group members on its map.

## What it must do

- [x] Draw a pin for each unit of `AddUnit` after `FinalizeUnits`; `ClearUnits` removes the pins.
- [x] The center of a pin is the position of the unit on the map of `SetUiMapID`. A unit without a position on this map has no pin.
- [x] The size is the given size with the effective scale of the frame. The colour is the one of `AddUnit`, or the later one of `SetUnitColor`.
- [x] Pins with a higher sublevel are above the others.
- [x] A pin with `showFacing` turns counterclockwise by the facing of the player (`A_Admin.SetPlayerFacing`); without a facing it points north.
- [x] The areas of clipping ancestors cut the pins.
- [ ] `GetMouseOverUnits` finds the pins below the pointer.
- [ ] `StartPlayerPing` draws its textures.

## Implementation inventory

- `crates/sim-quests/src/c_api/c_map/unit_pins.rs`: the pins from the simulator state
- `crates/sim-gui/src/iced_app/quad_builders_unit_pins.rs`: their quads
- `tests/globals_legacy_quest_blobs/blob_frames.rs`: `a_unit_position_frame_draws_its_finalized_units`
