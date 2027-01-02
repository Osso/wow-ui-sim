# Explicit stat inputs for former constant producers — B88

Ten stat queries returned a wrapped constant or an unrelated proxy. Each now reads its own explicit host input. The 12.0.5 [GlobalAPI source](../../data/third-party/warcraft-wiki/patch-api/sources/12.0.5-api-changes.txt) gives every one the single delta `+ SecretWhenUnitStatsRestricted`; wrapping a constant earned no credit under the [output-restriction contract](unit-stat-output-restriction.md), so the rows stayed pending.

| Source ID suffix | Query | Input | Returns |
|---|---|---|---|
| 422 | `GetBlockChance` | `player.stats.block_chance` | 1 |
| 478 | `GetShieldBlock` | `player.stats.shield_block` | 1 |
| 440 | `GetHitModifier` | `player.stats.hit_modifier` | 1 |
| 488 | `GetSpellHitModifier` | `player.stats.spell_hit_modifier` | 1 |
| 434 | `GetExpertise` | `player.stats.expertise` (main-hand, off-hand, ranged) | 3 |
| 436 | `GetExpertisePercent` | `player.stats.expertise_percent` (same order) | 3 |
| 452 | `GetModResilienceDamageReduction` | `player.stats.mod_resilience_damage_reduction` | 1 |
| 470 | `GetPvpPowerDamage` | `player.stats.pvp_power_damage` | 1 |
| 472 | `GetPvpPowerHealing` | `player.stats.pvp_power_healing` | 1 |
| 464 | `GetPetSpellBonusDamage` | `pet.spell_bonus_damage` (`None` → the spell power of the owner for a pet of Retail and PTR, else 0) | 1 |

Cached retail `PlayerScriptDocumentation.lua` declares each as a no-argument function with `SecretWhenUnitStatsRestricted = true` and nonnil number returns in the order above. Contract context, not native execution evidence.

## What it must do

- [x] Each query returns exactly its declared number of results, read live from its own input. Unconfigured inputs return zero; the zero default is simulator policy.
- [x] Inputs are independent: changing one never moves another. Expertise and expertise percent are separate triples with no conversion between them.
- [x] `GetShieldBlock` no longer returns armor and no longer reads a unit argument; any argument is ignored.
- [x] `GetPetSpellBonusDamage` reads its optional input first, and then it does not depend on the player. Without a pet and an input it is 0.
- [x] Inputs are per environment.
- [x] Under explicit `unit_stats_restricted`, every result is a secret host number with value and arity preserved, plain again when the flag clears.
- [x] Restricted results are opaque to tainted callers: unwrap and arithmetic fail, caller taint is unchanged.

## How it works

- [Lua API](../lua-api.md)
- [Unit-stat output restriction](unit-stat-output-restriction.md) — shared wrapper and restriction flag.

## Implementation inventory

- `crates/sim-base/src/lua_api/state_types/character_world.rs` — nine `CharacterStats` inputs.
- `crates/sim-base/src/lua_api/sim_substates/mod.rs` — `PetState.spell_bonus_damage`.
- `src/lua_api/globals/real/combat_stats.rs`, `src/lua_api/globals/unit_stats.rs`, `src/lua_api/globals/real/pet_stats.rs` — producers.

## Tests asserting this spec

- `tests/character_stats/explicit_inputs.rs` — nine cases: zero defaults, per-input values, live independent updates, shield block versus armor and unit argument, expertise triples, optional pet input, environment isolation, restriction toggle, tainted opacity.
- `tests/character_stats/stat_restriction_fixtures.lua` — `GetShieldBlock` fixture changes from the armor proxy `1234` to the unconfigured `0`.

## Development proof and independent bounded acceptance — 2026-10-03

| Stage | Revision | Result |
|---|---|---|
| Inputs RED | `be7c0cc2c` | `character_stats::` 33 PASS / 11 FAIL: all nine new cases plus the two restriction-matrix tests on the changed `GetShieldBlock` fixture. |
| Producers GREEN | `62d0ce70f` | `character_stats::`, `unit_stats::`, `pet_stats::` 79/79, cargo exit0, no warnings; `cargo fmt --check` exit0; startup `lua-errors` `[]`. |

