# Newly boosted character

`IsCharacterNewlyBoosted()` reports the supplied player boost status.

## What it must do

- [ ] INFERRED: Retail and Forever accept `characterNewlyBoosted` in `A_Admin.SetGlobalObservations`. The no-argument query returns one boolean, false when unsupplied (the previous offline default).
- [ ] VERIFIED source selection: `Blizzard_SharedXML.toc` selects `GameRulesUtil.lua:70–76` on Retail and Forever. The original splash gate suppresses available splash content on a newly boosted character.

Generated declarations: Retail, Forever and PTR `PlayerScriptDocumentation.lua:1072`, `:1279`, `:1289` respectively. VERIFIED (PTR 70493): `Blizzard_SpellBookFrameTutorials.lua:111` calls this global on the player tab. INFERRED: PTR accepts the same boost observation and defaults to false when omitted.

## How it works

- [Host observations](../admin-api/scenario-observations.md)

## Implementation inventory

- `src/lua_api/globals/real/global_observations.rs` (Retail/Forever) and `ptr_party_lfg_backfill.rs` (PTR): supplied status and query.

## Tests asserting this spec

- `tests/api_gaps_45_consumers.rs::original_splash_gate_respects_new_character_boost`

## Known gaps (current cycle)

- [ ] UNKNOWN: native boost-status lifetime and tutorial completion policy.

## Out of scope

- Deriving boost eligibility or consuming character service products.
