# Talebound (PTR)

The game mode "WoW Hack" of PTR 12.1.7: scribe classes, tale runs, the experience bar and the character values. Consumers: `Blizzard_ScribeUI`, `Blizzard_WoWHackCharacterUI`, `Blizzard_DelvesDifficultyPicker`, `GameModeExpBar.lua`, `Blizzard_ScenarioCharacterStats.lua`. Clean-room question 646 is open for the points marked INFERRED.

## What it must do

- [ ] `C_ScribeUI.GetClassInfoFromClassID(classID)` gives `className`, `classDescription`, `classTextureAtlasName` and `traitTreeID`. VERIFIED: the values of `Enum.ScribeClassID` are IDs of `ChrSpecialization` (class 15, Traveler), and name and description are its columns. INFERRED: the atlas (`talebound-vendor-scribe-background-<name>`), the trees 1169 to 1171 (the three trees of trait system 42) and their order. INFERRED: another ID, also `None`, gives nil.
- [ ] `SetCurrClassID(classID)` changes `GetCurrClassID()` and sends `SCRIBE_CLASS_CHANGED(classID)`. INFERRED: at once, without the activation cast of the client; the same or an unknown class changes nothing and sends nothing.
- [ ] `C_GameModeExpBar` gives the supplied level, XP and maximum XP, 0 without them. A new supply sends `GAME_MODE_EXP_BAR_DATA_UPDATED`.
- [ ] `C_DelvesUI.HasActiveTale()` and `GetActiveTieredEntranceProgress()` give the supplied run. `RequestClearActiveTale()` ends it and sends `TALE_RUN_CLEAR_RESULT(success)`; INFERRED: `false` without a run.
- [ ] `C_WoWHackCharacterStats.GetStatPointsBySpellID(spellID)`, `C_WoWHackAppearance.GetPlayerAuraSpellVisualKitIDs()` and `GetMeleeHitChanceTakenModifier()` give the supplied values. INFERRED: 0, an empty list and 0 without them. The last one is secret while the unit stats are.

## What it does not do

- No talent nodes for the trees 1169 to 1171.
- No aura gives the stat points, the visual kits or the hit chance by itself; `docs/admin-api/talebound.md` has the inputs.
