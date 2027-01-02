# Zone story lookup

`C_QuestLog.GetZoneStoryInfo` supplies the achievement and story-map pair used by the original zone-story header and tooltip on Retail, PTR and WoW Forever. The pairs of Retail and PTR come from the client table `ZoneStory`; that table is empty on Forever.

## What it must do

- [x] Return the supplied `(achievementID, storyMapID)` pair of a `uiMapID`, else the row of the map for the faction of the player (2 is the Alliance, 3 the Horde: INFERRED from the rows); return no values when there is none.
- [x] Accept explicit positive integer IDs through `A_Admin.SetZoneStoryInfo(uiMapID, achievementID, storyMapID)`.

## How it works

- [C API architecture](../wiki/systems/c-api.md) (implementation flow).

## Implementation inventory

- `src/c_api/c_quest_log.rs` — query and admin input.
- `crates/sim-base/src/lua_api/state/sim_state.rs` — supplied map-story relations.
- `src/lua_api/state.rs` — empty initial state.
- `tools/gen_zone_stories.py` — `data/blizzard/zone_stories.tsv` from the client table.

## Tests asserting this spec

- `tests/zone_story_consumer.rs` — supplied relations through the original Blizzard header and tooltip; the story of a zone from the table.

## Known gaps (current cycle)

- [ ] In the Forever headless integration fixture, the original tooltip consumes title and achievement progress but cannot finish its display because frame geometry is unresolved; Retail completes the tooltip path.
