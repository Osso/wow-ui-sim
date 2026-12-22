# API domain crates

`wow-ui-sim-core` owns the Lua adapters and holds domain state in `SimState`. A domain crate owns its data and operations. It does not import the host, so a change to a Lua adapter does not require Cargo to compile the domain again.

## Game rules

`sim-game-rules` uses only the Rust standard library. `GameRulesState` stores the active mode and rule values. The crate also selects display rows and applies lobby queue transitions. Run `cargo test -p sim-game-rules` to test those operations without a Lua VM or the UI.

The host resolves names and IDs against the live `Enum.GameRule` table. It passes the resulting key and the profile's activation policy to the model. The host also reads CVars, publishes `C_GameRules` functions and dispatches lobby events after it releases the mutable state borrow. Tests of these boundaries still need the host.

## Sources

- [Core manifest](../../../crates/wow-ui-sim-core/Cargo.toml) — dependency and feature selection
- [Game rules](../../../crates/sim-game-rules/src/lib.rs) — state, operations and defaults
- [Rule lookup](../../../src/c_api/c_game_rules.rs) — live enum resolution
- [Registration](../../../src/c_api/c_game_rules/register.rs) — profile-specific publication
- [Lobby adapter](../../../src/c_api/c_lobby_matchmaker_info.rs) — state changes and events

## See Also

- [[architecture-overview]] — simulator module layout
- [[client-profiles]] — selection of the active client
