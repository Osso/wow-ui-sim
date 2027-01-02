# Active game mode

`C_GameRules.GetActiveGameMode` returns the published `Enum.GameMode` value. Retail `Blizzard_APIDocumentationGenerated/GameRulesDocumentation.lua:36-41` declares the return type; the retained live-client discovery at `data/project/wow-client-diff/WowDiscovery.lua:14648-14652` records Standard=1, Plunderstorm=2, and WoWHack=3.

## What it must do

- [x] The initial simulator scenario returns `Enum.GameMode.Standard`.
- [x] A supplied Plunderstorm mode returns `Enum.GameMode.Plunderstorm` and makes `C_GameRules.IsPlunderstorm()` true.
- [x] A supplied Standard mode returns `Enum.GameMode.Standard` and makes `C_GameRules.IsPlunderstorm()` false.
- [ ] On the six documented profiles, `C_GameRules.IsStandard()` returns one boolean that is true exactly when the supplied mode is Standard.
- [ ] **VERIFIED (PTR 12.1.7.70668, answer 465):** on PTR only, in glue and in game, `C_GameRules.GetActiveGameModeForSplashScreen()` and `GetActiveGameModeRecIdForSplashScreen()` return one value, the last one of the server or `nil`. `ShouldShowGameModeSplashScreen()` returns the last flag of the server; its start value `false` is INFERRED. **UNKNOWN:** what the server sends for the Standard mode, and its conditions for the flag.

## Best-guess basis

Retail 12.1.5 build 70688 evidence verifies comparison of the cached mode to Standard; its connection to Lua boolean publication is emulated. The same supplied-state behavior on the other documented profiles is a best guess. `IsStandard` is declared in each profile's `Blizzard_APIDocumentationGenerated/GameRulesDocumentation.lua`: Retail:250, PTR:340, WowForever:295, Mists:258, Era:258, Anniversary:258. Wrath has no pinned declaration.

## How it works

- [Client profiles](../wiki/systems/client-profiles.md)

## Implementation inventory

- `crates/sim-game-rules/src/lib.rs`: mode values, predicates, state and defaults.
- `crates/sim-system/src/c_api/game_mode.rs`: `IsStandard` Lua adapter.
- `src/lua_api/globals/enum_data/widget.rs`: Lua enum publication.
- `crates/sim-system/src/c_api/c_game_rules/queries.rs`: active mode and Plunderstorm queries.
- `src/c_api/c_game_rules/register.rs`: profile-specific registration.
- `crates/sim-system/src/lua_api/globals/game_rules.rs`: supplied mode mutation.

## Tests asserting this spec

- `tests/game_rules.rs`: default and supplied mode queries and `IsStandard`.
- `tests/blizzard_game_menu_loads.rs`: original GameMenu consumer.
- `tests/cmd_option_selected_unit.rs`: unchanged cached Blizzard slash-command consumer under the default mode.

## Known gaps (current cycle)

- [ ] Live mode-selection policy, transitions, and event timing are not established by the enum capture. The native rule installer's full integration with supplied state is not modeled.

## Out of scope

- Plunderstorm addon selection, which is tracked separately in [Plunderstorm addon selection](plunderstorm-addon-selection.md).
