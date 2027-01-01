# API domain crates

`wow-ui-sim-core` owns the Lua adapters and holds domain state in `SimState`. A domain crate owns its data and operations. It does not import the host, so a change to a Lua adapter does not require Cargo to compile the domain again. The domain crates are default workspace members, so a plain `cargo test` and the full suite run their tests with the features of the active profile.

## Game rules

`sim-game-rules` uses only the Rust standard library. `GameRulesState` stores the active mode and rule values. The crate also selects display rows and applies lobby queue transitions. Run `cargo test -p sim-game-rules` to test those operations without a Lua VM or the UI.

The host resolves names and IDs against the live `Enum.GameRule` table. It passes the resulting key and the profile's activation policy to the model. The host also reads CVars, publishes `C_GameRules` functions and dispatches lobby events after it releases the mutable state borrow. Tests of these boundaries still need the host.

## Inventory

`sim-inventory` defines bag metadata, bag items, applied appearances and socket rows. `InventoryView` borrows the host maps. It reads purchased `(bank, tab ID)` pairs and the player-bag flag to determine fixed bank capacity. `InventoryMut` needs only the bag maps and new-item markers. It selects the first free general slot, updates stacks and tracks new items. No second inventory is stored.

Run `cargo test -p sim-inventory` for the legacy slot policy and shared operations. Use `--features profile-retail`, `--features client-ptr` or `--features client-wowforever` separately for the other policies. The host still resolves seeded item names and publishes `BAG_UPDATE`, schedules the trade-skill update, then publishes `BAG_UPDATE_DELAYED`.

## Input

`sim-input` defines the input device style, unit snapshots and the observed world used for Retail nearest targeting. `InputInterfaceStyle::transition_to` returns the old style only when the style changes. `SpatialSelection` borrows the world and the current target, and takes the facing and clock values. It ranks candidates and reuses a recent `NearestTargetList`, which the host stores. The crate has no profile features. The host decides which profiles supply a world.

Run `cargo test -p sim-input` to test style changes, ranking and list reuse. The host still queues or dispatches `INPUT_DEVICE_INTERFACE_TRANSITION`, selects from enemy and party order when no world is supplied, and publishes target changes.

## Edit Mode

`sim-edit-mode` decodes the account and character caches, stores saved layouts and account settings, and selects the active layout. `EditModeProfile` is a runtime value, so one test run covers every client grammar and selection rule. The crate has no Cargo features and depends only on `serde`, which the share codec and the [session copies](../../specs/edit-mode-save.md) use to store layout values.

Run `cargo test -p sim-edit-mode` to test decoding, selection and deletion without a Lua VM. The host converts Lua tables, reads `Enum.EditModeAccountSetting` and the preset count, resolves the spec slot and game rule 14, and dispatches `EDIT_MODE_LAYOUTS_UPDATED`. The host also owns the compressed share string and the files that keep changes between sessions.

## Addon source

`sim-addon-source` names addon files and compiler chunks, resolves logical module imports, and records which file each compiled function came from. `ModuleRegistry` tracks load attempts and completed modules. A later attempt supersedes an earlier attempt for the same module. The crate also defines the name of the script binding helper, which generated XML chunks call and the host registers.

The crate depends only on the pinned `rilua`, because it reads function prototypes and the immediate Lua caller. It holds no Lua values. The host adapter `lua_api::addon_modules` selects the profiles, publishes `import`, and keeps closures and return values in GC roots.

Run `cargo test -p sim-addon-source` to test names, resolution, superseded attempts and caller provenance without the simulator. Tests of GC roots, returned values and TOC loading still need the host.

## Sources

- [Core manifest](../../../crates/wow-ui-sim-core/Cargo.toml) — dependency and feature selection
- [Game rules](../../../crates/sim-game-rules/src/lib.rs) — state, operations and defaults
- [Rule lookup](../../../src/c_api/c_game_rules.rs) — live enum resolution
- [Registration](../../../src/c_api/c_game_rules/register.rs) — profile-specific publication
- [Lobby adapter](../../../crates/sim-system/src/c_api/c_lobby_matchmaker_info.rs) — state changes and events

- [Inventory](../../../crates/sim-inventory/src/lib.rs) — slot policy, items and operations
- [State binding](../../../crates/sim-base/src/lua_api/state/inventory.rs) — borrowed maps and public queries
- [Input](../../../crates/sim-input/src/lib.rs) — device style and exported target types
- [Nearest target](../../../crates/sim-input/src/nearest.rs) — ranking and list reuse
- [Targeting adapter](../../../src/lua_api/globals/targeting_verbs.rs) — host facts and target changes
- [New items](../../../src/c_api/new_items.rs) — Lua queries and event publication
- [Addon source](../../../crates/sim-addon-source/src/registry.rs) — module load attempts and caller lookup
- [Addon module adapter](../../../crates/sim-system/src/lua_api/addon_modules.rs) — GC roots and native import
- [Edit Mode](../../../crates/sim-edit-mode/src/state.rs) — cached layouts and active-layout transitions
- [Edit Mode decoder](../../../crates/sim-edit-mode/src/decode.rs) — account and character cache grammars
- [Edit Mode adapter](../../../src/c_api/c_edit_mode_cache.rs) — Lua conversion, enum reads and host loading

## See Also

- [[architecture-overview]] — simulator module layout
- [[client-profiles]] — selection of the active client
