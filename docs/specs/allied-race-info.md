# Allied race information

`C_AlliedRaces.GetRaceInfoByID` feeds the allied race window (`Blizzard_AlliedRacesFrameUI.lua`, `LoadRaceData`).

- [ ] VERIFIED (`AlliedRace` table, 12.1.5.70783): each race has its client race ID, display IDs, crest, background and banner color. Earthen has two IDs, 84 and 85. Dark Iron Dwarf has the Earthen background since 11.0.7.
- [ ] INFERRED: `achievementIds` is the two unlock columns of the table without 0 and repeats.
- UNKNOWN: the source of `GetAllRacialAbilitiesFromID`. Kul Tiran (32) and Haranir (86, 91) have the names and icons of their racial spells (`SkillLineAbility`, 12.1.5.70783).

Test: `tests/c_allied_races_globals.rs`.
