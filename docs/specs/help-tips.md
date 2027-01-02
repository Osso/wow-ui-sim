# Help tips

The stock `HelpTip` of `Blizzard_SharedXML` shows the yellow tips with an arrow. The simulator hides them by default: with no stored "seen" marks, they would come back at each start.

## What it must do

- [x] `show_help_tips` in `config.json` (session folder) is the choice of the host: `true` shows the tips, `false` hides them.
- [x] Without this value the tips are hidden. Exception: if the CVar file of an older version has `hideHelptips` with the value `0`, the user saw the tips before, and they are shown.
- [x] The host hides them with the stock function `HelpTip:SetHelpTipsEnabled("SimulatorHost", false)` after `Blizzard_SharedXML` loads, also after `ReloadUI`.
- [x] `hideHelptips` is no CVar: `HelpTip.lua` asks for it, but no capture of a client has it ([native CVars](native-cvar-profile-defaults.md)). A stored value stays in the file.

## Implementation inventory

- `crates/sim-system/src/config.rs`: `SimConfig::show_help_tips`.
- `crates/sim-gui/src/bin/wow_sim/startup.rs`: `apply_help_tip_setting`.
- `src/loader/addon.rs`: `apply_help_tip_choice`.

## Tests asserting this spec

- `tests/wowless_generated_cvars.rs::the_host_hides_the_stock_help_tips`
- `crates/sim-gui/src/bin/wow_sim/startup_player_tests.rs::the_help_tip_choice_comes_from_the_config_or_an_older_cvar`
