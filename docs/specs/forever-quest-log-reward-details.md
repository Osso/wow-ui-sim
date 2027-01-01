# Forever quest-log reward details

The original Camelot quest log uses the Mainline reward panel. The reward panel must open from a quest row and use the rewards of that row.

## What it must do

- [ ] Clicking a quest with a supplied item reward opens its details and displays that quest's item and quantity. Without a quest ID, `GetNumQuestLogRewards` and `GetQuestLogRewardInfo` use the selected Forever quest. The original reward item callback reads the item ID in the sixth result (`Mainline/QuestInfo.lua:522–554,632`).
- [ ] INFERRED (R88h145): `ProcessQuestLogRewardFactions()` takes no arguments and returns no values. It replaces the prepared list with the selected quest's supplied faction rewards, or clears the list when there are none.

## How it works

- [Quest log and objectives](../wiki/systems/quest-log-objectives.md)
- Forever 70707 `Blizzard_UIPanels_Game.toc:100,103,174–178` selects `Mainline/QuestInfo.lua:640`. This call grounds the global's publication; the generated API documentation does not declare it.

## Implementation inventory

- `crates/sim-quests/src/lua_api/globals/quest_surface/reward_factions.rs` prepares the selected quest's faction rewards.
- `src/lua_api/globals/quest_surface/handlers.rs` selects the Forever quest for legacy reward item reads.

## Tests asserting this spec

- `tests/forever_quest_log_reward_details.rs` clicks two original quest rows with distinct rewards.

## Out of scope

- Native faction-reward modifiers, caps, and award delivery.
- New legacy faction-reward readers on Forever.
