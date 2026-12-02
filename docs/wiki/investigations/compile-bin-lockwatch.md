# Compile bin selection and lockfile watches

Rebased and source-inspected on 2026-10-25 against `b2ca0becd60a3e3630da8d74133ac1851bab212f`.
This change is static-only; compilation and CPU-time savings are unverified.

## Integration binaries

The manifest declares four bins and auto-discovers `bench_talents` and
`panel-visual-metrics`. Test executable consumers use only `wow-sim`.
Self-executing tests use their own test executable; Mists script guards create
fake metrics executables rather than requiring the production metrics bin.

The dependency-free opt-in `tools` feature gates all five unused binaries.
The two existing GUI-gated benches retain their GUI requirement. The formerly
auto-discovered targets now have explicit declarations so the gate applies.
`wow-sim`, integration selection, and all full-suite stages stay unchanged.
Release aliases always enable `tools`, including with custom release features;
the native build helper adds it only for non-test `wow-cli` selection.
Checked-in utility build scripts enable it explicitly. Direct Cargo utility
commands now need `--features tools`; default `cargo build` no longer builds
utilities. Docker still requests only headless `wow-sim`. `deploy.sh` only
installs the full-suite Python controller and does not compile simulator bins.

## Aggregate test targets

The generated integration harness already includes `c_autocomplete`, `classic_guild_roster_selection`, `classic_r10r14`, `classic_startup_b` (standalone name `classic_r20_health`), `encoding_util_binary`, `fast_handler_late_bind`, `forever_action_range`, `frame_edit_mode_methods`, `recruit_a_friend_cooldown`, `scoped_modifier_addon_smoke`, and `should_know_unit_health`. Separate Cargo targets compiled them again. `integration.rs` now also includes `forever_runtime_contracts` and `patch_1_60_1_source_model` under `client-wowforever`. Test bodies are unchanged. Keep `runtime_persistence_paths` separate: its subprocesses select unqualified names with `--exact`.

VERIFIED (Linux, base `159877ef63`, `-j1`, slot 0): after a one-line library edit, median `cargo test --lib --tests --no-run` wall / worker CPU seconds changed from **90.0 / 102.31 to 62.0 / 87.50** on Retail (3 samples per arm), and from **85.0 / 117.71 to 79.5 / 91.97** on Forever (6 per arm). Forever blocks moved in opposite directions: wall medians **58.2 → 86** and **106 → 70**. These shared-host measurements are not a stable percentage prediction. The prior focused-loop slowdown did not reproduce consistently in a dynamic/static/dynamic comparison. No dependency features were removed. Raw samples: private `handoff/dots/build-speed-2/`.

## Lockfile after the data-crate merge

Master already includes Cargo normalization in `91a4e437e`. Two offline
`/usr/bin/cargo metadata --format-version 1` runs with Cargo 1.99.0 leave the
lock bytes unchanged. All 781 sorted complete package records and non-package
fields match the new master exactly, including `sim-data` and `sim-data-profile`.
The stale 779-package lock commit is dropped; no additional normalization or
lock-related CPU saving is claimed. The compiler identity watch remains intact.

Current utility commands include `--features tools`; historical commands remain
unchanged with a [replay note](../../../README.md#utility-binary-builds).

## Sources

- [Build contract](../../specs/integration-bin-selection.md)
- [Compiler cache identity contract](../../specs/compiler-bytecode-cache.md)
- [Runner policy](../../remote-builds.md)
- `Cargo.toml`, `tests/`, `xtask/src/main.rs`, `scripts/build-host.py`, `Dockerfile`, `deploy.sh`, `tools/full_suite.py`

## See Also

- [[bytecode-cache-growth]] — resolved compiler identity is part of persistent bytecode compatibility.
