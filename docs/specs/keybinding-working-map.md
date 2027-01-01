# Working keybindings

The original Settings panel displays the working keys. `Blizzard_Settings_Shared/Blizzard_Keybindings.lua:100–140,424–442` reads the old keys and conflict mapping; `Blizzard_SettingsPanel.lua:153–154,975–976` renews the rows on `UPDATE_BINDINGS`. `KeyBindingsDocumentation.lua:175–178,205–215` declares the synchronous event and binding sets for Forever 70707 and Retail 70783.

## What it must do

- [ ] Simulator defaults, configured keys, and explicit unbinding must agree across the row, action lookup, key lookup, and dispatch for ordinary bindings.
- [ ] Rebinding a key in Settings updates both affected rows. **INFERRED** notification policy (R88h141): publish `UPDATE_BINDINGS` after storing an accepted edit, including explicit unbinding.
- [ ] `LoadBindings(Enum.BindingSet.Default)` restores the simulator working defaults and renews Settings rows. The defaults are not a claim about the native default key map.

- [ ] Retail, PTR and Forever publish `C_KeyBindings.GetTurnStrafeStyle`, `SetTurnStrafeStyle`, and `UpdateTurnStrafeBindingsForCharacter` from `KeyBindingsDocumentation.lua:109,133,144`. The selected `Blizzard_RPE_TurnStrafe.toc:3` is Standard-only and its Lua uses the methods at `:67,72,92,103`. Forever Camelot does not select this consumer.
- [ ] **INFERRED (R88h146):** The working A/D bindings identify Modern (strafe), Legacy (turn), or Custom (neither pair). Applying either preset updates the working map before `UPDATE_BINDINGS` and does not act on transient overrides. Custom is not a settable preset.
- [ ] **INFERRED (R88h146):** With an active working account binding set, the update consumes `accountNeedsTurnStrafeDialog` and signals `NOTIFY_TURN_STRAFE_CHANGE` for Modern or Custom. The original dialog waits for `PLAYER_ENTERING_WORLD`, `VARIABLES_LOADED`, and `BINDINGS_LOADED`. The simulator issues the binding readiness event after variables and before login. Exact native alternate-key matching, the independent character set, and callback timing remain unknown.

- [ ] Forever publishes `C_KeyBindings.SetTurnStrafeStyle` (70707 `KeyBindingsDocumentation.lua:133–142,230–241`): the selected Camelot `Blizzard_SettingsDefinitions_Shared.toc:3,8` and `Preset.lua:170–185` apply Legacy and Modern to the working A/D pair before SaveBindings. **INFERRED:** shares the existing Retail binding mutation and notification; additional native alternate keys are UNKNOWN.

- [ ] INFERRED: Quick Keybind Cancel reloads the last committed account map (including explicit unbindings), while Okay commits the working map for later reload within this session. VERIFIED: Retail `Blizzard_QuickKeybind.toc:6` selects `QuickKeybind.xml:3`; `QuickKeybind.lua:106–117,178–212` calls `LoadBindings(GetCurrentBindingSet())` for cancellation and `KeybindListener:Commit()` for acceptance. `Blizzard_Settings_Shared/Blizzard_Keybindings.lua:143–145` calls `SaveBindings(GetCurrentBindingSet())`. `KeyBindingsDocumentation.lua:213` declares Account as 1. Importing configured account keys sets the committed map; overrides are not committed.

- [ ] All clients have a second saved set for the character. `SaveBindings(2)` saves the working map as this set and makes it current; `SaveBindings(1)` deletes it. `GetCurrentBindingSet()` is 2 while it exists. `LoadBindings(2)` loads it, or the set of the account without it, and does not change the current set (Wrath `Blizzard_BindingUI.xml:475–486`; `Blizzard_Settings.lua:614–627`).
- [ ] INFERRED: `IsBindingForGamePad(key)` is true if the key after the modifiers begins with `PAD`. Action buttons give such a key the full width.

## Tests asserting this spec

- `tests/player_requests.rs::quick_keybind_cancel_restores_last_committed_key`

- `tests/api_gaps_47_consumers.rs`: activate both original dialog buttons and observe labels plus A/D commands.
- `tests/forever_visible_ui_12.rs`: both original preset buttons with opposing A/D inputs.
- `tests/forever_audit6_consumers.rs`: `settings_rows_follow_two_key_reassignments`.

## Out of scope

Disk persistence of the character set, and native override, gamepad, and binding-context rules.
