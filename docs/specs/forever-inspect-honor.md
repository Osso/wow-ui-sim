# Forever Inspect honor replies

The original Camelot Inspect PvP tab shows the selected player's honor reply, not the local player's honor.

## What it must do

- [ ] `GetInspectHonorData()` returns nine numeric positions. Positions 1, 5, 7, 8 and 9 hold today's honorable kills, lifetime kills, rank, progress and threshold. The unused positions are zero in this simulator. The shape is **INFERRED** (R88h145); the consumer call is **VERIFIED** in `Blizzard_InspectUI/Camelot/InspectPVPFrame.lua:89–132`. The legacy getter has no pinned Forever documentation entry.
- [ ] `NotifyInspect(unit)` selects a unit. `A_Admin.SetInspectHonorData(unit, today, lifetime, rank, progress, threshold)` supplies a reply for that unit, or removes it when the second argument is nil. The host can signal `INSPECT_HONOR_UPDATE` to refresh a visible tab. A cleared selection or missing reply has neutral display data. **VERIFIED (Forever declaration):** `NotifyInspect` is in `Blizzard_APIDocumentationGenerated/PlayerScriptDocumentation.lua:1516`, and the event is in `PaperDollInfoDocumentation.lua:349–358`.

## How it works

- [Lua API](../lua-api.md)

## Implementation inventory

- `src/lua_api/globals/real/inspect_honor.rs` — per-GUID reply and current selection.
- `src/lua_api/globals/inventory_probes.rs` — inspect selection and existing ready event.

## Tests asserting this spec

- `tests/forever_inspect_guild_and_honor.rs` — original PvP tab refreshes for two supplied ranks and kill counts.

## Out of scope

Native reply timing, pending/stale reply policy, and meanings of the unused values are **UNKNOWN**. The local Honor pane is unchanged.
