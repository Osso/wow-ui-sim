# Addon test command

`wow-sim run-tests ADDON` runs an addon's Lua test files. The GitHub Action runs the same command in the simulator image. See the [CLI reference](../wiki/reference/cli-commands.md#run-tests-addon).

## What it must do

- [ ] Pass with exit status 0 when the tested addon loads without Lua errors and its tests pass.
- [ ] Fail with exit status 1 when a test fails.
- [ ] Fail with exit status 1 on a Lua error during loading that comes from the tested addon, including its bundled libraries. Run the tests and name the addon in a separate loading failure line even if all tests pass.
- [ ] Print loading errors from other addons and Blizzard UI without changing the test command's exit status for those errors alone.

## How it works

- [Addon loading pipeline](../addon-loading-pipeline.md)
- [CLI reference](../wiki/reference/cli-commands.md#run-tests-addon)

## Implementation inventory

- `crates/sim-gui/src/bin/wow_sim/main.rs` — selects loading errors by source addon before headless startup callbacks run.
- `src/addon_tests.rs` — runs the tests and reports the outcome.
- `action.yml` — runs the same command and propagates its exit status.

## Tests asserting this spec

- `tests/cli/run_tests.rs` — checks the real command's diagnostics and exit status for test failures, clean runs, and loading errors in the target and unrelated addons.