Main accepts an independent GPT-6.1-sol review of both commits: **ACCEPT WITH QUALIFICATIONS** (report SHA256 `2a7f0f1adae2b2b1aa40196fb3cc820f28d7f1edceda1b7414bb50e15d95db34`, scratchpad-only). It confirmed every producer reads its own field through `push_stat_number`, no producer is still constant, the removed zero helper had only these three callers, fields and producers are ungated alike, and each new test fails against the old producers except the zero-default case, which the old shield proxy alone fails. It reran `character_stats::` itself: **44 passed, exit0**. Retail `PaperDollFrame.lua` calls `GetShieldBlock()` with no arguments and feeds the value to armor-effectiveness helpers that handle zero; no zero-specific error was found by inspection.

Checked requirements are bounded simulator proof. Independence and environment isolation are sampled, not exhaustive over all ten inputs. Older-profile compilation or execution, paper-doll panel interaction and `cargo check` were not run.

[Page accounting](../../data/project/patch-api/sources/12.0.5-page-coverage.json): rows422/434/436/440/452/464/470/472/478/488 `bounded-coverage` under new capability `explicit-stat-inputs`; **92 capabilities/362 IDs; 109 pending /209 bounded /11 partial /33 metadata**.

## B92 `UnitAttackSpeed` swing times — row 504

Source ID `global api-Unit UnitAttackSpeed-504`, delta `+ SecretWhenUnitStatsRestricted`. Cached `UnitDocumentation.lua` declares nonnil `unit: UnitToken`, returns nonnil `attackSpeed: number` and nilable `offhandAttackSpeed: number`. The provider returned the literal pair `2.0, 2.0` for every unit.

- [ ] The player has the delay of the weapon in each hand, 2 seconds for a main hand without one, and no second result without a weapon in the off hand ([weapon damage](weapon-damage.md)). INFERRED: haste divides the delay by 1 + its percentage. The pet has the time of the main hand.
- [x] A `None` off-hand returns a plain, non-secret nil as the second of exactly two results.
- [x] Party snapshots get a synthetic `2.0` main-hand time and no off-hand; unknown units return `0` and nil. Neither reads player inputs. Target and focus share the same snapshot code by inspection but are not asserted. The party snapshot is returned even when `UnitExists` reports false for an inactive group, as for every other unit-stat query; that pre-existing discrepancy is unchanged.
- [x] Under explicit `unit_stats_restricted` each numeric result is a secret host number with its value preserved, plain again when the flag clears, and opaque to tainted callers without changing their taint.

Tests: `tests/unit_attack_speed.rs`. Unit-token handling is unchanged: a missing or non-string argument still falls back to `"player"`, and the cached `AllowedWhenUntainted` selector policy is not modeled.

B92 proof: inputs `cb1fc14ab` RED 0 PASS / 4 FAIL (one of those four failed on a test-side `UnitExists('party1')` assertion rather than on speeds; removed); producer `ca7e6778e` GREEN 73/73 across `unit_attack_speed::`, `character_stats::`, `unit_stats::`, startup `lua-errors` `[]`. Independent GPT-6.1-sol review **ACCEPT WITH QUALIFICATIONS** (report SHA256 `2cabc6228fb5a7e2e38a927aafd79e666e86177648414afe1804f75c194cd3fb`, scratchpad-only), own rerun `unit_attack_speed::` 4/4. Retail `PaperDollFrame.lua` guards every off-hand use and never divides by attack speed. Nonplayer and unknown results changed from `2, 2` to `2, nil` and `0, nil`; older-profile execution was not run.

## Known gaps (current cycle)

- [ ] Default shield block is now zero instead of armor, which changes the block-mitigation number the paper doll shows until a host configures the input.

## Out of scope

- Native formulas, rating conversions, gear or talent derivation: none exists; these are host-configured snapshot values. `CharacterStats::compute` builds a fresh snapshot, so configured inputs do not survive a recompute.
- Automatic restriction activation, secret-argument policy, native parity.
- Older profiles share these producers and inputs but no older-profile execution or parity is claimed.
