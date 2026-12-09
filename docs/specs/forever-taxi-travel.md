# Forever taxi departure

VERIFIED: Camelot 70707 `Blizzard_UIPanels_Game/Shared/TaxiFrame.xml:3–17` calls `TakeTaxiNode(slot)` on the original destination button.

VERIFIED (R88h159, Retail 70688): `TakeTaxiNode` validates the slot, route and fare against the player balance and records the accepted selection. The fare check does not debit the balance. `UnitOnTaxi` reads a separate unit flag, and `TAXIMAP_CLOSED` has a separate notification site. Retail 70783 `Blizzard_FlightMap/FM_FlightPathDataProvider.lua:233–236` submits the selected pin's slot.

INFERRED (Retail and Forever): On a reachable supplied slot with a route in an open taxi session, request departure; on a later timer tick debit the supplied fare once, set `UnitOnTaxi("player")`, close the taxi interaction, and publish `PLAYER_MONEY`, `TAXIMAP_CLOSED`, and `PLAYER_CONTROL_LOST`. Reject unreachable, missing, unaffordable, pending or already active flights without changing balance. Flight arrival timing and native order between debit, flag and close remain UNKNOWN.

## Retail request refusal

INFERRED (R88h231): A reachable pin that the player cannot afford emits `UI_ERROR_MESSAGE` with the shipped taxi affordability code and text. The original `UIErrorsFrame.lua:20–22,146–148` displays the message. Keep the map open and do not schedule departure, debit the fare, or put the player on a taxi. The native trigger and payload are UNKNOWN. A separate rejection at deferred departure retains existing behavior.

Test: Retail original Beta and Gamma pin clicks with one copper short and at the exact fare (`tests/ui_fix_65.rs`).

## Displayed fare

VERIFIED (R88h159, Retail 70688 and Forever 70707): `TaxiNodeCost(slot)` returns one number for a valid slot, including zero for a free fare or absent price context. Invalid slots take an error path. Retail adjusts the fare in single precision using the current floating-point rounding mode; Forever uses double precision and rounds half ties away from zero. INFERRED: the simulator uses nearest-even for Retail and receives the adjusted amount from the existing `cost` input. It does not introduce fare multipliers or price constants. The rounded fare feeds the existing deferred departure model.

Original consumers: both pinned `Blizzard_FlightMap/FM_FlightPathDataProvider.lua:241–265` (reachable pin hover), and `Blizzard_UIPanels_Game/Shared/TaxiFrame.lua:161–162` (legacy button hover). Test: `tests/blizzard_shared_map_data_providers_loads.rs::flight_map_hover_displays_profile_rounded_fares`.

## Ordinary World Map pins

VERIFIED (R88h137, Retail 70688 and Forever 70707): `C_TaxiMap.GetTaxiNodesForMap(uiMapID)` returns a table including when empty. Accepted records publish exactly `nodeID`, `position`, `name`, `atlasName`, `faction`, `textureKit`, and `isUndiscovered`; no flight session state or slot index. A node must pass the node flag and applicable condition checks, and its projection must not return map zero or status 1. The display position is projected X plus the node X offset and projected Y minus the node Y offset, without clamping. Discovery failure takes priority over the special condition, which takes priority over faction art. `isUndiscovered` identifies the selected undiscovered atlas token. The World Map query does not use the current flight master. Do not apply these display offsets or rejection rules to flight-master slot positions.

INFERRED: the simulator receives candidate projections, applicable check outcomes and a resolved texture kit through `A_Admin.SetTaxiMapNodes`. The native record lookup and session-specific candidate selection are UNKNOWN. The original consumer is `Blizzard_SharedMapDataProviders/FlightPointDataProvider.lua:7–30` in both builds. `Blizzard_APIDocumentationGenerated/TaxiMapDocumentation.lua:11–55,74–81` declares both queries and the map result fields. The wrapper is replaced with the shared model; PTR's pinned declaration has the same field shape, while Mists/Era/Anniversary declare `textureKitPrefix` and the shorter flight-master record. Wrath has no pinned taxi-map documentation; its prior callable compatibility surface is retained without a native parity claim.

Test: `tests/blizzard_shared_map_data_providers_loads.rs::world_map_taxi_pins_apply_projection_and_art_priority`.
