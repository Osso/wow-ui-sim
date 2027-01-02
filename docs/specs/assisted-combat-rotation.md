# Combat rotation of a specialization

## What it must do

- [ ] `C_AssistedCombat.GetRotationSpells()` gives the spells of the rotation of the active specialization, each once and sorted by ID. A step with a rule of type 70 is not in it. A spell that the player has gives its override; the list can hold unknown spells (VERIFIED on Retail and Forever, clean room answer 656, Q2). Only Retail and PTR have rotations; another client gives an empty table.
- [ ] `C_AssistedCombat.IsAvailable()` gives a boolean and a string, never nil. Without a player it is false and "". VERIFIED rows of player condition set 35 ([key of a set](encounter-journal-availability.md)): Retail and PTR need level 10, else false and "Requires level 10"; Forever tests expression 46006, which is the constant 0 == 1, so it is always false. INFERRED: its reason is `INVALID_PLAYER_CONDITION`, because the condition has no text. Mists and Era have no condition: true and "".
- [ ] `C_ActionBar.HasAssistedCombatActionButtons()` is true only when a slot holds spell 1229376 itself. PTR and Forever take the set to search. `IsAssistedCombatAction(slot)` is the same test for one slot: the slot itself holds the spell, a macro does not count, and the player knows the spell (VERIFIED on Retail and Forever, answer 692, A3). INFERRED: `HasAssistedCombatActionButtons` needs the known spell too.
- [ ] `C_ActionBar.FindAssistedCombatActionButtons()` gives these slots as a new ascending list, or nil without one. INFERRED: the order and the nil.
- [ ] `GetActionInfo(slot)` of a slot with this spell gives `"spell"`, a spell ID and `"assistedcombat"` (`RestrictedEnvironment.lua:163` of Retail). The ID is the recommended spell, after its usual replacement, or 1229376 without a recommendation (VERIFIED on Retail and Forever, answer 692, A1). The recommendation is the supplied `next_cast_spell_id`. The texture, the cooldown, the usability, the tooltip and the use of the slot are those of this spell too.
- [ ] `C_AssistedCombat.GetActionSpell()` gives 1229376 when the player knows it, else nil (VERIFIED on Retail and Forever, answer 692, A2).
- [ ] `PickupAction` takes the spell from the slot only when the player knows it; otherwise the cursor does not change (VERIFIED on Retail, PTR and Forever, answer 353). INFERRED: the slot keeps it. The cursor has 1229376, never the recommendation (VERIFIED on Retail and Forever, answer 692, A4).

## Implementation inventory

- `crates/sim-combat/src/c_api/c_assisted_combat_action.rs`, `data/blizzard/assisted_combat.tsv`, `tools/gen_assisted_combat.py`
- `crates/sim-combat/src/c_api/c_action_bar_spell_slots.rs`

## Tests asserting this spec

- `tests/assisted_action_input.rs`: `assisted_combat_is_available_from_level_10`, `assisted_rotation_follows_the_specialization`, `the_slots_of_the_rotation_are_a_new_ascending_list`, `only_the_rotation_spell_marks_a_slot`, `the_rotation_slot_has_its_own_subtype`, `only_a_player_who_knows_the_rotation_takes_it_from_the_slot`
