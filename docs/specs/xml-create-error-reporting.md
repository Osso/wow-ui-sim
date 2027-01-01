# XML frame creation errors

An error in a script that runs during the creation of a frame (OnLoad, OnShow) goes to the error handler, and the creation goes on. This is equal for `CreateFrame` from Lua and for XML frames, and for the frame itself and its template children. An error of the creation itself stops it, and the loader reports it as an addon load warning. Source: request 410 (Retail, PTR, Forever and Mists).

## What it must do

- [ ] Frame scripts run in a protected call with the error handler of the client. VERIFIED. The OnLoad and OnShow of a template child are such scripts (INFERRED), so an error in one of them does not stop `CreateFrame`: the frame is returned, the later children and templates are applied, and the other scripts run.
- [ ] The handler gets the message once. The simulator collects it once in `lua-errors`, with or without a handler. It is no addon load warning.
- [ ] An error of the creation that comes from no script is reported in addon load warnings with its original error, even when the partially created frame has parentKey and parentArray links.
- [ ] A partially created frame does not turn an unsuccessful XML load into healthy loading. An addon whose scripts failed during its load is also not healthy: its error is collected under its name.
- [ ] XML creation failures enter the canonical Lua error collector once as well as addon warnings, so `lua-errors` cannot report clean solely because the exception escaped a Rust creation path. Non-Lua warning categories are unchanged.

## How it works

- [Addon loading pipeline](../addon-loading-pipeline.md)

## Implementation inventory

- `src/lua_api/globals/create_frame/template_chain/runtime.rs`: `fire_frame_on_load` and `fire_frame_on_show`, the scripts of a frame that `CreateFrame` makes.
- `crates/sim-loading/src/loader/precompiled.rs`: the same scripts of an XML frame.
- `src/loader/xml_frame/setup.rs`: executes XML frame creation and propagates failures.
- `src/loader/xml_file.rs`: passes XML failures to addon loading.
- `src/loader/addon.rs`: exposes XML load failures as warnings.

## Tests asserting this spec

- `tests/xml_create_error_reporting.rs`: loads a real temporary addon whose nested template OnLoad fails under parentKey and parentArray; requires both links, no load warning and exactly one matching canonical Lua error.
- `tests/template_on_load_errors.rs`: `CreateFrame` with a failing OnLoad and OnShow of a child, with and without a handler.
- `tests/recursive_template.rs`: the templates are no longer in use after such an error.

## Known gaps (current cycle)

- [ ] UNKNOWN (request 238): whether the native postcall script still runs after an error in the normal script of the same event. The simulator runs it. Functions that HookScript or `inherit` joined to one script are one call: an error in the first stops the second.
- [ ] The handler gets a stack text after the message. The client adds none (VERIFIED, request 410).

- [ ] Fix the collected unchanged Datamine `MovieFrame:EnableSubtitles` failure; collection exposes it but does not make startup healthy.

## Out of scope

- Repairing the failed nested template, rolling back partially created widgets, modifying addon/vendor files, or treating this diagnostics fix as a successful Datamine interaction.
