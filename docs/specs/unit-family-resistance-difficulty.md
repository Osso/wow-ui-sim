# Pet family, resistances, creature difficulty and free-for-all flag

Unit queries that stock frames show, from the supplied state of the host.

## What it must do

- [ ] `UnitCreatureFamily("pet")` gives the name and the ID of the family that `A_Admin.SetPet({ ..., creatureFamilyID })` supplies; Wrath gives only the name. Without a family, and for each other unit, it gives nil. An unknown ID is an error of `SetPet`. Consumers: `PetPaperDollFrame.lua`, `PetStable.lua`, `Cata/Blizzard_TalentUI.lua:633`.
- [ ] `UnitCreatureType(unit)` gives the name and the ID of the creature type for each unit token; Wrath gives only the name. The target and the focus have the type of their record, the pet the one of `A_Admin.SetPet({ ..., creatureTypeID })`, and INFERRED: a player is a Humanoid. A unit that does not exist, and a pet without a supplied type, give nil. An unknown ID is an error of `SetPet`. The unit tooltip reads the same value.
- [ ] `C_CreatureInfo.GetCreatureTypeIDs` and `GetCreatureTypeInfo` (`id`, `name`) give the enUS `CreatureType` rows of the client (VERIFIED: tables of Retail, PTR, Forever, Mists, Wrath and Era; INFERRED: Anniversary has those of Era). An unknown ID gives no value.
- [ ] `UnitLevel("pet")` on Retail and PTR is the level of the player. INFERRED: on the other clients a pet gains its own levels, so there the supplied level counts.
- [ ] `C_CreatureInfo.GetCreatureFamilyIDs` and `GetCreatureFamilyInfo` give the enUS `CreatureFamily` rows of the client. INFERRED: Wrath has the names of Mists.
- [ ] `UnitResistance("player", school)`: school 0 is the armor of the unit. For the others the equipped items give the bonus (`ItemValueTable::row_resistances`; only Era, Anniversary, Wrath and three items of Mists have such rows). INFERRED: on Era, Anniversary and Forever Dwarf (frost), Gnome (arcane), Night Elf and Tauren (nature) and Undead (shadow) have a base of 10. The results are base, total, positive, negative; on Forever base, real, effective, bonus (`Camelot/PaperDollFrame.lua:718`). The results are never secret: the API documentation has no entry for this function, so a rule is UNKNOWN.
- [ ] `C_PlayerInfo.GetContentDifficultyCreatureForPlayer` uses the bands of the [quest difficulty](forever-quest-difficulty.md) with the level of the unit. INFERRED: level -1 is Impossible, and an absent unit is Fair. The target frame colors the level of an enemy with it.
- [ ] INFERRED: `UnitIsPVPFreeForAll` is true for the player and the group members while the zone type of `A_Admin.SetZonePVP` is `arena`. A change sends `UNIT_FACTION` for each of them, and the frames show the free-for-all icon.

## Not modeled

- Resistances from auras, and resistances of a pet or of another unit: 0.
- Resistance stats of Forever items: the item tables of this project have no such rows.
- `UnitInOtherParty(unit)`: **VERIFIED (clean-room 670, Retail and Forever):** true when the unit cannot see your party chat because it is in an instance group. The value comes from the group model: a member of your group who is in an instance group while you are not (INFERRED for a shared instance group). `A_Admin.SetUnitInOtherParty(unit, inOtherParty)` changes the instance membership of the unit; on Forever `SetUnitGroupMembershipObservation` does too. `UNIT_OTHER_PARTY_CHANGED` comes with the token of each unit whose value changes (INFERRED). The stock party frame then shows `NotPresentIcon`.
- `GetUnitHealthModifier` and `GetUnitPowerModifier` give `A_Admin.SetUnitModifiers(unit, health, power)`; without it 0 on the modern clients and 1 on the other ones.

Tests: `tests/unit_family_resistance_difficulty.rs`, `tests/c_system_api.rs`.
