# Mists supplied transmog availability

Mists `C_TransmogOutfitInfo.IsTransmogEnabled()` reads an environment-local boolean whose stock value is true. VERIFIED for Mists 5.5.4.70631 (cleanroom answer 165): the client returns game rule 109 (`TransmogEnabled`) AND the setting `transmogEnableSystem` (default true); without the rule the result is false. The value that the live server sends is UNKNOWN. The stock value means that the simulated server sends rule 109 as enabled (INFERRED). The rule and the setting are not modeled yet. [Implementation and evidence](../wiki/systems/mists-transmog-enabled.md) describe the boundary.

## What it must do

- [x] Publish on Mists through `client_profile::ACTIVE`. The [shared Retail/PTR contract](transmog-availability.md) now uses the same supplied observation and registrar.
- [x] Initialize the Mists input to `Some(true)`, so that the settings registered after `InterfaceOverrides.lua:4` exist at start; supplied `Some(true)` and `Some(false)` return exactly one corresponding boolean.
- [x] Raise `C_TransmogOutfitInfo.IsTransmogEnabled: transmog availability has not been supplied` for `None`.
- [x] The original selected Mists `InterfaceOverrides.AdjustDisplaySettings` omits helm/cloak controls for true and creates both boolean proxy checkboxes for false.
- [x] Preserve independent environments, transitions and unset recovery through that original caller.

## How it works

- [Supplied input and consumer boundary](../wiki/systems/mists-transmog-enabled.md)

## Implementation inventory

- `src/c_api/transmog_availability.rs`: shared supplied availability model, ACTIVE gate and query.
- `src/c_api/registration.rs`: registers the query without ungating the modern outfit module.
- `crates/sim-base/src/lua_api/state/sim_state.rs` and `state.rs`: per-environment model storage and construction.
- `tests/mists_transmog_enabled.rs`: original selected consumer and real Settings controls.
- `tests/classic_settings_registration.rs`: the settings after the query exist after a real start.

## Tests asserting this spec

`tests/mists_transmog_enabled.rs`: enabled-first and disabled-first selectors each observe both branches, transitions, independent environments and named unset recovery. Both exact producer-free RED cases reach the missing original query at `InterfaceOverrides.lua:4`. Both exact GREEN cases pass both real-control branches, transitions, environment isolation, one-result boolean arity and named unset recovery.

## Known gaps (current cycle)

- [x] Observe producer-subtracted RED and producer GREEN; bound Mists stock remains 6 keys/12 occurrences without any raw-key/count change, and all seven full-feature all-target checks have zero warnings.

## Out of scope

Retail/PTR use the [shared supplied-state contract](transmog-availability.md), without a stock value. Forever's selected Camelot spellbook query remains a separate missing producer. No entitlement policy, account state, persistence, inferred events or verified native default is supplied. Later display-settings branches are not accepted by this bounded query proof.
