# Adventure Map inset projection

The selected Retail and Forever Adventure Map uses the first eight fields of an inset descriptor to initialize and place an inset.

## What it must do

- [x] VERIFIED (70688/70707 handoff 482ebd95): `GetMapInsetInfo` publishes nine results. Slot six is always twelve; slot nine is a signed integer whose semantics are UNKNOWN. No position publishes map ID zero and both coordinates nil; an absent descriptor publishes no values.
- [x] VERIFIED: `GetMapInsetDetailTileInfo` publishes one signed low-32-bit number for a supplied tile (including zero), or no values for an absent tile.
- [x] VERIFIED stock: the tile builder requests twelve 192-by-192 tiles in three rows of four. INFERRED: descriptor and tile observations are supplied separately; no art catalog selection is inferred.

## How it works

- [Selected original consumers](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `crates/sim-quests/src/lua_api/globals/adventure_map.rs` — inset and tile projection.
- `crates/sim-base/src/lua_api/state/support_types/adventure_map.rs` — supplied descriptor and tile records.

## Tests asserting this spec

- `tests/blizzard_ui/blizzard_adventuremap/behavior_refresh_insets_filters_by_area_table_id.rs` — selected tile builder for distinct supplied inset inputs.
- `tests/c_adventure_map.rs` — descriptor and absent row projections.

## Known gaps (current cycle)

- [ ] UNKNOWN: native ninth-field semantic, live position and art selection, and map-canvas initialization in the standalone test harness.

## Out of scope

`C_Map` changes, quest pin projection and other profiles.
