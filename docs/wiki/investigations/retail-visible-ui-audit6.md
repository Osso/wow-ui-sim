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

## Covenant residual

VERIFIED: FDID 3550882 (`uiframekyrianbackground.blp`) has alpha 255 for every texel of the measured 256×256 mip. The original `NineSlicePanelTemplate` has explicit frame level 500. Simulator captures show an opaque center across the content; R88h130 does not establish the native settled draw keys or final opacity for these instances. No general lowering or hiding of NineSlice centers is justified. This remains a residual, not a rendering fix.

## Sources

- [Original-consumer coverage](../../../tests/retail_visible_ui_audit6.rs) — supplied inputs and observable UI state.
- [Graphics consumer coverage](../../../tests/blizzard_settings_shared_loads.rs) — alternate capability inputs.
- [Item interaction inputs](../../admin-api/interactions.md) and [video capabilities](../../admin-api/video-capabilities.md) — host contracts.

## See Also

- [[layout-system]] — frame placement is not proof of drawing order.
- [[rendering-pipeline]] — rendering and group ordering.
