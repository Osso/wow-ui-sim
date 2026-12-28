# Forever input interface style

## Contract

- Forever exposes `C_InputInterfaceStyle.GetCurrentStyle()` and `Enum.InputDeviceInterfaceType` (`Mkb=0`, `Gamepad=1`).
- Style belongs to one simulator environment. The CVar `InputDeviceInterfaceStyle` (default 0) is the request; `GetCurrentStyle()` is what the client applied.
- The client applies the CVar at the start of the session and at each UI reload, after the old UI closes and before the new UI loads. No transition event is sent (VERIFIED).
- On the pre-world screens the next update applies it and sends `INPUT_DEVICE_INTERFACE_TRANSITION(newStyle, oldStyle)`, without a reload (VERIFIED).
- `SetCVar` with a value other than 0 or 1 is refused. The current CVar value again does nothing. The comparison is with the CVar, not with the applied style (VERIFIED).
- A changed value in the world requests a UI reload. For tainted code the client sends `ADDON_ACTION_BLOCKED(addonName, functionName)` in place of the request (VERIFIED). The function name is the Lua debug name plus `()`; a call without a name gives `UNKNOWN()` (INFERRED).
- The reload check with its report comes before the store and `CVAR_UPDATE`, so `GetCVar` in the report handler gives the old value (INFERRED). After a refused write the CVar is new, and a later reload applies it (VERIFIED).
- `A_Admin.SetUsingGamepad` is an ordinary, saved write of this CVar by a trusted caller.
- Forever `IsUsingGamepad()` returns whether that same current style is `Gamepad`. It changes before the transition callbacks run; neither `C_GamePad.IsEnabled()` capability nor per-frame gamepad enablement selects the current style.
- INFERRED: a UI reload clears the active binding contexts. `Blizzard_Gamepad/Core.lua` has no deactivation for a start in the Mkb style.
- Blizzard `InputUtil.lua` owns callback registration, initialization and transition dispatch. No C API callback methods are added.
- No host gamepad integration, new Admin API, native conformance or arbitrary input-style coercion is implied.

## Sources and proof

Authenticated Forever 1.60.1.69913 `InputInterfaceStyleDocumentation.lua`, `InputConstantsDocumentation.lua`, and `InputDocumentation.lua` specify the API, enum and event. `Mainline/InputUtil.lua` and shared `InputUtil.lua` are behavioral test consumers.

Clean-room answers 452 and 455 (Forever 70707, static analysis) give the rule above.

- `tests/wowforever_input_style.rs` — the write rule, the report, a later reload, the pre-world transition, the stock `InputUtil` callbacks and independent environments.
- `tests/forever_gamepad_checkbox.rs` — a click on the stock checkbox, the reload, its event order, the Gamepad layout and action bar, and the way back.
- `tests/cf2_gamepad_temp_cvars.rs` — the temporary CVars of `Blizzard_Gamepad` for each start style.

## Known gaps

- `MACRO_ACTION_BLOCKED` is not sent: a macro caller has no separate origin here.
- The client can also refuse the reload on some special maps. Not modelled.
- `C_UI.Reload` has the same check for tainted code. It is not modelled: the client accepts some scripts that a user action starts (INFERRED), and that rule is not known well enough.
- `SetTempCVar` and a reset of all CVars have no special rule. The value counts at the next reload.
