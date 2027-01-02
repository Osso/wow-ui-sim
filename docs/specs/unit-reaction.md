# The relation of two units

The state has one standing for each unit: its reaction to the player, 1 to 8 (2 hostile, 4 neutral, 5 friendly), and whether the player can attack it. INFERRED until the clean room answers: each rule that has no other mark.

- [ ] `UnitReaction(unit, otherUnit)` reads both units and is the same in both directions. It is nil if one of them does not exist; the stock `GameTooltip_UnitColor` tests for nil.
- [ ] A friend of the player (the pet, a group member, a friendly target) has the relations of the player. Two units that are not friends of the player are friends of each other.
- [ ] `UnitIsEnemy` is a reaction below 4. `UnitIsFriend`, `UnitCanAssist` and `UnitCanCooperate` are a reaction above 4 to a unit that cannot be attacked. `UnitCanAttack` is a hostile unit or a neutral one that is open to attack. All are false if a unit does not exist.
- [ ] `UnitSelectionColor(unit)` and `UnitSelectionType(unit)` follow the reaction to the player: red 0 up to 2, orange 1 for 3, yellow 2 for 4, green 3 above.

`A_Admin.SetTarget` and `SetFocus` supply a hostile or a friendly unit; `SetTargetType` and `SetFocusType` supply the exact reaction.
