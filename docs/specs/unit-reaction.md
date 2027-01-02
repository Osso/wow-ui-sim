# The relation of two units

The state has one standing for each unit: its reaction to the player, 1 to 8 (2 hostile, 4 neutral, 5 friendly), and whether the player can attack it. VERIFIED (clean room answer 719, Retail and Forever): each rule that has no other mark. INFERRED on PTR.

- [ ] `UnitReaction(unit, otherUnit)` is the standing of the first unit to the second one. Gap: the state has one standing, so both directions are equal. The same unit, a group member and the own pet have 5. It is nil if one of them does not exist; the stock `GameTooltip_UnitColor` tests for nil.
- [ ] INFERRED: a friend of the player (the pet, a group member, a friendly target) has the relations of the player. Two units that are not friends of the player are friends of each other.
- [ ] `UnitIsEnemy` is a reaction of 1 or 2; 3 is not an enemy. `UnitIsFriend` is a reaction of 5 to 8. `UnitCanAssist` and `UnitCanCooperate` are a friend that cannot be attacked. `UnitCanAttack` is a hostile unit or a neutral one that is open to attack. All are false if a unit does not exist.
- [ ] `UnitSelectionType(unit, extended)` follows the reaction to the player: 0 up to 2, 1 for 3, 2 for 4, and above it 3 for an NPC or a player with PvP and 4 for another player. With `extended` a player has 5, a group member 6 or with PvP 7 (INFERRED: which of them), a dead NPC 9. The player itself has the values of a friendly player. A missing unit is 4 or 5. Gap: 12 for the player who is not the current target while the Find Yourself circle or outline is active (VERIFIED, clean room answer 721); these effects are not modelled. Not modelled: 13.
- [ ] `UnitSelectionColor(unit, extended)` is `r, g, b, a` of the record of that type in the client table `HighlightColor` (VERIFIED in the tables of Retail, PTR and Forever). INFERRED: the record is the type + 1; the color is its start color. A unit that another player tapped has no color of its own.

`A_Admin.SetTarget` and `SetFocus` supply a hostile or a friendly unit; `SetTargetType` and `SetFocusType` supply the exact reaction. INFERRED: a changed reaction fires `UNIT_FACTION` and a changed classification `UNIT_CLASSIFICATION_CHANGED` for that unit.
