# Retail and PTR world-map API inputs

Retail's pinned `Blizzard_APIDocumentationGenerated/MinimapDocumentation.lua:28` and `QuestLogDocumentation.lua:125,692` declare the queries consumed by `Blizzard_WorldMapTemplates.lua:112,724` and `Blizzard_UIPanels_Game/Mainline/WorldMapBountyBoard.lua:160`.

## What it must do

- [ ] Project initialized minimap tracking defaults with complete bit-mask containment, including combined filters.
- [ ] Query map bounties from supplied simulator state and distinguish missing map resolution from an empty resolved list.
- [ ] Scan the current quest log for eligible entries with native-observed flag masks.
- [ ] Exercise the original Retail world-map consumers against distinct input states.
- [ ] `UpdateCampaignHeaders` returns no Lua values and publishes [supplied campaign headers](campaign-state.md).
- [ ] IsUnitOnQuest resolves a represented group member and queries that member's supplied active quest IDs; grouped player uses the existing quest log.

### PTR 12.1.7.70493

**VERIFIED (PTR 70493 source):** `Blizzard_WorldMap/Blizzard_WorldMap_Mainline.toc:17` selects the shared `Blizzard_WorldMapTemplates.lua`; `Blizzard_UIPanels_Game/Blizzard_UIPanels_Game.toc:163` selects `Mainline/WorldMapBountyBoard.lua` for the mainline game type.

| Query | VERIFIED PTR 70493 declaration (`Blizzard_APIDocumentationGenerated/`) | VERIFIED PTR 70493 original consumer |
|---|---|---|
| `C_Minimap.IsFilteredOut` | `MinimapDocumentation.lua:142–153`: required `MinimapTrackingFilter`, Boolean result. | `Blizzard_WorldMapTemplates.lua:97`: `WorldMapFilterMixin:Get` hides a filtered entry. |
| `C_Minimap.GetDefaultTrackingValue` | `MinimapDocumentation.lua:34–45`: required `MinimapTrackingFilter`, Boolean result. | `Blizzard_WorldMapTemplates.lua:112`: `WorldMapFilterMixin:GetDefault` reads the tracking default when there is no CVar. |
| `C_QuestLog.GetBountiesForMapID` | `QuestLogDocumentation.lua:125–136`: required numeric map ID, nullable `BountyInfo` list. | `Mainline/WorldMapBountyBoard.lua:160`: `WorldMapBountyBoardMixin:Refresh` uses the list or substitutes an empty list for nil. |
| `C_QuestLog.HasActiveThreats` | `QuestLogDocumentation.lua:710–715`: no arguments, Boolean result. | `Blizzard_WorldMapTemplates.lua:768`: `WorldMapThreatFrameMixin:Refresh` checks whether to evaluate the current map for threats. |
| `C_QuestLog.GetActiveThreatMaps` | `QuestLogDocumentation.lua:106–112`: no arguments, list of numeric map IDs or no values. | `Blizzard_WorldMapTemplates.lua:754,825`: the threat frame checks for a matching bounty set and reads the maps for navigation. |

- [ ] **INFERRED (PTR simulator contract):** reuse the Retail tracking queries. `IsFilteredOut` reads the live mask and reports a nonzero filter as excluded when no requested bit is enabled. `GetDefaultTrackingValue` reads initialized defaults and requires all requested bits.
- [ ] **INFERRED (PTR simulator contract):** reuse the Retail quest queries. Bounties are nil for an unresolved map and a list for a resolved map, even when empty. Threat presence reads eligible quest-log entries. Active threat maps are a separate [supplied list](quest-map-provider-inputs.md) in supply order, with no Lua values when empty.

These declarations and consumers do not establish the native PTR tracking masks, bounty selection rules, or threat flag policy.

## Best-guess basis

Native build 70688 evidence WM1–WM3 reports VERIFIED local decisions and EMULATED result publication. WM15 establishes a local refresh and group-member lookup but not continuous Lua publication. The Lua-visible connections are best guesses; no live client transition was observed. The default tracking mask is the verified initialized value `0x2f5aef`. The simulator resolves map membership through explicitly supplied bounty sets and reads explicitly supplied bounty rows; this is a best-guess projection, not a native catalog. Ambiguous supplied membership is rejected.

## How it works

- [Bounty-set associations](bounty-set-map-relations.md)
- [Minimap filter default](minimap-filter-default.md)

## Implementation inventory

`src/c_api/c_minimap_tracking.rs`, `crates/sim-quests/src/c_api/c_map_bounties.rs`: Retail API projections from tracking defaults and supplied state. `src/c_api/c_quest_log.rs`: Retail campaign refresh and group quest membership queries.

## Tests asserting this spec

- `tests/test_keybindings_panels_detail.rs`: original Retail filter, bounty board, and threat frame cases.
- PTR regression target: `tests/ptr_worldmap_queries.rs` — original filter, bounty board, and threat consumers with supplied state.

## Known gaps (current cycle)

- [ ] Real-client publication and runtime transitions are unobserved; inferred defaults and results are not live-client proof.
- [ ] Native bounty selection and map ancestry rules are not established by the provided evidence.
- [ ] Quest flag domain meanings and producers are unknown; do not infer them from their bit values.
- [ ] Native campaign-header membership, order and notification remain unknown. See [the host-supplied header contract](campaign-state.md).

## Out of scope

PTR `C_Map` changes, publication sweeps, C_Widget, other lanes and historical client profiles.
