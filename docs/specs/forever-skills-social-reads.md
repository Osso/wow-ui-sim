# Forever skills and social reads

The original Forever Skills pane shows glancing outcomes. The original Friends frame uses a separate host setting to decide whether to explain why the raid tab is disabled.

## What it must do

- [ ] **VERIFIED (Forever 70707 declarations):** `PlayerScriptDocumentation.lua:467,485` declares two numeric glancing results that become secret when unit stats are restricted. The original Camelot `SkillsFrame.lua:262–292` supplies effective weapon rank and boss defense skill, and formats whole percentages.
- [ ] **VERIFIED (R88h202):** Chance uses a level-capped weapon skill. Penalty uses the same cap in ordinary mode and uncapped skill in adjusted mode. In both calculations, the omitted skill uses the player's base and modifier, and an absent player produces zero.
- [ ] **INFERRED (scenario):** Use the supplied mode bit and class field; do not infer affected classes or the name of the native mode switch. The default scenario does not enable the adjustment. Exact native secrecy conditions outside the declaration remain UNKNOWN.
- [ ] **VERIFIED:** `PlayerScriptDocumentation.lua:1738` declares `ShouldDisplayStoryModeTooltipInSocialFrame`. The Camelot `FriendsFrame.lua:408–423` decides whether to add a hover explanation separately from disabling the tab.
- [ ] **VERIFIED (R88h202):** The query reads a stored flag and does not compute raid difficulty. **INFERRED:** The simulator defaults the supplied world flag to false. The host can enable it without changing the original tab's story difficulty rule.

- [ ] **VERIFIED (Forever 70707):** `Blizzard_SocialUIShared.toc:2–3,10` selects `SocialUIUtil.lua:41–59`. `BattleNetDocumentation.lua:272–285` declares the tag-policy query. The original UI filters its interest and role catalogs once on load.
- [ ] **INFERRED:** The host supplies supported game-type tags separately from the Battle.net account flag. No supplied tags means an empty catalog. **UNKNOWN:** The live policy for each game type.
- [ ] **VERIFIED (Forever 70707):** `Blizzard_UnitPopupShared.toc:5–10` selects the character friend menu at `UnitPopupSharedButtonMixins.lua:2386–2400`. `UnitDocumentation.lua:2350–2363` declares the legacy realm query. **INFERRED:** The query compares the realm components of the resolved player GUIDs. **UNKNOWN:** Native treatment of connected realm groups.

## How it works

- [Original consumer selection](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `src/lua_api/globals/real/global_observations.rs` — Forever query publication.
- `src/lua_api/globals/real/glancing.rs` — chance and penalty formulas from R88h202.
- `crates/sim-base/src/lua_api/state_types/character_world.rs` — host glancing observations and social tooltip policy.

## Tests asserting this spec

- `tests/forever_startup_services.rs` — original Skills rows and raid-tab hover behavior.

## Known gaps (current cycle)

- [ ] UNKNOWN: which builds and classes enable the adjusted glancing branch and what sets the social tooltip flag in each live game mode.

## Out of scope

- Combat damage simulation and discovery of server-side rules.
