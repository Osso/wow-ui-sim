# Working keybindings

The original Settings panel displays the working keys. `Blizzard_Settings_Shared/Blizzard_Keybindings.lua:100–140,424–442` reads the old keys and conflict mapping; `Blizzard_SettingsPanel.lua:153–154,975–976` renews the rows on `UPDATE_BINDINGS`. `KeyBindingsDocumentation.lua:175–178,205–215` declares the synchronous event and binding sets for Forever 70707 and Retail 70783.

## What it must do

- [ ] Simulator defaults, configured keys, and explicit unbinding must agree across the row, action lookup, key lookup, and dispatch for ordinary bindings.
- [ ] Rebinding a key in Settings updates both affected rows. **INFERRED** notification policy (R88h141): publish `UPDATE_BINDINGS` after storing an accepted edit, including explicit unbinding.
- [ ] `LoadBindings(Enum.BindingSet.Default)` restores the simulator working defaults and renews Settings rows. The defaults are not a claim about the native default key map.

## Tests asserting this spec

- `tests/forever_audit6_consumers.rs`: `settings_rows_follow_two_key_reassignments`.

## Out of scope

Account/character persistence, and native override, gamepad, and binding-context rules.
