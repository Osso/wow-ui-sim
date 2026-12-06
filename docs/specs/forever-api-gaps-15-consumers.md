# Forever supplied interaction and presentation inputs

INFERRED: The simulator models the following host observations and requests, not remote service settlement. No native default is asserted.

## What it must do

- [ ] The external-event menu records the current nonempty supplied URL and emits the declared result event (Forever `ExternalEventURLDocumentation.lua:38`).
- [ ] The Prey widget projects supplied progress and pings the selected existing quest (`UIWidgetManagerDocumentation.lua:278`, `QuestLogDocumentation.lua:96`).
- [ ] The boss loot banner is suppressed when the supplied legacy loot mode is active (`LootDocumentation.lua:26`, `A_Admin.SetLegacyLootMode`).
- [ ] The buff cancellation closure removes only the chosen temporary weapon enchant type/slot (`SpellDocumentation.lua:22`).
- [ ] The travel pass menu re-reads the selected game-account ID from the Battle.net catalog (`BattleNetDocumentation.lua:224`) and records a numeric invite request (`:244`) through the shared model.
- [ ] The two confirmation dialogs query the active interaction set and record a matching confirmation request (`PlayerInteractionManagerDocumentation.lua:21,73`).
- [ ] Map highlight pulse geometry and artwork come from the supplied per-map record independently of pointer highlights (`MapDocumentation.lua:289`, `A_Admin.SetMapHighlightPulse`).
- [ ] The stance bar selects supplied storage for the active bonus-bar index (`GamepadUIDocumentation.lua:11`, `A_Admin.SetGamepadStanceStorage`).

## Tests asserting this spec

- `tests/forever_visible_ui_16_shared.rs`
- `tests/forever_temporary_enchantment.rs`
- `tests/ui_widget_forever_records.rs`

## Known gaps

UNKNOWN: Native restriction and settlement details, catalog defaults, and event order. Native evidence pending R88h186.
