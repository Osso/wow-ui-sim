# Lua error reporting

The `lua-errors` command in `src/lua_errors.rs` reports uncaught failures collected while loading addons and dispatching startup scripts. Its process result must reflect the JSON error report, not merely successful execution of the loader.

## What it must do

- [x] Return exit status 1 and nonempty JSON for addon chunk execution, Lua syntax, script/event, nested `C_AddOns.LoadAddOn`, and uncaught `--exec-lua` failures.
- [x] Include messages and positive occurrence counts in JSON, retaining source context where supplied by the runtime.
- [x] With `--screen login`, `character-select` or `character-create`, show the asked screen as `screenshot` and `dump-tree` do (the photosensitivity warning is closed), so that its `OnShow` code runs.
- [x] Report an error when the frame of the asked screen is not visible after startup, or when the client has no such screen. An empty list thus proves that the screen was shown.
- [x] Return exit status 0 and `[]` for clean startup; errors caught and handled with `pcall` must not be reported as uncaught failures.
- [ ] `ProcessExceptionClient(description, summary, luaFramesToSkip)` takes two texts and an unsigned number, returns no value and fires no event (VERIFIED on Retail, Forever and Mists, clean-room answer 549; INFERRED on PTR, Era and Anniversary; not on Wrath). A bad argument gives its usage text. The stock error handler calls it for each error; the simulator keeps the last report for the host and sends nothing. `tests/debug_api.rs` checks it.
- [ ] The `seterrorhandler` function gets the error message alone, without our traceback and without the `[handler] frame=... addon=...` context (VERIFIED for script errors, clean-room answer 408: the client wrapper passes only the error). The records, stderr and the JSON keep both. A traceback that is already in the text of a Rust caller stays in the message.
- [ ] VERIFIED (answer 410, Retail, PTR, Forever and Mists): the handler gets one string for each error value, on every path. A boolean, table or `nil` gives `UNKNOWN ERROR`. A number without a position gives `UNKNOWN ERROR` on Retail, PTR and Forever, and its text on Mists; INFERRED: the text also on Wrath, Era and Anniversary. The record names the type of a hidden value.
- [ ] VERIFIED (answer 410): in a message with `*:`, the name of the object replaces the `*`. The object is the first local of the raising function, if the source name of this function starts with `*` or if it was called as a method.
- KNOWN GAP: the client reports a compile error of a SavedVariables file to the handler as `Error loading NAME: message` (VERIFIED on Retail). Here it is only a load warning.
- KNOWN GAP: Rust callers that report the text of `call_function_state` themselves give the engine text of a table, boolean or number error, and no object name. File load and inline XML scripts convert the value.
- [ ] The error of an addon file or of an inline XML script is reported before the unwind, so the `debugstack` of the handler and the traceback of the record show the failing function. The headline of the record is the engine text of the error. The report of an addon file gets a new time limit, as for a frame script (INFERRED); the next file loads.
- KNOWN GAP: Rust calls of Lua functions that use `call_function_state` are reported after the unwind, so the `debugstack` of the handler does not show the failing function.
- [x] Collect an uncaught `--exec-lua` error through the normal error sink before printing JSON, including when the configured Lua error handler is a no-op.

### Attribute callback recovery

- [x] Report a failing `OnAttributeChanged` callback without corrupting its active caller, captured locals, or subsequent attribute callbacks, for both registered scripts and direct frame methods. Attribute dispatch retains its existing secure-delegate taint boundary.

### Addon load summary

- [x] `Failed during loading` counts the unique union of failed addon load transactions and addons attributed uncaught Lua errors during the loading batch, including nested loads and `ADDON_LOADED` callbacks.
- [x] `Load failures` counts failed load transactions separately; `Loaded with Lua errors during loading` counts attributed addons whose runtime loaded state is true. An addon present in both failure sources is counted once in `Failed during loading`.
- [x] Preserve runtime loaded flags and the existing `Loaded` transaction count. Nested loaded addons can contribute Lua failures without being separate top-level load transactions.

