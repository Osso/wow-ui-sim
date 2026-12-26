# Spell charge state and duration queries

Casts, time and the client tables change the charges: see [spell recovery](spell-recovery.md). The spell-keyed charge state backs `C_Spell.GetSpellCharges`, `C_ActionBar.GetActionCharges`, and Retail 12.0.5+ action/spell/spellbook charge durations. Forever 1.60.1.70707 also publishes `C_Spell.GetSpellChargeDuration` and `C_SpellBook.GetSpellBookItemChargeDuration`; R17 measured the same decisions on Retail 12.1.5. Source: `src/c_api/charge_state.rs`. See [duration core](duration-core.md) for existing time/rate semantics.

## What it must do

- [ ] Give no charges to a spell with neither a supplied state nor a charge category in the client table ([spell recovery](spell-recovery.md)). Both table queries expose `currentCharges`, `maxCharges`, `cooldownStartTime`, `cooldownDuration`, and `chargeModRate` from the same input, including at maximum charges. Without charges, `C_Spell.GetSpellCharges` gives no value and `C_ActionBar.GetActionCharges` gives a table with zeros (also for an empty slot from 1 to 228; no value outside); `isActive` is present on every client but Wrath.
- [ ] On Retail 12.0.5+ and the R17 Forever/Retail 12.1.5 surfaces, missing charge state or unresolved identity returns no duration. R17 verifies zero return values for valid unknown spell/slot and no charge system, but a supported inactive system returns a zero LuaDurationObject. Invalid/missing identifiers and invalid book banks raise an argument error. Ordinary cooldown/GCD, action membership and spellbook membership do not establish charges.
- [ ] On Retail 12.0.5+, configured current charges at or above maximum return a fully elapsed zero-span duration at query time. This rule comes from the retained [12.0.5 source](../../data/patch-api/sources/12.0.5-api-changes.txt).
- [ ] Active recharge snapshots explicit start/base duration/rate through duration-core semantics. Current activity and inactive zero-span rules are defined by the [12.0.1 extract follow-up](cooldown-restriction.md#1201-extract-follow-up); no native recharge/rate parity is claimed.
- [ ] A recharge ends at `start + duration` for each `chargeModRate`; `cooldownDuration` is real time and no getter or recovery divides it by the rate. Source: [clean-room answer 222](duration-core.md#rate-and-endpoint-formulas) B. Retail and Forever VERIFIED; PTR and Mists VERIFIED for the charge update and start, INFERRED for the conversion to seconds; other profiles not covered. A rate of 0 recharges; negative rates do not: simulator policy, native UNKNOWN.
- [ ] Use existing numeric/seeded-alias spell identity, actual action-to-spell assignments and player spellbook slot/bank resolution. Reject unresolved banks/slots; do not invent pet or macro mappings.
- [ ] Existing duration snapshots retain their configured timing after input/mapping changes, while elapsed/remaining observations follow the simulator clock. New queries read current input.
- [ ] Preserve earlier spell/book duration publication boundaries; Forever is not an earlier profile for its two documented duration APIs. The already-published action duration query uses the shared explicit model globally, not an empty-object fallback; pre-12.0.5 maximum charges have no active recharge duration (inference). Table queries replace fabricated placeholders; earlier profiles preserve the five-field shape, while the [12.0.1 extract follow-up](cooldown-restriction.md#1201-extract-follow-up) adds public activity on the supported later epoch.
- [ ] An explicit row with `max_charges == 0` does not configure a charge spell: all queries answer as for a spell without charges. This is an input validity policy, not native behavior.
- [ ] Retail 12.0.5+ zero-span durations report expired and elapsed fraction one, remaining fraction zero; duration quantities remain zero. Default/reset/future-start zero spans follow this same core rule. Mapping “fully elapsed” to these two observations is explicit inference; HasStarted/IsActive remain unchanged.

## How it works

- [Duration core](duration-core.md)
- [Charge model](../wiki/systems/spell-charge-state.md)

## Implementation inventory

- `src/c_api/charge_state.rs`: public five-field input, shared table/duration producers.
- `src/lua_api/state/sim_state.rs`, `src/lua_api/state.rs`: empty `spell_charges` map and default.
- `src/c_api/c_spell.rs`: existing identifier resolver and authoritative spell queries.
- `src/c_api/c_spell_book.rs`: existing slot/bank resolver and charge duration registration.
- `src/lua_api/globals/action_bar_api.rs`: actual action assignment and shared charge queries.
- `src/lua_api/globals/lua_duration_object.rs`: validated rate-aware duration snapshot constructor.
- `src/lua_api/workarounds/temporary/spell_static_defaults.rs`: obsolete charge fallback removed; unrelated defaults retained.

## Tests asserting this spec

`tests/cooldown_probes/forever_duration.rs::forever_charge_duration_distinguishes_missing_active_and_full_charges` covers the R17 Forever publication, argument, arity, active, inactive, and full-charge boundary using supplied state. `tests/cooldown_probes/charge_duration.rs` remains in the existing grouped integration binary. Initial actual RED at `e0a46d691`: 4 cases, 1 passing no-data spell control and 3 failures (`/tmp/patch-12.0.5-batch5-charge-red.log`). Type/input and concrete fixtures committed at `d1f2474e5`, strengthened nonnil assertions at `91a0bfb55`; concrete fixture RED at `eac08bda3` records 10 cases, 1 pass and 9 expected failures (`/tmp/patch-12.0.5-batch6-charge-red.log`; exact argv in `/tmp/patch-12.0.5-batch6-runs.json`). This includes direct shared zero-span failure before core changes. Producers and core correction follow that RED; batch7 post-change charge fixtures PASS 10/10; independent final gates remain parent-owned. Existing `tests/duration_core.rs` zero/reset/default expectations are epoch-aware; direct zero-span and zero-maximum input cases join the grouped charge fixtures.

The passing no-data spell control did not prove a modeled provider: `runtime_surface_bootstrap.lua:65–76` lazily installs a nil-returning closure for an unresolved namespace key. The authoritative explicit registration replaces that key, not the unrelated namespace policy.

## Known gaps (current cycle)

- [ ] Batch7 GREEN observed; earlier-profile controls and independent format/check/readability/final proof remain pending. Snapshot startup proof is recorded in the patch audit.
- [ ] Native rate interpretation, return arity, malformed input/error behavior, snapshots and charge transitions remain unprobed. Future native fixture: one configured charged spell at max and during recharge, compare all five table fields plus duration timing/rate before and after one charge use.

## Out of scope

- Pet-bank and macro association: no explicit model/evidence authorized.
- Charge-table restriction is covered separately by [cooldown restriction](cooldown-restriction.md); secret spell identifiers remain unresolved. Vendor edits, deployment and native Forever probes are excluded; no security bypass or native parity claim.

## Batch7 observed proof — 2026-10-01

Observed batch7 default build snapshot `c5ba89ae3d35a951cd77ca8b773b4bfc56ad9ebd`, rilua `6044544b960cd68b4b0c58bb3373412757c2caee`, compiled successfully in 34m51s. Exact argv, artifact SHA256 and referenced outputs: `/tmp/patch-12.0.5-batch7-integration-runs.json` and `/tmp/patch-12.0.5-batch7-lib-runs.json`. Independent verifier 104 report `/tmp/patch-12.0.5-batch7-independent-proof.md` was not yet available when recording these logs; no independently validated final acceptance, native parity or whole-page completion is claimed.

`cooldown_probes::charge_duration::` PASS 10/10 (`/tmp/patch-12.0.5-batch7-integration-2.log`); `duration_core::` PASS 27/27 (`/tmp/patch-12.0.5-batch7-integration-3.log`). Earlier-profile controls and automatic progression remain unproven.

## Batch11 bounded controls — 2026-10-01

Batch11 at `d8a93bec37dc09980e41dd37b63d0dd26be88668` records **24 PASS / 0 FAIL**: policy 8, charge controls 10, ignoreGCD controls 6. `/tmp/patch-12.0.5-batch11-runs.json` binds all three logs (`run-0.log` through `run-2.log`) to integration artifact SHA-256 `a4d6874b74ceb453fe834a4e155d7ba58315f1e76c647b659631c3d478ded72f`; each exits 0. Startup metadata `/tmp/patch-12.0.5-batch11-startup-run.json` binds the same revision to `lua-errors`, exit 0, stdout `[]`. This is bounded development execution, not native parity or whole-page completion. See [restriction contract](cooldown-restriction.md) for the three table producers, per-field policy, guarded action/book selectors and unresolved secret spell identifiers. Earlier-profile controls and independent current fmt/check/audit remain pending.
