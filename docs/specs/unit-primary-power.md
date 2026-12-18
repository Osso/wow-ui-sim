# Primary class and form power

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [x] Warrior and Bear display Rage; Rogue and Cat display Energy. Druid outside those forms displays Mana. The simulated prior pools are retained when the displayed resource changes.

- [ ] A startup class selection must retain its resource capacity when the shipped scenario seeds its contextual Mana pool.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `src/lua_api/state/sim_state.rs`; `src/lua_api/globals/real/shapeshift.rs`; `src/lua_api/state/shipped_scenario.rs`

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::class_and_form_change_original_power_bar`

- `crates/sim-gui/src/bin/wow_sim/startup.rs::tests::shipped_scenario_uses_selected_class_power`

## Known gaps (current cycle)

- [ ] Exact startup selection proof pending.

## Out of scope

Native server validation and exact event timing.
