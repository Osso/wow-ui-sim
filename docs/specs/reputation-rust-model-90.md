# Reputation classification and paragon rewards

**VERIFIED:** `src/c_api/c_reputation.rs` already owns the reward payload. Retail and Forever already exclude `temporary/reputation_state.rs`. PTR retains its existing list. This change concerns four existing names only.

## What it must do

- [ ] **VERIFIED** (clean-room Q2–4, Retail 12.1.5.70688 and Forever 1.60.1.70707): `IsFactionParagon`, `IsFactionParagonForCurrentPlayer`, `IsMajorFaction` and `GetFactionParagonInfo` require a numeric faction ID. Missing or nonnumeric input raises an error.
- [ ] **VERIFIED** (same builds): faction classification is separate from player qualification. A missing reward record gives zero results. A supplied reward returns current value, threshold, quest ID, pending flag, low-level flag and storage level.
- [ ] **INFERRED:** PTR uses the same query contract. **VERIFIED:** all four handlers exist on PTR 12.1.7.70668 (Q5).

## How it works

- [Modern reputation state](modern-reputation-host-state.md)

## Implementation inventory

- `src/c_api/c_reputation.rs` — faction classification and reward queries.
- `src/lua_api/globals/faction_probes.rs` — namespace registration.

## Tests asserting this spec

- `tests/keep_models_90.rs` and `tests/fixtures/reputation/paragon.lua` — original panel and API contract.

## Known gaps (current cycle)

- [ ] **UNKNOWN:** exact native error wording and PTR publish order.

## Out of scope

**UNKNOWN:** native record acquisition and server reward preloading. No list, selection, filter or at-war changes.
