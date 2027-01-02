# Regeneration from Spirit

The character pane of the Classic clients names the health and the mana that Spirit gives.

## What it must do

- [ ] Wrath: `GetUnitHealthRegenRateFromSpirit("player")` is `min(Spirit, 50) * OCTRegenHP + max(Spirit - 50, 0) * RegenHPPerSpt`, in health per second. The Mists client has the same form (UNVERIFIED lead of clean room 657, 8).
- [ ] `GetUnitManaRegenRateFromSpirit("player")`, in mana per second. INFERRED from the tables and public formulas: Wrath `Spirit * sqrt(Intellect) * RegenMPPerSpt`; Mists `Spirit * RegenMPPerSpt`; Era and Anniversary `min(Spirit, 50) * OCTRegenMP + max(Spirit - 50, 0) * RegenMPPerSpt`.
- [ ] The first result of `GetManaRegen` of these clients contains this mana.
- [ ] Another unit gives 0, because the simulator has no Spirit for it.

## How it works

The coefficients are those of the class and level in the game tables `data/blizzard/game-tables/` (sources in `provenance.json`). INFERRED: the 3.4.3 tables are those of 3.3.5.

## Implementation inventory

- `crates/sim-system/src/lua_api/globals/real/spirit_regen.rs`

## Tests asserting this spec

- `tests/wrath_character_stats.rs`, `tests/character_stats.rs`
