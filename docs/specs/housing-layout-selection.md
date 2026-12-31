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
- [ ] VERIFIED (clean-room answer 578): `RemoveRoom(roomGUID)` and `RotateRoom(roomGUID, isLeft)` need the open layout and a known room, and only send a request. A room with fewer than two connections does not turn.
- [ ] INFERRED: the service accepts each request, but keeps the base room. The reply takes the room out, ends its selection and gives `HOUSING_LAYOUT_ROOM_REMOVED`; a rotation turns the room by a quarter and gives `HOUSING_LAYOUT_ROOM_MOVED`. A refusal (`A_Admin.SetHousingServiceResult`) gives no event. UNKNOWN: the native reply events and their order.
- [ ] A removed room gives its `placementCost` back to the spent placement budget.
- [ ] VERIFIED (clean-room answer 578): `StartDrag` needs the open layout; `StopDrag` does not. Both change only the drag of the view, at once and without an event. INFERRED: this drag is separate from a dragged room. UNKNOWN: the native target test of `StartDrag`.
- [ ] `IsBaseRoom(roomGUID)` is true for the supplied room whose `recordId` is the base room. INFERRED: false for an unknown room.

## How it works

- [Housing state](../admin-api/housing.md)

## Implementation inventory

- `src/c_api/c_housing/layout.rs`: state, projections, public transition methods and scenario input registration.
- `src/c_api/c_housing/layout_rooms.rs`: rooms of the layout, their requests and replies, the drag of the view.
- `src/lua_api/state/support_types.rs`: store snapshots on HousingState.

## Tests asserting this spec

- `src/c_api/c_housing/layout_tests.rs`: distinct selection, drag, budget, connection and precision inputs, with public state transitions.
- `tests/housing_service_and_editor_input.rs`: removal, rotation and the drag of the view.

## Known gaps (current cycle)

- [ ] Native cache acquisition, placement geometry, automatic restriction evaluation, native invalid-input handling and event ordering are not established.

## Out of scope

- 3D rendering and placement, server-side house editing, live room costs and house level tables, blueprint placement, and native permission discovery.
