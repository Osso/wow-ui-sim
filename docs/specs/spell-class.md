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
- [ ] `C_ActionBar.IsAttackAction(slot)`: the current spell of the slot is the melee attack. INFERRED: the attack rule above without a spell that repeats. The global of Wrath gives 1 or nil. Test: `tests/batch3_wrath_attack.rs`.
- [ ] `IsHarmfulSpell` and `IsHelpfulSpell` of Mists, Era, Anniversary and Wrath: the class of `(slot, bookType)` or of a name. VERIFIED on Mists: an argument without a spell gives no value. Known difference: the client probably reads a number without a book as a name (INFERRED); the simulator keeps it as the ID of a spell. Retail, PTR and Forever have no such globals.
- [ ] The amount of a finished cast: damage for a harmful spell, a heal for a helpful one.

[`C_Item.ItemHasRange`](item-has-range.md) has its own Retail classifier with the same lists, because it also needs the rows of each difficulty. Known gap: the readers above have only difficulty 0.

## The class is not the target mask

A cast and a range check ask which units a spell takes. This is the target mask, not the class: Arcane Explosion is harmful but needs no unit, and Holy Shock 20473 is neither (helpful on Retail) but takes an enemy and a friend.

- [ ] The mask is `Targets` with the bits of the targets of all effects: an enemy, a friend (ally, party, raid) or any unit. VERIFIED for the bits of the friendly targets (answer 329, B) and for the enemy targets 6 and 53 of the first effect (answer 324, B4). INFERRED: the enemy targets of the later effects, and target 25 as any unit.
- [ ] The range check, `C_Spell.IsSpellInRange` and the unit of a cast accept a unit if the mask has any unit or the reaction of the unit. A mask without a unit has no range check, and its cast needs no unit. The rule for a dead unit is in the [range check](action-range-check.md).
- [ ] A cast without a target needs one if the mask has an enemy or, with the exception of the player below, a friend. INFERRED: a spell for any unit is cast. INFERRED from the lists of answers 324, B4 and 329, B, which have no cone and no area: such a spell, for example Cone of Cold 120, is cast without a target.
- [ ] A hostile target does not stop a spell whose mask has no unit, for example a form.
- [ ] The range check and the cast have one rule for a dead unit: the corpse bits, or bit 0 of `Attributes_2` together with the reaction of the unit. So Resurrection goes to a dead friend and is refused for a living one, and a heal is refused for a dead one. VERIFIED for the range (answer 329, B) and for the cast (answer 331, C1), with or without a named unit. The simulator does not model that the friend becomes alive.
- [ ] INFERRED: a named unit that the spell cannot have does not get the spell, also with `autoSelfCast` on.

- [ ] VERIFIED (answer 331, A3): the client sends a spell with an empty mask at once, with an empty target GUID, with or without the key and a target. INFERRED: `UNIT_SPELLCAST_SENT` then has no name, also if the caller names a unit. Answer 333 corrects one exception of answer 331: a spell with a maximum range above 100 yards, on Mists only with a nonempty mask. The simulator has no rule for it. UNKNOWN: the spells of the other exception, which sends the selected GUID.
- Known difference (answer 331, D2, VERIFIED): the client adds the first target of each effect on Retail, PTR and Forever, and that of the first effect only on Mists. The simulator adds both targets of all effects. No spell that a player can cast changes on Retail, PTR and Forever; six do on Mists, for example Symbiosis 110309, which would need no unit. Answer 333, A1 found no field that gives them a unit in the code of Mists. This is against the game, where Symbiosis takes a unit (UNVERIFIED), so the simulator keeps the mask of all effects; a live log would decide.

- UNKNOWN: whether the `SELFCAST` key gives a spell for any unit to the player. The simulator does so only for a mask with a friend and without an enemy.

## The unit of a cast

Clean room answer 328, B. The order after the first unit is VERIFIED on Retail, Mists, PTR and Forever. The first unit is VERIFIED for `UseAction` and `CastSpellByName` on Retail; INFERRED for them on the other clients, for `CastSpellByID` and for items. All of it is INFERRED on Era and Anniversary. It applies to a cast without a named unit of a spell whose mask has a friend or the corpse of a friend, and no enemy and not any unit.

- [ ] The first unit is the player while the `SELFCAST` key is held, else the target. If the spell accepts it, it gets the spell, and `autoSelfCast` is not read.
- [ ] If the first unit is hostile or absent, `autoSelfCast` is on and the spell accepts the player, the player gets the spell.
- [ ] A friendly target that the spell does not accept, for example a dead one for a heal, does not send the spell to the player.
- [ ] With `autoSelfCast` off, a hostile or absent target does not send the spell to the player. The [targeting cursor](spell-targeting-cursor.md) starts.
- The key inverts the setting in that second step (VERIFIED). It has no effect here: with the key the first unit is the player, a friend.
- `UNIT_SPELLCAST_SENT` has the name of the player if the player gets the spell: INFERRED; his GUID in the request is VERIFIED (answer 331, A1, A2). The unit is fixed at the start of the cast.
- Wrath: UNKNOWN. The simulator does not read the setting there; a cast without a friendly target goes on, and a heal goes to the player, without a name in `UNIT_SPELLCAST_SENT`. The key and the rule for a dead named unit are those of the other clients (INFERRED).
- UNKNOWN: a mask with an enemy and a friend, or with any unit, together with the setting. The simulator does not read the setting for them. It also does not have the friendly soft target of answer 328, B6.

`C_Spell.IsSelfBuff` still reads only the first target.

## Related attributes

- [Passive spells](spell-passive.md)
- [The ranged auto attack](spell-count-outputs.md#related-ranged-auto-attack-identifier)

## Implementation inventory

- `tools/gen_spell_table.py`: `classify`, `classify_action`, `unit_flags`
- `src/c_api/c_spell.rs`: `spell_targeting`, `action_targeting`
- `crates/sim-combat/src/lua_api/globals/action_bar_api/targeting.rs`, `crates/sim-combat/src/lua_api/globals/real/legacy_spell_class.rs`
- `src/lua_api/game_data.rs`: `spell_target_type`, `spell_accepts`, `spell_can_have`, `spell_needs_friend`
- `src/lua_api/globals/combat_verbs.rs`: `selected_unit`

## Tests asserting this spec

- `tests/spell_class.rs`, `tests/self_cast.rs`, `tests/item_targeting.rs`, `tests/c_item_api/c_item.rs`, `tests/spellbook_catalog_projections.rs`
- `tools/test_gen_spell_table.py`, `crates/sim-data-profile/src/spell_table.rs`
