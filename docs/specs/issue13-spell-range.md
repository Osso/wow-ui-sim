# Spell range queries

Retail `SpellDocumentation.lua:879-892` and Forever `SpellDocumentation.lua:948-961` declare `C_Spell.IsSpellInRange` with a nilable result. The optional target defaults to `target`. The result is nil for a spell that the player does not know, also with a valid unit. The spell counts if it is in the known set of the player or in the pet spell list, or if it or a spell that it overrides is a normal entry of the spell book. VERIFIED on Retail and Mists (clean room answer 299), INFERRED on PTR and Forever. Mists does not publish the function here. A nonexistent target also returns nil (user-approved, not native evidence); otherwise the simulator uses its existing unit reachability model. See [C_Spell.IsSpellInRange](https://warcraft.wiki.gg/wiki/API_C_Spell.IsSpellInRange).

Legacy `IsSpellInRange` accepts a known spell name or a spellbook slot and book type, and returns 1 or 0 for an eligible visible unit and nil for invalid lookup or invisible/missing units. The 1/0/nil result shape was observed on WoW 3.3.5a build 12340; the name and nil policies on these profiles are user-approved, not native evidence. See [IsSpellInRange](https://warcraft.wiki.gg/wiki/API_IsSpellInRange). The existing model does not provide per-spell distance or independent visibility observations.

## Supplied range

`A_Admin.SetSpellInRange(spellID, unit, inRange)` supplies the range of one spell to one unit. This is a simulator input, not native evidence; there is no distance model.

- `C_ActionBar.IsActionInRange`, `C_ActionBar.HasRangeRequirements`, `C_Spell.IsSpellInRange` and the Wrath `IsActionInRange` read this value, and a cast at a unit out of range is refused.
- The value belongs to the GUID of the unit. `nil` clears it; a spell without any value has no range check.
- For an action the value decides the distance only: a unit that the spell cannot have gives nil. The range event of the action buttons uses the same check ([action range check](action-range-check.md)).
- A spell that the client does not have, a missing unit or a value that is not a boolean or nil raises an error and changes nothing.
- The legacy `IsSpellInRange` (Wrath, Mists, Era, Anniversary) answers 1 or 0 from this value for a spell that its lookup finds. Without a value it answers from the reachability of the unit. No client has both this function and `C_Spell.IsSpellInRange`.

Tests: `tests/admin_combat_api.rs`.
