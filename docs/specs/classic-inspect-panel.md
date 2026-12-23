# Classic Inspect panel and `$parent` anchors

## What it must do

- [ ] `NotifyInspect(unit)` for an inspectable unit signals `INSPECT_READY` with `UnitGUID(unit)` at the next timer boundary. VERIFIED consumer: `Blizzard_InspectUI/TBC/Blizzard_InspectUI.lua:40-46` shows `InspectFrame` only for that GUID. UNKNOWN: native reply delay.
- [ ] A `$parent…` anchor target skips unnamed XML owners, as `$parent` region and frame names do (Mists `InspectTalentFrame.xml:185-219`).
- [ ] A template child frame that anchors to a named layer region of its owner finds it (Mists `PVPFrame.xml:200-250`).

## Implementation inventory

- `src/lua_api/globals/inventory_probes.rs`: `NotifyInspect` and its deferred reply.
- `src/lua_api/globals/template/direct.rs`: `$parent` anchor resolution.
- `src/lua_api/globals/create_frame/template_chain/runtime.rs`: inline layer order.

## Tests asserting this spec

- `tests/classic_inspect_panel.rs`, `tests/inventory_probes.rs`
- `src/loader/tests/runtime_template_anchors.rs`

## Known gaps

- [ ] The Mists PvP tab fails: `C_PaperDollInfo.GetInspectRatedBGData`, `GetInspectArenaData`, `HasInspectHonorData` and `RequestInspectHonorData` are not registered on Mists.
- [ ] `relativeKey` anchors whose target does not exist still fall back to the parent without a diagnostic.
