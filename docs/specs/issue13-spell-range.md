# Spell range queries

Each client but Wrath declares (`SpellDocumentation.lua`: Retail :879-892, Forever :948-961, Mists, Era and Anniversary :601-614) `C_Spell.IsSpellInRange` with a nilable result. The result is nil for a spell that the player does not know, also with a valid unit. The spell counts if it is in the known set of the player or in the pet spell list, or if it or a spell that it overrides is a normal entry of the spell book. VERIFIED on Retail and Mists (clean room answer 299), INFERRED on PTR, Forever, Era and Anniversary. The order is: spell record, current replacement, known gate, then unit and range (VERIFIED on Retail and Mists, answer 299). A nonexistent target returns nil (user-approved, not native evidence). A dead unit, one with the wrong reaction, a passive spell and a spell on the player only return nil too, as for an action (clean room answer 328, A2). Otherwise the supplied range decides, and without one the reachability of the unit. Without a unit, the query selects it as an action does ([action range check](action-range-check.md)): the `SELFCAST` key gives a helpful spell to the player.

`C_Spell.EnableSpellRangeCheck(spell, enable)` registers a spell for `SPELL_RANGE_CHECK_UPDATE` on each client but Wrath, and `C_Spell.SpellHasRange` tells whether the spell has a range.

- [ ] Registrations are counted by spell ID, also below 0. An entry goes away at exactly 0 (VERIFIED for the counter).
- [ ] Each world update checks each entry, also one with a negative count, and sends `spellID, isInRange, checksRange`. The call itself sends nothing.
- [ ] Mists, Era and Anniversary: the event follows the [action event](action-range-check.md) of Mists (INFERRED). The first check of an entry sends. When the check goes away, the event carries the old `isInRange`.
- [ ] Retail, PTR and Forever: the call stores the first result, so the first event needs a change. When the check goes away, `isInRange` is false. UNKNOWN: whether these clients follow the action event here.
- Known gap: `SpellHasRange` is true only for a spell with a supplied range.

`C_SpellBook.IsSpellBookItemInRange` finds the spell of the item and then uses the same function (VERIFIED on Retail, PTR and Forever, answer 328, D). It returns nil for a slot without an item, a future spell and a spell of another specialization. Known gap: it returns nil for each pet action.

See [C_Spell.IsSpellInRange](https://warcraft.wiki.gg/wiki/API_C_Spell.IsSpellInRange).

Legacy `IsSpellInRange` accepts a known spell name or a spellbook slot and book type, and returns 1 or 0 for an eligible visible unit and nil for invalid lookup or invisible/missing units. The 1/0/nil result shape was observed on WoW 3.3.5a build 12340; the name and nil policies on these profiles are user-approved, not native evidence. See [IsSpellInRange](https://warcraft.wiki.gg/wiki/API_IsSpellInRange). The existing model does not provide per-spell distance or independent visibility observations.

## Supplied range

`A_Admin.SetSpellInRange(spellID, unit, inRange)` supplies the range of one spell to one unit. This is a simulator input, not native evidence; there is no distance model.

- `C_ActionBar.IsActionInRange`, `C_ActionBar.HasRangeRequirements`, `C_Spell.IsSpellInRange` and the Wrath `IsActionInRange` read this value, and a cast at a unit out of range is refused. The cast tests the unit first: a harmful spell on a dead or friendly target is refused for its target.
- The value belongs to the GUID of the unit. `nil` clears it; a spell without any value has no range check.
- The value decides the distance only: a unit that the spell cannot have gives nil in each query. The range events of the action buttons and of `C_Spell.EnableSpellRangeCheck` use the same check, with the current replacement of the spell ([action range check](action-range-check.md)).
- A spell that the client does not have, a missing unit or a value that is not a boolean or nil raises an error and changes nothing.
- The legacy `IsSpellInRange` (Wrath, Mists, Era, Anniversary) answers 1 or 0 from this value for a spell that its lookup finds. Without a value it answers from the reachability of the unit. It gives nil for a unit that the spell cannot have. Mists, Era and Anniversary have both this function and `C_Spell.IsSpellInRange`.

Tests: `tests/admin_combat_api.rs`, `tests/issue13_spell_range.rs`.
