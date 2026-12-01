# Retail visible UI audit 6

Several apparently visual Retail failures were missing model inputs or runtime API publication, rather than renderer defects. The original consumers are the regression boundary. Native implementation and unsupplied server catalogs remain UNKNOWN (R88h128, R88h130, 2026-11-30).

## Findings

| Panel | VERIFIED simulator cause | INFERRED correction |
|---|---|---|
| Trading Post | The panel manager hides UIParent; the parentless DefaultScaleFrame inherited HUD visibility. Product enrichment also called missing Perks methods. | Independent fullscreen root, supplied held/frozen state and optional display metadata. Product list requires non-nil `uiGroupInfo`. Known event registrations normalize case for the original mixed-case `Perks_Program_CLOSE`. |
| Quest greeting | Selecting the offered quest reached missing origin, auto-accept and portrait queries. | Read the selected pending offer and its supplied classification. |
| LFG role check | Popup update called absent activity, difficulty, role availability and slot queries. | Project the supplied role check state, including its own slot identities; leave deserter state independent. |
| Item interaction | The conversion context lacked its predicate, and the interaction descriptor was empty. | Use the same location lookup as C_Item and the interaction's supplied acceptance and descriptor. |
| Legacy taxi map | The consumer called missing SetTaxiMap before drawing destinations. | Resolve continent art via the supplied UI map assignment and existing texture listfile. |
| Chat Channels | The group-channel section boundary was missing. | Use group rows and their supplied channel type. |
| Tabard vendor | The specialized model was reduced to PlayerModel; original initialization called absent methods. | Preserve TabardModel identity; supply 2D emblem variants, cost and save permission. Native palettes and 3D remain unsupported. |
| Island queue | C_IslandsQueue was absent. | Supply capacity, reward observations and scouting cards through widget set 127. Native weekly rotation and queue transaction are not inferred. |
| Item Upgrade | The original empty-state update called missing selected preview API. | Read a supplied selected bag-item preview; notify on select and clear. Native price calculation and upgrade transactions remain unsupported. |
| Graphics | Two global antialiasing queries were registered only for Forever. | Publish the shared capability model on Retail; the Forever-only graphics setting query stays profile-specific. |

## Camelot follow-up: taxi maps and Chat Channels

- **VERIFIED (simulator):** The Retail changes did not register the legacy taxi globals or `GetNumGroupChannels` on Forever. The original `TaxiFrame.lua:51`, `Blizzard_FlightMap.lua:87`, and `ChannelList.lua:116` aborted on their first missing call.
- **VERIFIED (70707 native getter, R88h137):** `GetTaxiMapID` reads stored state and returns no values for zero. `TAXIMAP_OPENED` carries the panel selector, not a map ID. **UNKNOWN:** What sets or clears the native stored map ID.
- **INFERRED (R88h128, R88h137):** Use the supplied taxi-map ID and slot state in both panels. The legacy panel resolves its texture through the pinned `UiMapAssignment` rows; the world-style FlightMap reads the existing map-art catalog. The stock World Map is a separate consumer: it queries `GetTaxiNodesForMap` for its own canvas ID.
- **INFERRED (R88h137):** The supplied group count marks the prefix of display rows before community rows. `GetChannelList` triples and permanent-channel types remain separate. **VERIFIED (70707 Lua):** Camelot's original `ChannelList` remaps private-party rows to Discord-party rows when Discord is active.

## Covenant residual

VERIFIED: FDID 3550882 (`uiframekyrianbackground.blp`) has alpha 255 for every texel of the measured 256×256 mip. The original `NineSlicePanelTemplate` has explicit frame level 500. Simulator captures show an opaque center across the content; R88h130 does not establish the native settled draw keys or final opacity for these instances. No general lowering or hiding of NineSlice centers is justified. This remains a residual, not a rendering fix.

## Sources

- [Original-consumer coverage](../../../tests/retail_visible_ui_audit6.rs) — supplied inputs and observable UI state.
- [Forever consumer coverage](../../../tests/forever_audit5_consumers.rs) — original taxi, FlightMap, and ChannelFrame routes.
- [Taxi scenario inputs](../../admin-api/taxi-map.md) — explicit panel and map IDs.
- [Graphics consumer coverage](../../../tests/blizzard_settings_shared_loads.rs) — alternate capability inputs.
- [Item interaction inputs](../../admin-api/interactions.md) and [video capabilities](../../admin-api/video-capabilities.md) — host contracts.

## See Also

- [[layout-system]] — frame placement is not proof of drawing order.
- [[rendering-pipeline]] — rendering and group ordering.
