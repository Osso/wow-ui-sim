# Allied race information

`C_AlliedRaces.GetRaceInfoByID` feeds the allied race window (`Blizzard_AlliedRacesFrameUI.lua`, `LoadRaceData`).

- [ ] VERIFIED (`AlliedRace` table, 12.1.5.70783): each race has its client race ID, display IDs, crest, background and banner color. Earthen has two IDs, 84 and 85. Dark Iron Dwarf has the Earthen background since 11.0.7.
- [ ] Only Retail and PTR have races here. VERIFIED: WoW Forever 1.60.1.70707 and Mists 5.5.4.70268 have no `AlliedRace` table. INFERRED for Era, Anniversary and Wrath. On these clients both functions give nothing.
- [ ] INFERRED: `achievementIds` is the two unlock columns of the table without 0 and repeats.
- [ ] VERIFIED (`ChrRaceRacialAbility`, equal in 12.1.5.70783 and 12.1.7.71238): names, descriptions, icons and order of the racial abilities. `tools/gen_allied_race_abilities.py` writes them to `data/blizzard/allied-races/racial-abilities.json`.
- [ ] INFERRED: `GetAllRacialAbilitiesFromID` gives the long description (`Description_lang`). `AlliedRaceRacialAbility`, the table of this window up to 8.0.1, has that text and no short one. Character creation uses the short one.
- [ ] VERIFIED (`AchievementDisplayFrame.lua`): the Blizzard Lua makes the rows of "To unlock this race:" and the height of their area. The race text starts below it. No simulator code replaces `AchievementDisplayMixin`.

Tests: `tests/c_allied_races_globals.rs`, `tests/allied_race_window.rs`.
