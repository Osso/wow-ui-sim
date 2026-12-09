# Mythic+ score links

## What it must do

- [ ] Retail `C_ChallengeMode.GetMapScoreInfo()` returns the ordered, supplied display score rows. Each row includes the challenge map ID, level, numeric timed-completion indicator, score and name. Without rows it returns an empty table.
- [ ] Retail `C_MythicPlus.GetSeasonBestMythicRatingFromThisExpansion()` returns the supplied best expansion-local score and season number. With neither a supplied best nor supplied map rows, it returns no values. **INFERRED simulator policy:** when supplied map rows are shareable but there is no previous best, numeric zeros keep both historical link fields in place; chat shows no Previous High line.
- [ ] `A_Admin.SetMythicPlusScoreLinks(json)` replaces both data sets together. Do not infer a previous season's score from current weekly results.

**VERIFIED:** Retail `ChallengeModeInfoDocumentation.lua:144–151`, `MythicPlusInfoSharedDocumentation.lua:37–45` and `MythicPlusInfoDocumentation.lua:188–196` declare the shape. `Blizzard_UIPanels_Game_Mainline.toc:53` includes `Mainline/ItemRef.lua:155–164,302–309`, which projects both score sets into the dungeon score link. **INFERRED:** supplied-state replacement and empty-array behavior. **VERIFIED (R88h242, Retail 70688 stock Lua):** the tooltip omits Previous High for a numeric zero score, not a missing field. Native score calculation, map ordering and the absent-best getter tuple are UNKNOWN.

## Tests

- `tests/player_actions_consumers.rs`: original dungeon score link encodes two distinct score snapshots.
- `tests/ui_fix_68.rs`: the original score button inserts links for two current runs; General chat shows the right dungeon and level with and without a supplied previous high.
