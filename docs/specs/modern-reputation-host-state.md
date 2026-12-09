# Retail and Forever reputation host state

The original Retail 12.1.5.70783 Mainline and Forever 1.60.1.70707 Camelot
`Blizzard_UIPanels_Game/*/ReputationFrame.lua` each rebuild the scroll data
provider from `C_Reputation.GetNumFactions` and `GetFactionDataByIndex`, then
display each original row's supplied name and standing. The UI does not
supply faction data itself. The old simulator fixture's eleven ordered
rows (three category headers plus eight factions), watched ID 2590,
descriptions, thresholds, standings, and synthetic always-present guild
row 1168 were not established as a client startup state. They remain
compatibility data only on profiles outside this change.

**VERIFIED API shape:** both pins'
`Blizzard_APIDocumentationGenerated/ReputationInfoDocumentation.lua`, including
`FactionData` at line 341, define the native namespace and fields. Adjacent
Retail 12.1.5.70688 evidence R88f.A.58–A.74 supplies checked index/ID conversion,
typed row-or-nil boundaries, selected/watched ID routing, and the zero-index
expand case. R88f.A.80–A.81 supplies activity argument/index constraints. These
answers do not establish native Forever internals or every Retail producer.

**INFERRED simulator mapping:** the host supplies `SimState.reputation` rows
and optional guild state through `A_Admin.SetReputationFactions`
([admin input](../admin-api/reputation.md)); the vector starts empty with no selected or watched
ID. A row's header and child flags designate groups in supplied order. Collapse
and expansion change this local projection and notify observers through
`UPDATE_FACTION` once when the header state changes. Activity writes remain
local and require a supplied valid reputation index and eligibility. When a
header named `Inactive` is supplied, inactive child rows outside that group
appear after its supplied children, unless the header is collapsed. Changing
those rows back to active restores their supplied order. The input list is
not rewritten. An activity state change also sends `UPDATE_FACTION` so the
original panel can refresh its list and selection. The name match is a
scenario convention for the English Inactive heading, not a native numeric
identifier. No header is synthesized, and an initially inactive child with
no supplied active group has no inferred active-group assignment. A retained
numeric sort preference and a legacy-visibility flag do not imply a native
sorter/filter. A missing
guild row stays absent rather than synthesizing a faction. Merchant
requirements read the same model; the old inferred reaction comparison is
unchanged and missing rows fail. Existing paragon/major faction backing is
outside this model.

**VERIFIED consumer evidence:** Camelot `Blizzard_UIPanels_Game.toc:61–70`
selects `Camelot/ReputationFrame.lua`, whose `:148–151,194–211` refresh the
ScrollBox on `UPDATE_FACTION`; `:274–299,888–907` bind collapse and activity
controls. Retail `Mainline/ReputationFrame.lua:132–151,205–225,810–822`
uses the same event and API, including the same inactive tooltip text.
Both profiles declare `CollapseFactionHeader`, `ExpandFactionHeader` and
`SetFactionActive` in `ReputationInfoDocumentation.lua`. The event timing
and grouping algorithm above are INFERRED local behavior, not a native
packet or list-order claim.

**VERIFIED (R88h236):** Camelot `ReputationFrame.lua:914–923` sends the selected sort index on check and zero on clear. `StatusTrackingManagerOverrides.lua:2–4` registers `UPDATE_FACTION`; `Shared/StatusTrackingManager.lua:17–29,339–344` refreshes the existing bar before choosing which bars to show. **INFERRED simulator contract:** A changed Forever watch ID, by index or by ID, notifies that listener after updating state. Setting the same ID remains a no-op. Native watch event timing is **UNKNOWN**. The original checkbox and HUD tests in `tests/forever_visible_ui_15.rs` cover both switch directions, repeated ID and clear.

**UNKNOWN:** authoritative faction acquisition, locale and Faction/Group DB2
relations, native nested/inactive/collapsed list ordering, player/account
sources, guild membership lifetime, and server events are not filled from
invented records. At-war/reward-preload native side effects are not modeled by
this migration.
