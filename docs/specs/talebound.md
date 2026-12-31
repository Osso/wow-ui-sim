# Talebound (PTR)

The game mode "WoW Hack" of PTR 12.1.7: scribe classes, tale runs, the experience bar and the character values. Consumers: `Blizzard_ScribeUI`, `Blizzard_WoWHackCharacterUI`, `Blizzard_DelvesDifficultyPicker`, `GameModeExpBar.lua`, `Blizzard_ScenarioCharacterStats.lua`. Points without a label are VERIFIED by clean-room answer 646.

## What it must do

- [ ] `C_ScribeUI.GetClassInfoFromClassID(classID)` gives `className`, `classDescription`, `classTextureAtlasName` and `traitTreeID` for each row of `ChrSpecialization`, and nil for 0 or an unknown row. The Witch (1496) has the tree 1167, the Slayer (1497) 1171, and each other row has 1172 and the atlas of the Inquisitor. `Enum.ScribeClassID.None` is 1492, "Traveler", with an empty description.
- [ ] `SetCurrClassID(classID)` raises an error for an ID outside `Enum.ScribeClassID`. A change is a request: `GetCurrClassID()` changes and `SCRIBE_CLASS_CHANGED(classID)` comes with the answer of the server, on a later frame. The current class sends nothing. INFERRED: the class is 0 outside WoW Hack and 1492 at the start of WoW Hack, and outside WoW Hack the server does not answer.
- [ ] `C_GameModeExpBar` gives the supplied level and XP only in WoW Hack, else 0. The maximum XP is at least 1, and 1 at level 0. A new supply sends `GAME_MODE_EXP_BAR_DATA_UPDATED`.
- [ ] `C_DelvesUI.HasActiveTale()` and `GetActiveTieredEntranceProgress()` give the supplied run. `RequestClearActiveTale()` changes nothing before the answer of the server, and without a run it sends nothing. INFERRED: the server ends the run and `TALE_RUN_CLEAR_RESULT(true)` comes.
- [ ] `C_WoWHackCharacterStats.GetStatPointsBySpellID(spellID)` gives the supplied points as a whole number and `C_WoWHackAppearance.GetPlayerAuraSpellVisualKitIDs()` the supplied kits, only in WoW Hack; else 0 and an empty list. `GetMeleeHitChanceTakenModifier()` gives the supplied value, 0 without it. INFERRED: it is secret while the unit stats are.

## What it does not do

- `RequestClearActiveTale()` does not test the open entrance (the client needs the GUID of the interaction).
- No curve gives the maximum XP; the host supplies it.
- No talent nodes for the trees 1167, 1171 and 1172.
- No aura gives the stat points, the visual kits or the hit chance by itself; `docs/admin-api/talebound.md` has the inputs.
