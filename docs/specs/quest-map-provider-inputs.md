# Quest map provider inputs

Retail 12.1.5.70783 and Forever 1.60.1.70707 use these queries in the original world map, campaign text, and task tooltip. The simulator reads supplied world-state observations; supplying data does not complete quests, award credit, or change the tracked filter.

## What it must do

- [ ] A map request makes that map's supplied quest-line rows available. Publish `QUESTLINE_UPDATE(false)` when a request first makes supplied rows available; reuse that local response until the host replaces the snapshot. **INFERRED** (R88h143): local cache and event behavior; this does not emulate network timing.
- [ ] `GetQuestLineInfo` returns a fresh `QuestLineInfo` for the supplied quest and optional map, or nil. `displayableOnly` excludes rows that the host marked non-displayable. The available and force-visible queries read the map's projected rows. **INFERRED** (R88h143): omitted map takes the first matching row in supply order.
- [ ] `GetQuestLineQuests` returns the supplied quest IDs in order. `IsComplete` reports the separate completion result that the host supplied for that line. A missing line has no quests and is not complete. **INFERRED** (R88h143).
- [ ] `QuestLineIgnoresAccountCompletedFiltering` reports the supplied exemption for the map and line. `IsTrackingAccountCompletedQuests` reads the live `minimapTrackedInfov4` mask. **VERIFIED (R88h139, Retail 70688 and Forever 70707):** the Account Completed Quests mask value is 2097152; its live bit, not a separate setting, controls the native query. Applying the same rule to Retail 70783 is **INFERRED**.
- [ ] `GetDragonridingRacesForMap` returns race POI IDs in supply order for the exact map, and `GetAreaPOIInfo` can resolve the matching positions. `GetInvasionForUiMapID` returns the active invasion ID supplied for the exact map, or nil. `GetActiveThreatMaps` returns the active map IDs in supply order, or no values when there are none. **INFERRED** (R88h143).
- [ ] `IsQuestCriteriaForBounty` checks the exact supplied bounty-to-quest relation. `GetQuestProgressBarInfo` returns the supplied percentage for a progress-bar objective, or no values without that objective type or percentage. **INFERRED** (R88h143).

- [ ] Retail and Forever reward tooltips read `{totalXP, baseXP}` from the host's quest record. The selected `Blizzard_FrameXMLUtil/Mainline/QuestUtils.lua:771–772` takes both return values from `GetQuestLogRewardXP` and compares `baseXP` numerically before displaying it. **INFERRED:** nil uses the current selected quest; a missing record returns `(0, 0)`.

## How it works

- [Consumer selection and RED proof](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `src/c_api/quest_map_observations.rs` — host observations and map, minimap, and task queries.
- `src/c_api/quest_map_observations/quest_line.rs` — quest-line catalog and map request/cache.
- `src/c_api/c_area_poi_info.rs` — resolves supplied race-position records alongside area POIs.

## Tests asserting this spec

- `tests/api_gaps_46_consumers.rs` covers original map overlays, race pins, quest offers, chapter text, task-hover progress bars, and bounty highlights.

## Known gaps (current cycle)

- [ ] Native response timing, default data content, race eligibility and broader display filtering remain UNKNOWN without native evidence.

## Out of scope

- Server-side progress, world event scheduling, invasion details, and native service traffic.
