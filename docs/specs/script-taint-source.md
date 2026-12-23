# Script taint source

Each script entry stores the taint source that was current when it was installed. Dispatch runs the script under that source, not under the taint of the code whose call fires it.

## What it must do

- [ ] XML loading and `SetScript` store the current source beside the function; no source means secure. VERIFIED on Retail, PTR and Mists, and for XML on Forever. INFERRED: `SetScript` on Forever, and all rules on Era, Anniversary and Wrath.
- [ ] Dispatch hides the caller's taint, installs the stored source (also "none"), runs the script and restores the caller, also after an error. VERIFIED on Retail for OnLoad, OnShow, OnHide, OnUpdate, OnAttributeChanged, OnHyperlinkEnter/Leave, animation OnLoad/OnFinished and OnTooltipCleared; OnEvent uses another path with the same rule. UNKNOWN for OnEnter/OnLeave, OnSizeChanged, AnimationGroup scripts and all types that request 80 did not name; the simulator applies the same rule to them.
- [ ] `Button:Click()` (PreClick, OnClick, PostClick), `EditBox:SetText()` (OnTextSet) and `Slider:SetValue()` (OnValueChanged) pass the source of a tainted caller to the scripts; a secure caller gets the stored source. A tag on the handler function replaces both. VERIFIED on Retail 12.1.5.70688 (request 81); INFERRED on the other clients.
- [ ] A mouse click and a `CLICK name:button` binding use the stored source. VERIFIED on Retail (request 81).
- [ ] `Enable`, `Disable` and `SetEnabled` of Button and EditBox, and `Play` and `Stop` of animations and animation groups, use the stored source. VERIFIED on Retail (request 81). `EditBox:Insert()` uses it for OnChar; that this dispatch is synchronous is INFERRED.
- [ ] `CheckButton:SetChecked()` fires no script. VERIFIED on Retail (request 81).
- [ ] A template applies its data, scripts, children, layers and animation groups under one source: the source at its XML declaration, not the one of the `CreateFrame` caller. VERIFIED on Retail and Forever for the switch; the outcomes are INFERRED.
- [ ] Exception: if a tainted caller creates a frame from a secure template in combat lockdown, the template keeps the caller's source, unless it is declared in `<ScopedModifier allowUntaintedCreation="true">`. The state at creation decides, also for a later `Show()`. VERIFIED on Retail for the condition; the outcomes are INFERRED, and the rule is INFERRED on the other clients.
- [ ] A frame in an addon's XML file is created under that addon, so its inline scripts are tainted. INFERRED.
- [ ] A tagged addon Lua closure runs under its own tag.
- [ ] An untagged Blizzard or C function that an addon installs with `SetScript` runs under that addon. The function object itself is not tagged.
- [ ] Removing a script removes its source.
- [ ] A handler that Lua calls itself, for example through `GetScript()`, is not a dispatch and keeps the caller's taint.

## Implementation inventory

- `src/lua_api/script_helpers/script_taint.rs` — stored source for each frame, script and binding.
- `src/loader/stack_taint.rs` — `with_source` and `with_loader_source`: the switch around a template or an addon frame.
- `src/lua_api/globals/create_frame/template_chain.rs` — `template_source`.
- `src/lua_api/script_helpers.rs` — `set_script_binding` stores it; `run_script_entry` is the dispatch boundary; `run_script_entry_from` with `ScriptSource::CallerOrStored` is the exception for `Click`, `SetText` and `SetValue`.

## Tests asserting this spec

- `tests/script_taint_source.rs` — addon callers, addon installers, errors and replacement.
- `tests/xml_templates/script_source.rs` — template children, animation groups and addon XML files.
- `src/lua_api/script_helpers/tests.rs` — storage and removal.
- `tests/hook_script.rs` — hooks; see [hook taint](hook-taint.md).

## Known gaps (current cycle)

- [ ] Mists: a nonzero dispatcher argument replaces the stored source. Its callers are UNKNOWN; not modeled.
- [ ] UNKNOWN: whether the forbidden-aspect gate reads the stored source or the closure tag. It keeps the closure tag.
- [ ] UNKNOWN: the source for `StatusBar:SetValue()` and for `SetSize()`. They use the stored source, as do `Slider:SetMinMaxValues()`, `EditBox:SetNumber()` and text set by C functions, which request 81 did not name.
- [ ] INFERRED: OnTextChanged takes the source that is current at its later flush.
