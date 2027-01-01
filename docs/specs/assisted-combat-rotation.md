# Combat rotation of a specialization

The supplied action and recommendation are in [assisted action input](assisted-action-input.md).

## What it must do

- [ ] `C_AssistedCombat.GetRotationSpells()` gives the spells of the rotation of the active specialization, each once and sorted by ID. A step with a rule of type 70 is not in it. A spell that the player has gives its override; the list can hold unknown spells (VERIFIED on Retail and Forever, clean room answer 656, Q2). Only Retail and PTR have rotations; another client gives an empty table.
- [ ] `C_AssistedCombat.IsAvailable()` gives a boolean and a string, never nil. Without a player condition (Forever, Mists, Era) it gives true and "". INFERRED: on Retail and PTR it is true for a specialization with a rotation, else false and `INVALID_PLAYER_CONDITION`, because the test of the condition is unknown.
- [ ] `C_ActionBar.HasAssistedCombatActionButtons()` is true only when a slot holds spell 1229376 itself. PTR and Forever take the set to search. INFERRED: `IsAssistedCombatAction(slot)` is the same test for one slot.

## Implementation inventory

- `crates/sim-combat/src/c_api/c_assisted_combat_action.rs`, `data/assisted_combat.tsv`, `tools/gen_assisted_combat.py`
- `crates/sim-combat/src/c_api/c_action_bar_spell_slots.rs`

## Tests asserting this spec

- `tests/assisted_action_input.rs`: `assisted_rotation_follows_the_specialization`, `only_the_rotation_spell_marks_a_slot`
