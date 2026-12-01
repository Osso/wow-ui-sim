# Housing layout selection and expert precision

Retail and WoW Forever expose room-layout observations and expert precision controls from a supplied house-editor snapshot. The model does not calculate 3D geometry or infer live room placement costs. Public shape and consumer use are evidenced by `HousingLayoutUIDocumentation.lua:131–150,191–247,264–304` and `HousingExpertModeUIDocumentation.lua:36–60` in both pinned UI caches. Native data acquisition and transition policies are UNKNOWN.

## What it must do

- [x] Return the selected door's component ID and owning room GUID, or no values; return the selected regular floorplan room ID or nil.
- [x] Distinguish room and door selection, allow independently supplied floorplan selection, and report the aggregate selection or drag state. INFERRED: the host rejects a simultaneous room and door selection.
- [x] Return two drag booleans (active and accessible). INFERRED: the absence of a drag gives false for both values.
- [x] Report whether a weighted room placement budget is active without conflating availability with affordability. Maximum and spent budget can be absent independently.
- [x] Match a candidate connection by owning room GUID, door component ID and candidate room ID. INFERRED: a missing relation rejects the candidate.
- [x] Report the nullable active expert submode and the supplied restriction for each mode. `Translate=0` is a live submode, not nil. INFERRED: unsupplied restriction defaults to the declared `None` value.
- [x] Selecting or deselecting the ordinary floorplan, stopping the drag, cancelling layout selection, or changing to an unrestricted expert submode updates subsequent queries. INFERRED transition policy and event publication follow the public event declarations.

## How it works

- [Housing state](../admin-api/housing.md)

## Implementation inventory

- `src/c_api/c_housing/layout.rs`: state, projections, public transition methods and scenario input registration.
- `src/lua_api/state/support_types.rs`: store snapshots on HousingState.

## Tests asserting this spec

- `src/c_api/c_housing/layout_tests.rs`: distinct selection, drag, budget, connection and precision inputs, with public state transitions.

## Known gaps (current cycle)

- [ ] Native cache acquisition, placement geometry, automatic restriction evaluation, native invalid-input handling and event ordering are not established.

## Out of scope

- 3D rendering and placement, server-side house editing, live room costs and house level tables, blueprint placement, and native permission discovery.
