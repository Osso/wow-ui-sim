# Character creation background model

- VERIFIED (consumer): Retail `Blizzard_CharacterCreate.toc:2–6` selects `Blizzard_CharacterCreate.lua:378–389`; Forever `Blizzard_CharacterCreate.toc:2–10` selects `Camelot/Blizzard_CharacterCreate.lua:475–486`. Both original methods prefer a positive fixed game-rule ID, otherwise query `C_CharacterCreation.GetCreateBackgroundModel()` and store a changed ID in `bgModelID`.
- INFERRED: the query reads a host-supplied background model ID. No supplied ID retains the prior simulator default of zero; the simulator does not choose a native asset ID. Other profiles retain their existing behavior.
- UNKNOWN: native asset lookup and missing-ID behavior. No pinned generated declaration was found. This contract is selection metadata, not 3D rendering.
