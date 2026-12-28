# LFG completion rewards

## What it must do

- [ ] Retail `GetLFGCompletionReward()` returns the received completion snapshot, including the count of rewards and base/variable money and experience. Missing completion returns no values.
- [ ] `GetLFGCompletionRewardItem(index)` reads the one-based item or currency reward, including texture, quantity, bonus, name, quality, ID and object type. Missing index returns no values.
- [ ] `GetLFGCompletionRewardItemLink(index)` returns the corresponding received link, or no values for an absent index.
- [ ] `A_Admin.SetLfgCompletionReward(json)` replaces the entire completion snapshot (`null` clears it). Completion is independent of prospective dungeon rewards; it does not grant money or items.
- [ ] Mists has the same functions and the same host input. INFERRED: the stock `Classic/AlertFrames.lua:599-627` reads the same results. Era and Anniversary do not have them yet, although their shared files name them.

## Evidence

**VERIFIED:** the selected Retail `Blizzard_FrameXML.toc:48` includes `[Family]/AlertFrames.lua`; `Mainline/AlertFrames.lua:505–515,747–777` projects these values into the original alert. `Blizzard_IslandsPartyPoseUI.toc` selects `Blizzard_IslandsPartyPoseUI.lua:4–36`, which reads the remaining item fields. No generated declaration was found in the pinned Retail generated documentation. **INFERRED:** the received completion snapshot and absence behavior. Native default values and snapshot lifecycle are UNKNOWN.

## Tests

- `tests/mists_scenario_state.rs`: the stock Mists completion alert.
- `tests/player_actions_consumers.rs`: original alert builds two distinct received reward projections.
