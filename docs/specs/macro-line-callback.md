# Macro line callback

- [x] VERIFIED (W24, Retail 70688): `C_Macro.SetMacroExecuteLineCallback` accepts a function, replacing the previous callback. Nil and other non-functions raise `Usage: C_Macro.SetMacroExecuteLineCallback(callback)`. INFERRED: success returns no values.
- [x] VERIFIED (W27 supersedes W24): line dispatch calls the installed function once with one line string. Skip empty lines and lines starting with `#` or `-`. Discard errors and continue with the next line. Do not replay the command in Rust.
- [x] INFERRED: `C_Macro.RunMacroText` uses this path. Callback result semantics and the no-callback path are UNKNOWN and unchanged.
- [x] VERIFIED (Retail UI): `Blizzard_ChatFrameBase/Shared/MacroExecutionManager.lua` captures and removes the setter, then installs its edit-box callback on `PLAYER_ENTERING_WORLD`. Keep it alive across collection until replacement.
- [x] Keep [Forever](forever-gaps33.md) behavior: nil clears, and the callback replaces native dispatch. No change to PTR, Mists, Era and Anniversary.

## Stored macros, all clients

- [ ] `RunMacro(index or name)` runs the stored body with the same executor as `RunMacroText` (WM47, VERIFIED on Retail; INFERRED on the other clients). Vendor caller: the `macro` attribute of a secure button.
- [ ] A tainted caller is refused before the first line: see [protected calls](protected-globals.md). Thus the body starts without taint (INFERRED).
- [ ] A macro on an action slot runs its body on each client (INFERRED from the Retail rule R88h234).
- [ ] `RunMacro` converts text to a number first: `"3"` is slot 3, never a macro with the name `3`. A number without a macro is not tried as a name. Names ignore ASCII case. A miss gives no result and no event. VERIFIED (clean room answer 113) on Mists and Retail, INFERRED on the other clients. INFERRED: `EditMacro` and `DeleteMacro` use the same lookup. `GetMacroIndexByName` keeps the exact name; its native rule is UNKNOWN.
- [ ] While a macro is active, `RunMacro` and `RunMacroText` return early for each macro, and the active macro continues. There is no recursion and no depth limit. VERIFIED on Mists and Retail, INFERRED on the other clients and for a macro on an action slot.
- [ ] `StopMacro` clears the active macro and its button. The macro ends before its next line; the current line continues. VERIFIED on Mists and Retail.
- [ ] After `StopMacro`, the same line can start a macro, because the native guard tests the active macro. INFERRED: an elapsed-time check ends such a chain. Here one limit of 200 ms (19 s during startup, as for addon scripts) covers the outermost macro and all macros that its lines start. After the limit: `script ran too long`, and no later line runs.
- [ ] CR and LF divide the lines. Empty lines are skipped. A line error goes to the error handler (INFERRED) and does not stop the later lines (INFERRED). The Retail line callback discards its errors, see above.
- [ ] `[button:N]` and `[btn:N]` match the click button or the button that `RunMacro`, `RunMacroText` or `UseAction` received; `LeftButton` is the default without both. `2` in the condition is `RightButton`; the text `2` as an argument is not converted. VERIFIED on Mists and Retail for the macro functions; INFERRED for `UseAction`, `nobutton` and button names in the condition.
- Known gap: Mists, Era, Anniversary and PTR have no `C_Macro.SetMacroExecuteLineCallback` on this branch. There, a macro runs only the few commands of the simulator (`/target`, `/focus`, `/cast`), not `/click` or `/stopmacro`, and a condition in these commands reaches the function as plain text. `111ff1ab07` adds the setter on Mists, Era and Anniversary.
- Known gap: Forever sends lines with `#` and `-` to its callback. The native rule there is UNKNOWN.
- The native `RunScript` gives its chunk its own source (WM47, VERIFIED on Retail). Here the chunk of a secure caller stays secure: see [RunScript](run-script.md). The rules above do not depend on it.

Tests: `tests/spell_macro_verbs.rs` (module `active_macro`), `tests/wrath_macro_commands.rs`.

## Wrath

- [ ] The client sends `EXECUTE_CHAT_LINE(line)` once for each macro line. VERIFIED consumer: `MacroEditBox` in `FrameXML/ChatFrame.lua:2467-2480`, which runs the slash command. The simulator has no Wrath command model of its own.
- [ ] INFERRED from the Retail rule: an empty line and a line that starts with `#` or `-` send no event.
- [ ] VERIFIED from `ChatFrame.lua:4105`: an unknown command in a macro shows no help text, because `MacroEditBox` has no chat frame. The same command in `ChatFrame1EditBox` shows it. Neither gives a Lua error.

Tests: `tests/wrath_macro_commands.rs` with the original button, chat code and slash commands.

## Retail and Forever tests

`tests/wowless_macro.rs` checks bare registration, line order, replacement, failure, and the original manager's private edit-box route. Retail full-UI cases also check the original `/equipset`, `/outfit` (direct and restricted helper) and `/tm` (conditional and only-if-unmarked) routes. A single command produces one effect. Keep the existing no-callback tests separate.
