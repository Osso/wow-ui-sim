# Character-create beginner mode

- VERIFIED: the Retail `Blizzard_CharacterCreate.toc` selects `Blizzard_CharacterCreate.lua:502–571`; the Forever TOC selects `Camelot/Blizzard_CharacterCreate.lua:599–674`. `SetMode` shows `NewPlayerTutorial` in customization mode only when `C_CharacterCreation.UseBeginnerMode()` is true.
- INFERRED: the Glue getter returns the host-supplied `SimState.character_create_beginner_mode` decision. The default false preserves the previous scenario, not a native policy. The Game screen does not publish this modeled Glue getter. Older profiles retain their prior fallback.
- UNKNOWN: native account eligibility and change lifecycle; neither pinned generated API catalog declares the getter.
