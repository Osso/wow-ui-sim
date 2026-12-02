# War Mode and rated PvP observations

Retail exposes independently supplied phase, inspected ratings, and personal specialization summaries.

## Model boundaries

- War Mode desired state changes after an eligible click; active phase remains host supplied. The original button reads area eligibility and player context. Native composition and notification timing are **INFERRED** (R88h150: UNKNOWN).
- The Inspect model selects the reply by the inspected GUID. Rated BG, Shuffle and Blitz use the same bracket storage as the legacy arena getter, at indices 4, 7 and 9 (VERIFIED native 70688, R88h150). The original Inspect tab displays the supplied wins and losses.
- Personal rated spec summaries do not share the inspected cache; the original Conquest tooltip displays weekly and season counts only if supplied.

## Sources

- [War Mode and rating contract](../../specs/pvp-war-mode-button-and-ratings.md) — inputs, API contracts and pinned original consumers.

## See Also

- [[consumer-selection-and-red-proof]] — profile selection and proof boundaries.
