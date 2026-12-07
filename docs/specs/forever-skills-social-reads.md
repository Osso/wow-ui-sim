# Forever skills and social reads

The original Forever Skills pane shows glancing outcomes. The original Friends frame uses a separate host setting to decide whether to explain why the raid tab is disabled.

## What it must do

- [ ] **VERIFIED (Forever 70707 declarations):** `PlayerScriptDocumentation.lua:467,485` declares two numeric glancing results that become secret when unit stats are restricted. The original Camelot `SkillsFrame.lua:262–292` supplies effective weapon rank and boss defense skill, and formats whole percentages.
- [ ] **VERIFIED (R88h202):** Chance uses a level-capped weapon skill. Penalty uses the same cap in ordinary mode and uncapped skill in adjusted mode. In both calculations, the omitted skill uses the player's base and modifier, and an absent player produces zero.
- [ ] **INFERRED (scenario):** Use the supplied mode bit and class field; do not infer affected classes or the name of the native mode switch. The default scenario does not enable the adjustment. Exact native secrecy conditions outside the declaration remain UNKNOWN.
- [ ] **VERIFIED:** `PlayerScriptDocumentation.lua:1738` declares `ShouldDisplayStoryModeTooltipInSocialFrame`. The Camelot `FriendsFrame.lua:408–423` decides whether to add a hover explanation separately from disabling the tab.
- [ ] **VERIFIED (R88h202):** The query reads a stored flag and does not compute raid difficulty. **INFERRED:** The simulator defaults the supplied world flag to false. The host can enable it without changing the original tab's story difficulty rule.

## How it works

- [Original consumer selection](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `src/lua_api/globals/real/global_observations.rs` — Forever query publication.
- `src/lua_api/globals/real/glancing.rs` — chance and penalty formulas from R88h202.
- `src/lua_api/state_types/character_world.rs` — host glancing observations and social tooltip policy.

## Tests asserting this spec

- `tests/forever_startup_services.rs` — original Skills rows and raid-tab hover behavior.

## Known gaps (current cycle)

- [ ] UNKNOWN: which builds and classes enable the adjusted glancing branch and what sets the social tooltip flag in each live game mode.

## Out of scope

- Combat damage simulation and discovery of server-side rules.
