# Mythic+ score links

## What it must do

- [ ] Retail `C_ChallengeMode.GetMapScoreInfo()` returns the ordered, supplied display score rows. Each row includes the challenge map ID, level, numeric timed-completion indicator, score and name. Without rows it returns an empty table.
- [ ] Retail `C_MythicPlus.GetSeasonBestMythicRatingFromThisExpansion()` returns the supplied best expansion-local score and season number. Without a supplied best season it returns no values.
- [ ] `A_Admin.SetMythicPlusScoreLinks(json)` replaces both data sets together. Do not infer a previous season's score from current weekly results.

**VERIFIED:** Retail `ChallengeModeInfoDocumentation.lua:144–151`, `MythicPlusInfoSharedDocumentation.lua:37–45` and `MythicPlusInfoDocumentation.lua:188–196` declare the shape. `Blizzard_UIPanels_Game_Mainline.toc:53` includes `Mainline/ItemRef.lua:155–164,302–309`, which projects both score sets into the dungeon score link. **INFERRED:** supplied-state replacement and empty-array behavior. Native score calculation, map ordering and absent-season link behavior are UNKNOWN.

## Tests

- `tests/player_actions_consumers.rs`: original dungeon score link encodes two distinct score snapshots.
