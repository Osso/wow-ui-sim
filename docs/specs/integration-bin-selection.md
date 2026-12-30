# Integration binary selection

`Cargo.toml` separates the simulator used by tests from opt-in utility binaries.
See the [source investigation](../wiki/investigations/compile-bin-lockwatch.md).

## What it must do

- [ ] `cargo test --test 'integration_*' --no-run` without `tools` must retain `wow-sim` and omit the other five production binaries.
- [ ] Existing integration and prefork cases, library tests, client profiles, and their runtime behavior must remain unchanged.
- [ ] `--features tools` must enable explicit utility builds; existing GUI requirements remain in force.
- [ ] Release aliases, native `--bin wow-cli` builds, and checked-in utility build scripts must enable `tools`, including release feature overrides.
- [ ] Docker must still build its headless `wow-sim`; full-suite must keep all existing execution stages without enabling unused tools.

## How it works

- [Source investigation and proof boundary](../wiki/investigations/compile-bin-lockwatch.md)
- [Native and full-suite workflow](../remote-builds.md)

## Folded test targets

For folded libtest targets, use `--test 'integration_*' -- --exact MODULE::CASE` in place of `--test TARGET -- --exact CASE`. `MODULE` has the old target name except for `classic_r20_health`, which maps to `classic_startup_b`. Preserve the original client feature gates. The two Forever modules from `patch-tests/` must be available without `optional-tests`. See the [target list and measurements](../wiki/investigations/compile-bin-lockwatch.md#aggregate-test-targets).

## Retail screen-clamp q3

`autotests = false` disables Cargo's implicit test targets, not the
module lists of the [integration targets](../remote-builds.md#integration-test-targets).
One of them holds `tests/screen_clamp_q3.rs`. The optional-module
list enables it only with `optional-tests`; the source also requires
`client-retail`. Its eight ordinary tests run in that integration binary.
The `prefork_full_ui_case!` marker separately registers the single original
GameTooltip case for `prefork_full_ui`; it is not a libtest case. Do not add
a second standalone target for the same source file.

On Linux, enable `client-retail` and `optional-tests` and check the lists
before interpreting GREEN or RED. Expect eight matches under the integration targets
and one under `prefork_full_ui`:

```sh
cargo test --no-default-features --features sound,gui,casc,client-retail,optional-tests --test 'integration_*' -- screen_clamp_q3:: --list
cargo test --no-default-features --features sound,gui,casc,client-retail,prefork-full-ui,optional-tests --test prefork_full_ui -- --list screen_clamp_q3::
```

## Implementation inventory

- Root `Cargo.toml`: `wow-cli`, `bench_talents`, and `panel-visual-metrics` `tools` gates; dependency-free `tools` feature.
- `crates/sim-gui/Cargo.toml`: `bench_spellbook` and `bench_steady_state` `gui`/`tools` gates; the un-gated `wow-sim` binary target.
- `xtask/src/main.rs`: utility admission for both release binaries.
- `scripts/build-host.py`: utility admission for native `wow-cli` selection.
- `scripts/setup-blizzard-ui.{sh,ps1}`, `scripts/test-retail-casc-isolation.py`, and Mists utility build scripts: explicit utility admission.

## Tests asserting this spec

- `scripts/tests/test_build_host.py`: plain CLI build and explicit build/check feature propagation; not executed in this static-only change.
- Existing `tests/` CLI consumers retain `wow-sim`; no cases are removed or ignored.
- Deferred slot acceptance: Cargo JSON production artifact selection and explicit release/Docker/full-suite feature-set builds. No fresh build proof yet.

## Known gaps (current cycle)

- [ ] Execute the handoff slot recipe; measure `CPUUsageNSec`, not wall time.
- [ ] Run build-host regression tests and build/check acceptance after static delivery.

## Out of scope

Moving or disabling CLI-dependent tests, changing dependency/compiler profiles, and claiming CPU savings without a controlled measurement.
