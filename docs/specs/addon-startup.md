# Addon startup

What an addon finds while it loads and logs in. No addon has a rule of its own: a fault in the start of an addon is repaired in the model that it uses.

## What it must do

- [ ] `PLAYER_LOGIN` reaches the frames of each addon, on each client.
- [ ] An inline XML script reads its globals each time it runs, not when the frame is built.
- [ ] `ipairs(frame)` reads the array part of the frame table. The children are not in it.
- [ ] `UnitSex` takes a number as its text, and gives nil for it.
- [ ] A position of the map functions has the methods of `Vector2DMixin`.
- [ ] An addon font loads from the folders of `--addons-path`, if the program has that option.
- [ ] Mists, Era and Anniversary have the addon message senders, `C_Seasons`, [`C_Secrets`](classic-secret-policy.md), the unit power bar functions, `UnitPowerDisplayMod`, `C_UnitAuras.IsAuraFilteredOutByInstanceID`, `C_QuestLog.GetQuestObjectives`, the countdown formatter of a cooldown and `C_Container.GetInsertItemsLeftToRight` with its setter. The native captures of the three clients have these names.
- [ ] `C_Seasons`: a realm without a season gives nil and false (INFERRED). `A_Admin.SetActiveSeason` supplies one.

## Implementation inventory

- `src/lua_api/env_events.rs` — event dispatch.
- `src/lua_api/globals/create_frame/template_chain/` — the prepared forms of inline scripts. None reads a global before the script runs.
- `src/c_api/helpers.rs::new_vector2` — the one constructor of a position.
- `src/render/font.rs::select_addon_font_roots` — the font folders.
- `crates/sim-system/src/c_api/c_seasons.rs`, `crates/sim-combat/src/c_api/classic_secrets.rs`, `src/c_api/addon_messages.rs`.

## Tests asserting this spec

- `tests/addon_startup_surface.rs`, `tests/compat_overrides.rs`, `tests/unit_aura_filter_query.rs`, `tests/unit_power_bar_catalog.rs`.
- `crates/sim-gui/src/bin/wow_sim/exclusive_path_tests.rs::addon_fonts_load_from_the_selected_cli_roots`.

## Known gaps (current cycle)

- [ ] `UnitPowerDisplayMod` is 1 for each power type until an input sets it. The client table `PowerType` has other values, for example 10 for rage; `UnitPower` with the unmodified flag must follow in the same change.
