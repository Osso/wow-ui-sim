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
typed row-or-nil boundaries, and selected/watched ID routing. R88f.A.80–A.81 supplies activity argument/index constraints. These
answers do not establish native Forever internals or every Retail producer.

**VERIFIED absent globals:** `GetFactionInfoByID`, `GetWatchedFactionInfo`,
`SetWatchedFaction`, `GetGuildFactionInfo`, `GetSelectedFaction` and
`SetSelectedFaction` do not exist on Retail, PTR and Forever (wowless API dumps
12.1.7.71423, 12.1.7.71238, 12.2.0.71371 and 1.60.1.71427). No loaded vendor
file defines or calls one. The simulator does not register them; addons use
`C_Reputation`.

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

**VERIFIED (R88h236):** Camelot `ReputationFrame.lua:914–923` sends the selected sort index on check and zero on clear. `StatusTrackingManagerOverrides.lua:2–4` registers `UPDATE_FACTION`; `Shared/StatusTrackingManager.lua:17–29,339–344` refreshes the existing bar before choosing which bars to show. **INFERRED simulator contract:** A changed watch ID, by index or by ID, sends exactly one `UPDATE_FACTION` on the model profiles; the same ID is a no-op with no event. Retail `Mainline/ReputationFrame.lua:82,132` registers and refreshes on `UPDATE_FACTION`, so unwatching there notifies the original consumer; the native watch event name is **UNKNOWN** (see Q7 CORRECTED) and this name is **INFERRED**. Native watch event timing is **UNKNOWN**. The original checkbox and HUD tests in `tests/forever_visible_ui_15.rs` cover both switch directions, repeated ID and clear.

**VERIFIED (R, F) index and at-war rules (clean-room Q6–Q8, Q7 CORRECTED 2026-12-14 re-check R 70688 / F 70707, supersedes earlier Q7):** Lua 0 raises **no** error for `ExpandFactionHeader`, `CollapseFactionHeader`, `SetSelectedFaction`, `SetWatchedFactionByIndex` and `ToggleFactionAtWar`; the reader subtracts 1 unconditionally, so 0 becomes the out-of-range sentinel UINT32_MAX. `SetSelectedFaction(0)` clears the selection; `SetWatchedFactionByIndex(0)` unwatches (broadcast unless already unwatched); `ExpandFactionHeader(0)`, `CollapseFactionHeader(0)` and `ToggleFactionAtWar(0)` are no-ops. There is no "index 0 = all"; `ExpandAllFactionHeaders` and `CollapseAllFactionHeaders` are the separate all-header functions. Lua 1 is the first visible row. A numeric oversize index behaves as out of range the same way. Errors are raised only for an absent argument (where required), non-numbers, negatives, values above 4294967295, and secret values. `GetSelectedFaction` returns 0 when nothing is selected. `ToggleFactionAtWar` takes a 1-based sort index, maps to that row's factionID, is a no-op for a header row with factionID 0, and returns nothing. It has **no `canToggleAtWar` gate**; `canToggleAtWar` is display state only. The simulator model reads standing (`currentStanding`, `reputation_admin.rs`) and blocks clearing at-war below −3000, leaving the bit unchanged with no event; it also blocks the change for the faction at internal sort position 0 (Lua index 1, e.g. Retail's shipped Stormwind first row) and for a record index outside 0..999 (**VERIFIED** Q8 gates; the mapping of host `reputationIndex` to the native record index is **INFERRED**), again with no event; the retained event carries no record-index payload, although Q8 identifies the record index as the native payload, so payload parity is a known gap; the player-flag 0x80000 and companion-bit 0x10 setter gates are **not modeled** and remain gaps (the model holds no such state). The change event fires only when the bit actually changes; its name is **UNKNOWN**. The retained `UPDATE_FACTION` notification is **INFERRED**. On Mists, Wrath, Era and Anniversary the seeded toggle is a silent no-op, matching master; the modern writer mutation is kept off those profiles. `SetLegacyReputationsShown` with a missing or non-bool argument raises a Lua error (**VERIFIED (R, F) Q6**).

**VERIFIED (PTR) handler presence:** PTR declares the same modern handlers. **INFERRED (PTR):** behavioural equivalence to Retail for Q6–Q8. **UNKNOWN (PTR):** sub-details for the legacy filter, index 0, and the toggle gate.

**VERIFIED (R, F) consumers (not a break):** the original Retail `Mainline/ReputationFrame.lua:286` (`ReputationEntryMixin:OnClick`) and `:751` (`ClearSelectedFaction`), and Forever `Camelot/ReputationFrame.lua:175` and `:829`, pass literal `0` to `SetSelectedFaction` to deselect/clear; Retail `:832` and Forever `:917` pass literal `0` to `SetWatchedFactionByIndex` on watch uncheck. With the corrected Q7 semantics those paths clear selection / unwatch without a Lua error, matching native behaviour. No vendor Lua is changed. PTR `Mainline/ReputationFrame.lua:772/:853` passes 0 the same way (**INFERRED identical**).

**VERIFIED (Retail 12.1.5.70688, clean-room request 102):** the headers `Inactive` (ID -1) and `Other` (ID 0) have no faction record. Their row has reaction 2, faction ID 0, an empty description and an empty bar. **INFERRED (PTR, Forever):** the same. The simulator applies this to a supplied header with an ID of 0 or less and without reputation.

**UNKNOWN:** authoritative faction acquisition, locale and Faction/Group DB2
relations, native nested/inactive/collapsed list ordering, player/account
sources, guild membership lifetime, and server events are not filled from
invented records. At-war/reward-preload native side effects are not modeled by
this migration.
