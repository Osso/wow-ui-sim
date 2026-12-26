# Primary class and form power

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [x] Warrior and Bear display Rage; Rogue and Cat display Energy. Druid outside those forms displays Mana. The simulated prior pools are retained when the displayed resource changes.

- [ ] The shipped Retail scenario gives its character the base mana of the class and level as maximum
  and as current mana ([base mana](spell-recovery.md)). This is a scenario choice, not native behavior.
  A class without base mana keeps its pools.
- [ ] `--class` applies before the scenario, so the scenario uses the selected class. A class or level
  that the host sets later does not change the mana that the scenario gave. The base mana follows the
  class and the level, so the two can differ then. Race has no part in either.

- [ ] A startup class selection must retain its resource capacity when the shipped scenario seeds its contextual Mana pool.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `src/lua_api/state/sim_state.rs`; `src/lua_api/globals/real/shapeshift.rs`; `src/lua_api/state/shipped_scenario.rs`

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::class_and_form_change_original_power_bar`

- `tests/spell_recovery.rs::the_shipped_character_has_his_base_mana`

- `crates/sim-gui/src/bin/wow_sim/startup.rs::tests::shipped_scenario_uses_selected_class_power`

## Known gaps (current cycle)

- [ ] Exact startup selection proof pending.

## Out of scope

Native server validation and exact event timing.
