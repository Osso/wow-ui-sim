# Script taint source

Each script entry stores the taint source that was current when it was installed. Dispatch runs the script under that source, not under the taint of the code whose call fires it.

## What it must do

- [ ] XML loading and `SetScript` store the current source beside the function; no source means secure. VERIFIED on Retail, PTR, Mists and Forever. INFERRED on Era, Anniversary and Wrath, as are all rules below on these clients.
- [ ] Dispatch hides the caller's taint, installs the stored source (also "none"), runs the script and restores the caller, also after an error (for a handler with closure taint see the next line). VERIFIED on Retail and Forever for OnLoad, OnShow, OnHide, OnUpdate, OnAttributeChanged, OnHyperlinkEnter/Leave, animation OnLoad/OnFinished and OnTooltipCleared; OnEvent uses another path with the same rule. OnEnter, OnLeave and OnSizeChanged load the stored source too: VERIFIED on Retail, PTR, Forever and Mists; that they start with it is INFERRED (answer 625: on Forever and PTR a native override can replace it for the hover scripts). UNKNOWN for AnimationGroup scripts except OnFinished and all types that requests 80 and 625 did not name; the simulator applies the same rule to them.
- [ ] The closure taint of a handler does not reach the next handler or the caller, also after an error: Lua clears the lock of the closure taint, then the client restores the caller. INFERRED from verified instructions on Retail; INFERRED on Mists, where only the gate of the restore was seen (VERIFIED there: a tainted closure does not run unlocked, request 89); UNKNOWN on PTR and Forever (request 81, follow-up). The simulator does this on every client.
- [ ] `Button:Click()` (PreClick, OnClick, PostClick), `EditBox:SetText()` (OnTextSet) and `Slider:SetValue()` (OnValueChanged) pass the source of a tainted caller to the scripts; a secure caller gets the stored source. VERIFIED instructions on Retail 12.1.5.70688, and on Mists 5.5.4.70631 for `Click` and `SetText` (request 81). `Click` on Forever: native UNKNOWN, because its click dispatcher does not use the common rule (request 82, update); the simulator uses the Retail rule. INFERRED for the rest.
- [ ] The source of a handler that one of these methods starts is the first that exists. Retail, PTR and Forever: the taint of the closure from its creation, the tag of the stored function value, the caller, the entry. Mists, Era, Anniversary and Wrath: the taint of the closure, the caller, then the tag of the value or the entry. `SetScript` tags the stored value, not the closure. INFERRED: the runtime rule follows from verified instructions on Retail and Mists only (request 81). `Click` on Forever: native UNKNOWN; the simulator uses the Retail rule.
- [ ] If addon A calls one of these methods and addon B installed an untagged function there, the function runs under B on Retail, PTR and Forever, and under A on Mists, Era, Anniversary and Wrath. INFERRED from the order above; for `Click` on Forever native UNKNOWN, simulator uses the Retail rule.
- [ ] A mouse click uses the stored source. VERIFIED on Retail and Mists (request 81). On Forever native UNKNOWN (request 82, update); the simulator uses the Retail rule. INFERRED on the other clients.
- [ ] `Enable`, `Disable` and `SetEnabled` of Button and EditBox, and `Play` and `Stop` of animations and animation groups, use the stored source. VERIFIED on Retail, and on Mists for Button (request 81). `EditBox:Insert()` uses it for OnChar; that this dispatch is synchronous is INFERRED.
- [ ] `CheckButton:SetChecked()` fires no script. VERIFIED on Retail and Mists (request 81).
- [ ] A template applies its data, scripts, children, layers and animation groups under one source: the source at its XML declaration, not the one of the `CreateFrame` caller. VERIFIED on Retail and Forever for the switch; the outcomes are INFERRED.
- [ ] Exception: if a tainted caller creates a frame from a secure template in combat lockdown, the template keeps the caller's source, unless it is declared in `<ScopedModifier allowUntaintedCreation="true">`. The state at creation decides, also for a later `Show()`. VERIFIED on Retail for the condition; request 80 reports the same rule on Forever. The outcomes are INFERRED, and the rule is INFERRED on the other clients.
- [ ] A frame in an addon's XML file is created under that addon, so its inline scripts are tainted. INFERRED.
- [ ] A tagged addon Lua closure runs under its own tag.
- [ ] An untagged Blizzard or C function that an addon installs with `SetScript` runs under that addon. The function object itself is not tagged. VERIFIED on Retail, PTR and Mists; INFERRED on the other clients, Forever included.
- [ ] `<OnClick function="GlobalName"/>` in an addon's XML file stores the function with the source of the load, as `SetScript` does. VERIFIED on Retail and Mists for the tag; that the source is the addon is INFERRED (request 85). UNKNOWN: whether the frame table gets a tag too.
- [ ] Removing a script removes its source.
- [ ] A handler that Lua calls itself, for example through `GetScript()`, is not a dispatch and keeps the caller's taint.
- [ ] After an ordinary call, `pcall` or `xpcall`, a secure caller keeps the source of the called add-on function to its own end; a caller with a tag gets its own source back. VERIFIED that native code restores no former source, INFERRED outcome (answer 625). Script dispatch, `securecall`, `secureexecuterange`, timers and other deliveries to a stored callback restore the caller.

