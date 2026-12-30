# Classic Inspect panel and `$parent` anchors

## What it must do

- [ ] `NotifyInspect(unit)` for an inspectable unit signals `INSPECT_READY` with `UnitGUID(unit)` at the next timer boundary. VERIFIED consumer: `Blizzard_InspectUI/TBC/Blizzard_InspectUI.lua:40-46` shows `InspectFrame` only for that GUID. UNKNOWN: native reply delay.
- [ ] The Era and Anniversary Honor tab: `GetInspectHonorData` returns the twelve values and `GetInspectPVPRankProgress` the bar value that `A_Admin.SetInspectHonorData` supplied for the inspected player; zeros before the reply and without supplied data. VERIFIED order: `Vanilla/InspectHonorFrame.lua:20`. INFERRED: progress from 0 to 1.
- [ ] The Mists PvP tab: `RequestInspectHonorData` signals `INSPECT_HONOR_UPDATE` at the next timer boundary, then `HasInspectHonorData` is true. `GetInspectArenaData(1..3)` and `C_PaperDollInfo.GetInspectRatedBGData` read the ratings supplied for the inspected GUID. INFERRED: brackets 1-3 are 2v2, 3v3, 5v5, and the reply delay.
- [ ] A `$parent…` anchor target uses the text that named the frame and its siblings, also below unnamed owners (Mists `InspectTalentFrame.xml:185-219`, `Classic/PartyFrameTemplates.xml:97`; [rule](xml-load-order.md)).
- [ ] A template child frame that anchors to a named layer region of its owner finds it (Mists `PVPFrame.xml:200-250`).

## Implementation inventory

- `src/lua_api/globals/inventory_probes.rs`: `NotifyInspect` queues the reply; `src/lua_api/client_events.rs` delivers it ([event delivery](../event-system.md)).
- `src/lua_api/globals/real/classic_inspect_pvp.rs`, `src/c_api/c_pvp/rating_observations.rs`
- `src/lua_api/globals/template/direct.rs`: `$parent` anchor resolution.
- `src/lua_api/globals/create_frame/template_chain/runtime.rs`: inline layer order.

## Tests asserting this spec

- `tests/classic_inspect_panel.rs`, `tests/inventory_probes.rs`
- `src/loader/tests/runtime_template_anchors.rs`

## Known gaps

- `UnitPVPRank` of another player is 0: the simulator has no rank for it.
