# Macro line callback

- [x] VERIFIED (W24, Retail 70688): `C_Macro.SetMacroExecuteLineCallback` accepts a function, replacing the previous callback. Nil and other non-functions raise `Usage: C_Macro.SetMacroExecuteLineCallback(callback)`. INFERRED: success returns no values.
- [x] VERIFIED: call with one line string before native dispatch. Discard results and callback errors; continue native dispatch. INFERRED: `C_Macro.RunMacroText` uses this path. `RunMacro` is UNKNOWN and unchanged.
- [x] VERIFIED (Retail UI): `Blizzard_ChatFrameBase/Shared/MacroExecutionManager.lua` captures and removes the setter, then installs its edit-box callback on `PLAYER_ENTERING_WORLD`. Keep it alive across collection until replacement.
- [x] Keep [Forever](forever-gaps33.md) behavior: nil clears, and the callback replaces native dispatch. No change to other profiles.

`tests/wowless_macro.rs` checks bare registration, line order, replacement, failure, and the original manager's private edit-box route.
