# Rows of a unit tooltip

`C_TooltipInfo.GetUnit` and the stock tooltips that read it, on Retail, PTR and Forever. Evidence: clean room answer 681, part 1 (VERIFIED on Retail and Forever, INFERRED on PTR), unless a line says otherwise. The Classic clients keep the rows name, level, race and class.

- [ ] Order: name, guild, owner of the pet, level, class, faction, PvP, threat. A fact that the state does not have gives no row.
- [ ] The name row has type 2 and `unitToken`. The name of the player has the selected title inside.
- [ ] The guild row shows for the player only: the state has no guild of another unit.
- [ ] The pet has the row `UNITNAME_TITLE_PET` with type 16 and the name of the player. Its level row has the creature type that `A_Admin.SetPet({ ..., creatureTypeID })` supplies; without one the row has only the level.
- [ ] `UnitPercentHealthFromGUID` and `UnitTokenFromGUID` know the GUID of the pet (one for each pet name, no creature ID; nil without a pet), so the stock health bar below the tooltip shows its health.
- [ ] One row has level, race and kind: `TOOLTIP_UNIT_LEVEL`, `_RACE`, `_TYPE` or `_RACE_TYPE`. The race of a creature is its creature type; the race of a player is the race that `UnitRace` gives.
- [ ] Kind: `CORPSE` for a dead unit, else `PLAYER` for a player, `BOSS` for a world boss, `ELITE` for an elite or rare elite creature.
- [ ] The level is `??` for a world boss. INFERRED: also for an enemy 10 or more levels above the player.
- [ ] The class row has the specialization of the player before the class (`TOOLTIP_UNIT_SPEC_CLASS`). Another player has the class only (`TOOLTIP_UNIT_CLASS`). A creature has no class row. Forever has no specializations to choose from, so there the row has only the class.
- [ ] INFERRED: the faction row comes after the class, for players only.
- [ ] `PVP_ENABLED` comes after the faction of a player or a group member with PvP on.
- [ ] The last row is `THREAT_TOOLTIP` with type 7 and `threatLevel` (the status 0 to 3) when the player has threat on the unit. INFERRED: the percentage is the scaled one of `UnitDetailedThreatSituation`, as on the stock target frame.
- [ ] A token without a unit gives no value (clean room answer 238).

Not shown, because the state does not have the facts: resurrection, skinning and quest rows.
