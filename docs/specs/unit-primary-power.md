# Primary class and form power

The primary power of a class is VERIFIED table data. The rest is an INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [ ] The primary power of a player, a party member and a target made by the host is
  `ChrClasses.DisplayPower` of the client (VERIFIED: Retail 70783, PTR 70493, Forever 70707, Mists
  70268, Wrath 53788, Era 70003; INFERRED: Anniversary uses the rows of Era):

  | Class | Retail, PTR | Mists | Wrath | Era, Anniversary, Forever |
  |---|---|---|---|---|
  | Warrior | Rage | Rage | Rage | Rage |
  | Rogue | Energy | Energy | Energy | Energy |
  | Hunter | Focus | Focus | Mana | Mana |
  | Death Knight | Runic Power | Runic Power | Runic Power | - |
  | Monk | Energy | Energy | - | - |
  | Demon Hunter | Fury | - | - | - |
  | other classes | Mana | Mana | Mana | Mana |

- [ ] The maximum is `PowerType.MaxBasePower` and the first amount is `PowerType.DefaultPower`, in
  displayed points: Rage, Runic Power and Fury 0 of 100, Focus and Energy 100 of 100. Talents that
  raise the maximum are not modelled. The mana of the
  player and of a party member is the base mana of the client for class and level
  ([base mana](spell-recovery.md)); the mana of a target is a scenario value.
- [ ] INFERRED: a class that the client does not have shows Mana.
- [x] Bear displays Rage and Cat displays Energy. Druid outside those forms displays Mana. The simulated prior pools are retained when the displayed resource changes.

- [ ] The player and the party members start with full health and full mana. The maximum health is one
  scenario value by level, not a native value: 100,000 on Retail and PTR; on the other clients 650 up to
  level 20, 3,500 up to 60, 9,000 up to 70, 16,000 up to 80, then 400,000. Only Mists has a table of base
  health (`octbasehpbyclass`), without the stamina of equipment.
- [ ] A change of the class or the level gives the pools of the new class and level, because a cost in
  percent follows them. INFERRED: `UNIT_HEALTH` and `UNIT_MAXHEALTH`, `UNIT_MAXPOWER` and
  `UNIT_POWER_UPDATE` for the values that change. A dead player stays dead. A class that does not show
  mana keeps its unused mana pool. The same class or level again changes nothing. Race has no part.
- [ ] `--class` applies before the scenario, so the scenario uses the selected class.

- [ ] A startup class selection must retain its resource capacity when the shipped scenario seeds its contextual Mana pool.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `crates/sim-base/src/lua_api/start_pools.rs`; `crates/sim-base/src/class_power.rs`; `data/blizzard/class_power/` and `data/blizzard/power_types/` from `tools/gen_spell_recovery.py`
- `crates/sim-base/src/lua_api/state/sim_state.rs`; `src/lua_api/globals/real/shapeshift.rs`; `crates/sim-base/src/lua_api/state/shipped_scenario.rs`

## Tests asserting this spec

- `crates/sim-base/src/class_power_tests.rs::each_playable_class_has_the_power_of_the_client`; `tests/class_power.rs`

- `tests/forever_transaction_consumers.rs::class_and_form_change_original_power_bar`

- `crates/sim-base/src/lua_api/start_pools.rs`; `tests/unit_api.rs::a_new_level_changes_the_health_and_the_mana_of_the_player`

- `tests/spell_recovery.rs::the_shipped_character_has_his_base_mana`

- `crates/sim-gui/src/bin/wow_sim/startup.rs::tests::shipped_scenario_uses_selected_class_power`

## Known gaps (current cycle)

- [ ] Exact startup selection proof pending.
- [ ] The specialization has no part in the primary power: Shadow, Balance and Mistweaver keep the
  power of the class.
- [ ] `A_Admin.SetPlayerClass` in play sends no `UNIT_DISPLAYPOWER` on the Classic clients.

## Out of scope

Native server validation and exact event timing.
