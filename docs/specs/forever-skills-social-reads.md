# Forever skills and social reads

The original Forever Skills pane shows glancing outcomes. The original Friends frame uses a separate host setting to decide whether to explain why the raid tab is disabled.

## What it must do

- [ ] **VERIFIED (Forever 70707 declarations):** `PlayerScriptDocumentation.lua:467,485` declares two numeric glancing results that become secret when unit stats are restricted. The original Camelot `SkillsFrame.lua:262–292` supplies effective weapon rank and boss defense skill, and formats whole percentages.
- [ ] **INFERRED:** Select the host's glancing observation by weapon and defense skill. An unsupplied pair or omitted weapon skill projects zero in the empty combat scenario. Native formulas and nil selection remain UNKNOWN.
- [ ] **VERIFIED:** `PlayerScriptDocumentation.lua:1738` declares `ShouldDisplayStoryModeTooltipInSocialFrame`. The Camelot `FriendsFrame.lua:408–423` decides whether to add a hover explanation separately from disabling the tab.
- [ ] **INFERRED:** The tooltip query reads the supplied world flag. The default suppresses the tooltip without overriding the original tab's story difficulty rule.

## How it works

- [Original consumer selection](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `src/lua_api/globals/real/global_observations.rs` — Forever query publication.
- `src/lua_api/state_types/character_world.rs` — host glancing observations and social tooltip policy.

## Tests asserting this spec

- `tests/forever_startup_services.rs` — original Skills rows and raid-tab hover behavior.

## Known gaps (current cycle)

- [ ] UNKNOWN: native glancing computation and native social tooltip policy.

## Out of scope

- Combat damage simulation and discovery of server-side rules.