The loading summary is explicitly labeled `before startup events`; its counts cover only records added during the loading batch, not later `PLAYER_LOGIN`, update ticks, or `--exec-lua` failures.

### Final observed Lua error summary

- [x] Always print a final summary to stderr after startup events, update ticks, and optional `--exec-lua` plus its follow-up ticks.
- [x] Report `CLEAN` or `FAILED`, unique JSON error count, and total JSON occurrence count without changing JSON stdout or exit status.
- [x] Count existing attributed owner names and their occurrences separately from unattributed occurrences. Synthetic owners such as `__BuiltIn` remain owners, not third-party addons; do not infer ownership from the last loaded addon.
- [x] Keep loading-transaction outcomes separate from final observed Lua errors; this does not redefine load accounting.

## How it works

- [Event dispatch](../event-system.md)
- [Addon loading](../addon-loading-pipeline.md)

## Implementation inventory

- `src/lua_errors.rs` — startup execution, post-startup probe error reporting, final stderr summary, JSON generation, and clean/error result.
- `src/bin/wow_sim/main.rs` — maps the clean/error result to process status.
- `src/bin/wow_sim/addon_loading.rs` — unique-addon failure accounting and distinct summary labels.
- `src/lua_api/script_helpers.rs` — canonical error sink, protected-call recovery and Lua error handler invocation.
- `crates/sim-frames/src/lua_api/frame/methods/text_attribute_event/attributes.rs` — protected attribute callback dispatch.

## Tests asserting this spec

- `tests/protected_attribute_enforcement.rs` — failing registered/direct attribute callbacks preserve caller values and later callbacks while recording the original error.

- `tests/lua_error_cli.rs` — four bounded process invocations using the Cargo-built simulator: combined addon failures, clean addon with handled exceptions, uncaught exec failure, and loading-success followed by event/startup-update/exec-update errors. Final-summary assertions cover clean/error status, counts, explicit owners, and unattributed errors. The deferred fixture installs its own no-op error handler to isolate canonical failures from secondary Blizzard error-UI messages. Temporary first-priority fixtures disable merged external addon names without changing installed addons; existing load markers remain intact.

- `src/bin/wow_sim/addon_loading/tests.rs` — actual scan/load fixture with file errors, repeated event errors, a nested LoD error, and a missing dependency; asserts loaded state and exact summary output.

## Known gaps (current cycle)

- Targeted coverage is four CLI process cases plus one load-summary case: three unchanged CLI cases and the load-summary case pass in `/tmp/pi-lua-summary-chronology-green.*`; the corrected post-load case passes in `/tmp/pi-lua-summary-chronology-postload-green.*` at `9500ac1bf`. The combined run itself was not all-green: its post-load test initially mistook the display-only `__BuiltIn` label for recorded ownership. Reporting continues to use canonical metadata, leaving that exec-created frame unattributed. Valid RED `/tmp/pi-lua-summary-chronology-postload-red.*` collects three errors and exits 1 but lacks the final summary.
- Actual user-addon/SavedVariables startup at `9500ac1bf` returns `[]`, exit 0 and final `CLEAN` with zero unique and zero occurrences (`/tmp/pi-accepted-final-startup.*`). It records three loader warnings, so this is not a zero-warning claim. Final bounded verification passed `cargo fmt --check`, default `cargo check`, 63 focused default integration tests, two library tests, and 26 PTR integration tests with one existing ignored snapshot helper (`/tmp/pi-final-addon-verification.md`). This does not claim a whole-project suite or PTR personal-addon acceptance.

## Out of scope

Changing vendor/addon error handlers, suppressing reported exceptions, or modifying API compatibility to make reporting tests pass. Existing secondary messages emitted by Blizzard's error UI remain visible; this slice does not redefine their deduplication.
