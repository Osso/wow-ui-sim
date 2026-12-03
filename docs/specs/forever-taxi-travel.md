# Forever taxi departure

VERIFIED: Camelot 70707 `Blizzard_UIPanels_Game/Shared/TaxiFrame.xml:3–17` calls `TakeTaxiNode(slot)` on the original destination button.

INFERRED: On a reachable supplied slot in an open taxi session, debit the supplied fare once, set `UnitOnTaxi("player")`, close the taxi interaction, and publish `PLAYER_MONEY`, `TAXIMAP_CLOSED`, and `PLAYER_CONTROL_LOST`. Reject unreachable, missing, unaffordable, or already active flights without changing balance. Flight arrival timing and native event sequence are unknown.
