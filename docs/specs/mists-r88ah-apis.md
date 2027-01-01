# Mists R88ah C APIs

This spec covers `C_CombatAudioAlert.IsEnabled` and `C_Spell.GetVisibilityInfo` in `crates/sim-system/src/c_api/mists_r88ah.rs`, published on Mists, Era and Anniversary. The native answer is `pr46-49-decomp-answers.md` (untracked decomp handoff), section `R88ah`.

## What it must do

- [x] **VERIFIED (R88ah, Mists 5.5.4.70631):** `IsEnabled()` takes no arguments and returns exactly one boolean. With the neutral gate enabled, it reads `CAAEnabled`; the registered default `0` returns false.
- [ ] **VERIFIED (R88ah, Mists 5.5.4.70631):** `IsEnabled()` returns false when the internal alert-state gate is off. The gate stays on by default, and tests do not assert it or map audio failures to it.
- [x] **VERIFIED (R88ah, Mists 5.5.4.70631):** `GetVisibilityInfo(spellID, visibilityType)` requires two non-nil arguments, accepts number-like strings, truncates fractions toward zero, and reduces the second value modulo 256 before accepting only values `0`, `1`, and `2`.
- [x] **VERIFIED (R88ah, Mists 5.5.4.70631):** with an active player, `GetVisibilityInfo` returns three booleans; a missing spell/type record returns `false, false, false`. Without an active player it returns zero values.
- [x] **VERIFIED (R88ah, Mists 5.5.4.70631):** usage, range, integer-overflow, and tainted secret-argument failures include the verified usage or diagnostic text. Tests do not assert caller-name prefixes or `%f` rendering, which depend on runtime call information and formatting.
- [x] **INFERRED (70631 evidence applied to the 70268 Mists cache):** the Mists registration is enabled because the cached declarations and visibility enum values match. Native behavior on 70268 was not verified.
- [ ] **INFERRED (Mists evidence applied to Era and Anniversary):** both profiles publish the same two functions. VERIFIED: their `Blizzard_CombatAudioAlertManager.lua` and `CombatAudioAlertDocumentation.lua` are byte-identical to Mists, their `SpellDocumentation.lua` declares `GetVisibilityInfo` with the same signature, and `AuraUtil.lua:272` and the manager (line 181) call the functions without a nil check at startup.

## How it works

- [C API boundary and Lua API](../lua-api.md)
- [Client-profile selection](../wiki/systems/client-profiles.md)

## Implementation inventory

- `crates/sim-system/src/c_api/mists_r88ah.rs` — Mists API registration and behavior.
- `crates/sim-base/src/lua_api/state/sim_state.rs` — alert-gate input with a neutral enabled default.
- `src/lua_api/state.rs` — initializes the alert-gate input.

## Tests asserting this spec

- `tests/mists_r88ah.rs` — original consumers on Mists, Era and Anniversary, CVar results, visibility rows, absent player/spell, conversions, and argument errors.

## Known gaps (current cycle)

- [ ] **UNKNOWN (R88ah):** how audio-manager failures change the internal alert-state gate. The simulator keeps the gate on by default and does not assert failure mapping.
- [ ] **INFERRED:** native behavior on Mists 5.5.4.70268; evidence covers 5.5.4.70631.

## Out of scope

- Reconstructing visibility rows or their symbolic field names. This API reads supplied visibility results.
- Mapping audio-device or audio-manager failures to the internal gate.
