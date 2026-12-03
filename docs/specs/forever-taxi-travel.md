# Forever taxi departure

VERIFIED: Camelot 70707 `Blizzard_UIPanels_Game/Shared/TaxiFrame.xml:3–17` calls `TakeTaxiNode(slot)` on the original destination button.

VERIFIED (R88h159, Retail 70688): `TakeTaxiNode` validates the slot, route and fare against the player balance and records the accepted selection. The fare check does not debit the balance. `UnitOnTaxi` reads a separate unit flag, and `TAXIMAP_CLOSED` has a separate notification site. Retail 70783 `Blizzard_FlightMap/FM_FlightPathDataProvider.lua:233–236` submits the selected pin's slot.

INFERRED (Retail and Forever): On a reachable supplied slot with a route in an open taxi session, request departure; on a later timer tick debit the supplied fare once, set `UnitOnTaxi("player")`, close the taxi interaction, and publish `PLAYER_MONEY`, `TAXIMAP_CLOSED`, and `PLAYER_CONTROL_LOST`. Reject unreachable, missing, unaffordable, pending or already active flights without changing balance. Flight arrival timing and native order between debit, flag and close remain UNKNOWN.
