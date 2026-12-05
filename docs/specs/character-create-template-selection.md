# Character-create template selection

- VERIFIED: Retail `Blizzard_CharacterCreate.lua:1407–1424` and Forever `Camelot/Blizzard_CharacterCreate.lua:1541–1558` select a faction for a neutral race when either `C_CharacterCreation.IsUsingCharacterTemplate()` or `IsForcingCharacterTemplate()` is true; their Glue TOCs select these files.
- INFERRED: the two Glue queries read independent host-supplied current and mandatory template decisions. Both default false in the prior offline scenario. The caller, not the simulator, decides the faction. Other profiles retain the old fallback.
- UNKNOWN: native template availability, forced template lifecycle and the source of both decisions; no matching generated declaration was found in the two pinned catalogs.
