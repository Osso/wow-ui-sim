# Forever supplied interaction and presentation inputs

INFERRED: The simulator models the following host observations and requests, not remote service settlement. No native default is asserted.

## What it must do

- [x] The external-event menu records the current nonempty supplied URL and emits the declared result event (Forever `ExternalEventURLDocumentation.lua:38`).
- [x] The Prey widget projects supplied progress and pings the selected existing quest (`UIWidgetManagerDocumentation.lua:278`, `QuestLogDocumentation.lua:96`).
- [ ] The boss loot banner is suppressed when the supplied legacy loot mode is active (`LootDocumentation.lua:26`, `A_Admin.SetLegacyLootMode`).
- [x] The buff cancellation closure removes only the chosen temporary weapon enchant type/slot (`SpellDocumentation.lua:22`).
- [x] The travel pass menu re-reads the selected game-account ID from the Battle.net catalog (`BattleNetDocumentation.lua:224`) and records a numeric invite request (`:244`) through the shared model.
- [x] The two confirmation dialogs query the active interaction set and record a matching confirmation request (`PlayerInteractionManagerDocumentation.lua:21,73`).
- [x] Map highlight pulse geometry and artwork come from the supplied per-map record independently of pointer highlights (`MapDocumentation.lua:289`, `A_Admin.SetMapHighlightPulse`).
- [ ] The stance bar uses the [gamepad storage](forever-gamepad-player-storage.md) of the active bonus bar offset (`GamepadUIDocumentation.lua:11`).

## Implementation inventory

- `src/c_api/forever_startup.rs`: launch request and result event.
- `src/c_api/c_prey.rs`, `crates/sim-quests/src/c_api/ui_widget_manager/prey_hunt_progress.rs`: shared prey observations.
- `crates/sim-items/src/c_api/c_loot.rs`, `src/c_api/weapon_enchants.rs`: loot mode and enchant cancellation.
- `src/c_api/c_battle_net.rs`, `crates/sim-social/src/c_api/c_battle_net_invite.rs`: catalog lookup and numeric request capture.
- `src/c_api/c_player_interaction_manager.rs`: confirmation and validity.
- `src/c_api/c_map/highlights.rs`, `src/c_api/c_gamepad_ui.rs`: map pulse and stance storage.

## Tests asserting this spec

- `tests/forever_visible_ui_16_shared.rs`
- `tests/forever_temporary_enchantment.rs`
- `tests/ui_widget_forever_records.rs`

## Known gaps

UNKNOWN: Native restriction and settlement details, catalog defaults, and event order. Native evidence pending R88h186.
