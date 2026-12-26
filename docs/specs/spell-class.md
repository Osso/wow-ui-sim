# Spell class: harmful, helpful or neither

A spell has one class. It is never harmful and helpful at the same time, and a neutral spell, for example a resurrection, is neither. `tools/gen_spell_table.py` finds the class and writes it to the [client spell table](client-spell-table.md); each query reads it there. The rules come from clean room answer 324.

Labels: VERIFIED means on Retail, PTR, Forever and Mists. Era and Anniversary use the rule of Mists: INFERRED. Wrath also uses it: UNKNOWN, and no test asserts it. The class of an example spell is INFERRED.

## The class

- [ ] VERIFIED order: bit 0x100 of `SpellTargetRestrictions.Targets` gives helpful, else bit 0x80 harmful, else bit 0x2 neither. Without these bits, one effect with bit 0x1000 of `EffectAttributes` or a harmful implicit target gives harmful, else one effect with a helpful target gives helpful, else neither.
- [ ] VERIFIED: both target columns of all effects count. Arcane Explosion 1449 (targets 22 and 15) is harmful.
- [ ] INFERRED from the table: Hex of Ravenclaw 7655 has the caster as its first target and is harmful by a later effect.
- [ ] VERIFIED: the lists of targets differ. Target 53 is not harmful on Mists, 153 is helpful on PTR and Forever, 61 on Mists. The script has the lists.
- Six Retail rows have a target graph, which replaces the targets of the effect. The generator does not read the graph: these rows get their class from the two targets.
- [ ] A class that the host supplies (`A_Admin.SetSpellTargeting`) is before the table, on each client and also for `IsHarmfulSpell` and `IsHelpfulSpell`.

## Readers

- [ ] `C_Spell.IsSpellHarmful` and `IsSpellHelpful`. VERIFIED: a numeric ID is used as given, without a known-spell test or an override; a missing ID gives false and not nil. A name finds a known spell and then its current override.
- [ ] `C_SpellBook.IsSpellBookItemHarmful` and `IsSpellBookItemHelpful`: the class of the spell in the slot.
- [ ] `C_Item.IsHarmfulItem` and `IsHelpfulItem`: the class of the use spell. VERIFIED: an item without a use spell gives false for both.
- [ ] `C_ActionBar.IsHelpfulAction(slot, useNeutral)`: the class of the spell in the slot after its override, or of the use spell of its item. VERIFIED: `useNeutral` is the result for neither and changes no other result. An empty slot and a macro give false. INFERRED: a mount also gives false, and an item without a use spell counts as neither.
- [ ] `C_ActionBar.IsHarmfulAction(slot, useNeutral)`: on Mists the class. VERIFIED: Retail, PTR and Forever have another rule, which reads `Targets` and only the first target of the first effect. So Arcane Explosion and a buff on the caster give `useNeutral` there. The table has this result as its own flags. VERIFIED: a macro counts only if its current spell is an attack: the first effect is Attack (78), or `Attributes_0` has bit 0x2 and `Attributes_2` bit 0x20.
- [ ] `IsHarmfulSpell` and `IsHelpfulSpell` of Mists, Era, Anniversary and Wrath: the class of `(slot, bookType)` or of a name. VERIFIED on Mists: an argument without a spell gives no value. Known difference: the client probably reads a number without a book as a name (INFERRED); the simulator keeps it as the ID of a spell. Retail, PTR and Forever have no such globals.
- [ ] The amount of a finished cast: damage for a harmful spell, a heal for a helpful one.

[`C_Item.ItemHasRange`](item-has-range.md) has its own Retail classifier with the same lists, because it also needs the rows of each difficulty. Known gap: the readers above have only difficulty 0.

## The class is not the target mask

A cast and a range check ask which units a spell takes. This is the target mask, not the class: Arcane Explosion is harmful but needs no unit, and Holy Shock 20473 is neither (helpful on Retail) but takes an enemy and a friend.

- [ ] The mask is `Targets` with the bits of the targets of all effects: an enemy, a friend (ally, party, raid) or any unit. VERIFIED for the bits of the friendly targets (answer 329, B) and for the enemy targets 6 and 53 of the first effect (answer 324, B4). INFERRED: the enemy targets of the later effects, and target 25 as any unit.
- [ ] The range check, `C_Spell.IsSpellInRange` and the unit of a cast accept a unit if the mask has any unit or the reaction of the unit. A mask without a unit has no range check, and its cast needs no unit. The rule for a dead unit is in the [range check](action-range-check.md).
- [ ] A cast without a unit is refused only if the mask has an enemy. INFERRED: a spell for any unit is cast. INFERRED from the lists of answers 324, B4 and 329, B, which have no cone and no area: such a spell, for example Cone of Cold 120, is cast without a target.
- [ ] A hostile target does not stop a cast without a unit argument if the mask has no enemy: a form starts, and a heal goes to the player ([known gap](action-range-check.md) for `autoSelfCast` off). INFERRED: with a hostile unit as the argument, a spell whose mask has only a friend is refused.
- [ ] A cast on a dead unit is refused. VERIFIED for the range check (answer 329, B), INFERRED for the cast. Known gap: the cast of a resurrection needs a dead unit, and the cast does not read the attribute that lets a dead unit pass.
- UNKNOWN: whether the `SELFCAST` key gives a spell for any unit to the player. The simulator does so only for a mask with a friend and without an enemy.

`C_Spell.IsSelfBuff` still reads only the first target.

## Related attributes

- [Passive spells](spell-passive.md)
- [The ranged auto attack](spell-count-outputs.md#related-ranged-auto-attack-identifier)

## Implementation inventory

- `tools/gen_spell_table.py`: `classify`, `classify_action`, `unit_flags`
- `src/c_api/c_spell.rs`: `spell_targeting`, `action_targeting`
- `src/lua_api/globals/action_bar_api/targeting.rs`, `src/lua_api/globals/real/legacy_spell_class.rs`
- `src/lua_api/game_data.rs`: `spell_target_type`, `spell_accepts`, `spell_has_reaction`

## Tests asserting this spec

- `tests/spell_class.rs`, `tests/item_targeting.rs`, `tests/c_item_api/c_item.rs`, `tests/spellbook_catalog_projections.rs`
- `tools/test_gen_spell_table.py`, `crates/sim-data-profile/src/spell_table.rs`
