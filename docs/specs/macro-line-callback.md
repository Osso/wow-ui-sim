# Macro line callback

- [x] VERIFIED (W24, Retail 70688): `C_Macro.SetMacroExecuteLineCallback` accepts a function, replacing the previous callback. Nil and other non-functions raise `Usage: C_Macro.SetMacroExecuteLineCallback(callback)`. INFERRED: success returns no values.
- [x] VERIFIED (W27 supersedes W24): line dispatch calls the installed function once with one line string. Skip empty lines and lines starting with `#` or `-`. Discard errors and continue with the next line. Do not replay the command in Rust.
- [x] INFERRED: `C_Macro.RunMacroText` uses this path. `RunMacro`, callback result semantics and the no-callback path are UNKNOWN and unchanged.
- [x] VERIFIED (Retail UI): `Blizzard_ChatFrameBase/Shared/MacroExecutionManager.lua` captures and removes the setter, then installs its edit-box callback on `PLAYER_ENTERING_WORLD`. Keep it alive across collection until replacement.
- [x] Keep [Forever](forever-gaps33.md) behavior: nil clears, and the callback replaces native dispatch. No change to PTR, Mists, Era and Anniversary.

## Wrath

- [ ] The client sends `EXECUTE_CHAT_LINE(line)` once for each macro line. VERIFIED consumer: `MacroEditBox` in `FrameXML/ChatFrame.lua:2467-2480`, which runs the slash command. The simulator has no Wrath command model of its own.
- [ ] INFERRED from the Retail rule: an empty line and a line that starts with `#` or `-` send no event.
- [ ] VERIFIED from `ChatFrame.lua:4105`: an unknown command in a macro shows no help text, because `MacroEditBox` has no chat frame. The same command in `ChatFrame1EditBox` shows it. Neither gives a Lua error.
- Known gap: `RunMacro` records the running macro but does not run its body.

Tests: `tests/wrath_macro_commands.rs` with the original button, chat code and slash commands.

## Retail and Forever tests

`tests/wowless_macro.rs` checks bare registration, line order, replacement, failure, and the original manager's private edit-box route. Retail full-UI cases also check the original `/equipset`, `/outfit` (direct and restricted helper) and `/tm` (conditional and only-if-unmarked) routes. A single command produces one effect. Keep the existing no-callback tests separate.