## Implementation inventory

- `crates/sim-base/src/lua_api/script_helpers/script_taint.rs` — stored source for each frame, script and binding.
- `src/loader/stack_taint.rs` — `with_source` and `with_loader_source`: the switch around a template or an addon frame.
- `src/lua_api/globals/create_frame/template_chain.rs` — `template_source`.
- `src/lua_api/script_helpers.rs` — `set_script_binding` stores it; `run_script_entry` is the dispatch boundary; `run_script_entry_from` with `ScriptSource::CallerOrStored` is the exception for `Click`, `SetText` and `SetValue`. Both take the script values once and give them to the call; [Wrath](wrath-script-globals.md) also puts them in globals.

## Tests asserting this spec

- `tests/script_taint_source.rs` — addon callers, addon installers, errors and replacement.
- `tests/xml_templates/script_source.rs` — template children, animation groups and addon XML files.
- `src/lua_api/script_helpers/tests.rs` — storage and removal.
- `tests/hook_script.rs` — hooks; see [hook taint](hook-taint.md).

## Known gaps (current cycle)

- [ ] Mists and Forever: a nonzero dispatcher argument replaces the stored source. Its callers are UNKNOWN; not modeled.
- [ ] UNKNOWN: whether the forbidden-aspect gate reads the stored source or the closure tag. It keeps the closure tag.
- [ ] UNKNOWN: the source for `StatusBar:SetValue()` and for `SetSize()`. They use the stored source, as do `Slider:SetValueStep()`, `Slider:SetMinMaxValues()`, `EditBox:SetNumber()` and text set by C functions, which request 81 did not name.
- [ ] INFERRED: OnTextChanged takes the source that is current at its later flush.
- [ ] Not modeled: a `CLICK name:button` binding is stored but not run. The native click uses the stored source. VERIFIED on Retail and Mists (request 81). On Forever native UNKNOWN; the simulator keeps the Retail rule as its best guess.
- [ ] INFERRED: if an addon calls `MarkDirty()` on a layout frame and then shows a child, the simulator bridge stores no source for that OnUpdate; the client keeps the addon source.
- [ ] UNKNOWN: the source that an AnimationGroup passes to the dispatcher.
- [ ] UNKNOWN on Mists: `Slider:SetValue()`, `EditBox:Insert()`, animations and `SetSize()`. UNKNOWN on Forever: the source that `Click`, a mouse click and a `CLICK` binding pass. VERIFIED there: the mouse-up code takes a source from the input event, where Retail passes none; what writes it is UNKNOWN.
- [ ] The simulator keeps one source for the entry and the value tag. UNKNOWN: whether XML installation tags the value; if not, a tainted caller wins over an addon that installed a Blizzard function with XML on Retail.
