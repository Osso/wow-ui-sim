# Class-trial character state

The simulator models the `C_ClassTrial` character flag and logout deadline from host-supplied state. The deadline contract is INFERRED from the Retail timer consumer; native evidence is pending R88en.

## What it must do

### API surface
- [x] INFERRED (R88en pending): `C_ClassTrial.IsClassTrialCharacter()` returns the supplied class-trial flag.
- [x] INFERRED (R88en pending): `C_ClassTrial.GetClassTrialLogoutTimeSeconds()` returns the supplied deadline in the `GetTime()` clock domain.
- [x] Every client but Wrath has both functions. VERIFIED: Mists 5.5.4.70631 registers the namespace with these two members; Era 1.15.9.70576 has native member rows for both. INFERRED: the namespace binding on Era, and all of it on Anniversary.
- [x] `A_Admin.SetClassTrialState(isTrialCharacter, logoutDeadline)` supplies both API inputs for a simulation.

### Timer consumer
- [x] INFERRED (R88en pending): Retail's loaded `ClassTrialTimerDisplay` stays hidden when its supplied deadline is zero, shows formatted remaining time for a positive deadline, and updates as the simulation clock advances.

## How it works

- [C API boundary](../lua-api.md)
- [Manual simulation clock](manual-simulation-clock.md)

## Implementation inventory

- `src/c_api/c_class_trial.rs` — class-trial API functions and host setter.
- `crates/sim-base/src/lua_api/state/sim_state.rs` — per-environment class-trial input.
- `src/lua_api/globals/missing_surface.rs` — C API namespace registration.
- `src/lua_api/globals/admin.rs` — A_Admin setter registration.

## Tests asserting this spec

- `tests/c_class_trial.rs`
- `the_player_starts_as_a_regular_character` in `src/loader/tests/wow_api_globals/startup_globals.rs`
- `tests/blizzard_class_trial_loads.rs`

## Known gaps (current cycle)

- [ ] Confirm the native return semantics and deadline clock through R88en.
- [ ] Class-trial timer UI is not runtime-selected on WoW Forever; only its C API state surface is tested there.

## Out of scope

- Other class-trial dialog, store, and boost behavior. Their backing state is not part of this timer model.
