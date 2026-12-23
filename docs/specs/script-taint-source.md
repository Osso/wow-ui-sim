# Script taint source

Each script entry stores the taint source that was current when it was installed. Dispatch runs the script under that source, not under the taint of the code whose call fires it.

## What it must do

- [ ] XML loading and `SetScript` store the current source beside the function; no source means secure. VERIFIED on Retail, PTR and Mists, and for XML on Forever. INFERRED: `SetScript` on Forever, and all rules on Era, Anniversary and Wrath.
- [ ] Dispatch hides the caller's taint, installs the stored source (also "none"), runs the script and restores the caller, also after an error. VERIFIED on Retail for OnLoad, OnShow, OnHide, OnUpdate, OnAttributeChanged, OnHyperlinkEnter/Leave, animation OnLoad/OnFinished and OnTooltipCleared; OnEvent uses another path with the same rule. INFERRED for all other scripts.
- [ ] A tagged addon Lua closure runs under its own tag.
- [ ] An untagged Blizzard or C function that an addon installs with `SetScript` runs under that addon. The function object itself is not tagged.
- [ ] Removing a script removes its source.
- [ ] A handler that Lua calls itself, for example through `GetScript()`, is not a dispatch and keeps the caller's taint.

## Implementation inventory

- `src/lua_api/script_helpers/script_taint.rs` — stored source for each frame, script and binding.
- `src/lua_api/script_helpers.rs` — `set_script_binding` stores it; `run_script_entry` is the single dispatch boundary.

## Tests asserting this spec

- `tests/script_taint_source.rs` — addon callers, addon installers, errors and replacement.
- `src/lua_api/script_helpers/tests.rs` — storage and removal.
- `tests/hook_script.rs` — hooks; see [hook taint](hook-taint.md).

## Known gaps (current cycle)

- [ ] Mists: a nonzero dispatcher argument replaces the stored source. Its callers are UNKNOWN; not modeled.
- [ ] UNKNOWN: whether the forbidden-aspect gate reads the stored source or the closure tag. It keeps the closure tag.
