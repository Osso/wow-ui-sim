# Classic Inspect panel and `$parent` anchors

## What it must do

- [ ] `NotifyInspect(unit)` for an inspectable unit signals `INSPECT_READY` with `UnitGUID(unit)` at the next timer boundary. VERIFIED consumer: `Blizzard_InspectUI/TBC/Blizzard_InspectUI.lua:40-46` shows `InspectFrame` only for that GUID. UNKNOWN: native reply delay.
- [ ] The Mists PvP tab: `RequestInspectHonorData` signals `INSPECT_HONOR_UPDATE` at the next timer boundary, then `HasInspectHonorData` is true. `GetInspectArenaData(1..3)` and `C_PaperDollInfo.GetInspectRatedBGData` read the ratings supplied for the inspected GUID. INFERRED: brackets 1-3 are 2v2, 3v3, 5v5, and the reply delay.
- [ ] A `$parent…` anchor target skips unnamed XML owners, as `$parent` region and frame names do (Mists `InspectTalentFrame.xml:185-219`).
- [ ] A template child frame that anchors to a named layer region of its owner finds it (Mists `PVPFrame.xml:200-250`).

## Implementation inventory

- `src/lua_api/globals/inventory_probes.rs`: `NotifyInspect` queues the reply; `src/lua_api/client_events.rs` delivers it ([event delivery](../event-system.md)).
- `src/lua_api/globals/real/mists_inspect_pvp.rs`, `src/c_api/c_pvp/rating_observations.rs`
- `src/lua_api/globals/template/direct.rs`: `$parent` anchor resolution.
- `src/lua_api/globals/create_frame/template_chain/runtime.rs`: inline layer order.

## Tests asserting this spec

- `tests/classic_inspect_panel.rs`, `tests/inventory_probes.rs`
- `src/loader/tests/runtime_template_anchors.rs`

## Known gaps

- [ ] `relativeKey` anchors with a missing field anchor to the last object of the walk without a diagnostic ([walk rules](animation-factory.md)).
