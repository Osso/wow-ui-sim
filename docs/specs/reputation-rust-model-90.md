# Reputation classification and paragon rewards

**VERIFIED:** `src/c_api/c_reputation.rs` already owns the reward payload. Every client has its list in Rust: Retail, PTR, Forever and Mists in `SimState.reputation`; Wrath, Era and Anniversary in `SimState.factions`. This change concerns four existing names only.

## What it must do

- [ ] **VERIFIED** (clean-room Q2–4, Retail 12.1.5.70688 and Forever 1.60.1.70707): `IsFactionParagon`, `IsFactionParagonForCurrentPlayer`, `IsMajorFaction` and `GetFactionParagonInfo` require a numeric faction ID. Missing or nonnumeric input raises an error.
- [ ] **VERIFIED** (same builds): faction classification is separate from player qualification. A missing reward record gives zero results. A supplied reward returns current value, threshold, quest ID, pending flag, low-level flag and storage level.
- [ ] **INFERRED:** PTR uses the same query contract. **VERIFIED:** all four handlers exist on PTR 12.1.7.70668 (Q5).

## How it works

- [Modern reputation state](modern-reputation-host-state.md)

## Implementation inventory

- `src/c_api/c_reputation.rs` — **INFERRED** host mapping: a supplied paragon record or reward establishes capability. The host supplies the result of the linked player query separately. A major faction entry represents the major link, independent of unlock state.
- `src/c_api/reputation_model.rs`, `reputation_admin.rs` — **INFERRED** list replacement leaves classification and qualification intact.
- `crates/sim-quests/src/lua_api/globals/faction_probes.rs` — namespace registration.

## Tests asserting this spec

- `tests/keep_models_90.rs` and `tests/fixtures/reputation/paragon.lua` — original panel and API contract.
- `tests/c_reputation_paragon.rs` — [storage level and result types](faction-paragon-storage-level.md).

## Known gaps (current cycle)

- [ ] **UNKNOWN:** exact native error wording and PTR publish order.

## Out of scope

**UNKNOWN:** native record acquisition and server reward preloading. **VERIFIED:** the native qualification check requires a field-9 link and player progress; this contract accepts its observed outcome, not DB2 records or thresholds. No list, selection, filter or at-war changes.
