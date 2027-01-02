# Garrison state

`C_Garrison` reads and changes one garrison state. Plan and order of the groups: followers with abilities, missions, buildings, work orders, recruiter.

## Clients

- [ ] Retail and PTR have the client tables of followers and abilities (`Garr*`), with the same rows in 12.1.5.70783 and 12.1.7.70493. VERIFIED: the generator compares them and stops when they differ.
- [ ] Forever (1.60.1.70707) has none of these tables in the table export; its functions follow clean-room answer 523. Mists does not register `C_Garrison` (answer 385). INFERRED for Wrath, Era and Anniversary: they have none, because the garrison came with a later expansion.

## Follower catalogue

- [ ] `tools/gen_garrison_followers.py` writes `crates/sim-data/data/blizzard/garrison_followers.tsv`; its help lists the columns. `tools/garrison_rows.py` and `crates/sim-data/src/garrison_rows.rs` are the writer and the reader of all garrison catalogues. `sim_data::garrison_followers::CATALOGUE` reads it once, on first use.
- [ ] A follower has a side for the Horde and one for the Alliance: creature, name, race, class, icon, source text and abilities. Faction index 0 is the Horde. VERIFIED: follower 159 is an Elemental Shaman with Hex for index 0 and a Marksmanship Hunter with Counter Shot for index 1.
- [ ] The name of a follower is the name of its creature in the table `Creature`. INFERRED: `GarrFollower` has no name column.

## Mission catalogue

- [ ] `tools/gen_garrison_missions.py` writes `garrison_missions.tsv`: missions with their texts, costs, times and chances, their encounters, and the mechanics of the encounters. `sim_data::garrison_missions::CATALOGUE` reads it on first use.
- [ ] An encounter of a mission is one encounter or an encounter set, never both (VERIFIED in the rows). Which member of a set a mission gets comes from the server (INFERRED).
- [ ] Encounters that no mission uses are left out. The table export has no `GarrMissionReward`; INFERRED: the rewards of a mission come from the server.

## Building catalogue

- [ ] `tools/gen_garrison_buildings.py` writes `garrison_buildings.tsv`: buildings, the plots that they fit on, specializations, and the plots and the map of each site level. `sim_data::garrison_buildings::CATALOGUE` reads it on first use.
- [ ] A building has a name and a texture kit for each faction: building 8 is the War Mill of the Horde and the Dwarven Bunker of the Alliance.

## Work-order catalogue

- [ ] `tools/gen_garrison_shipments.py` writes `garrison_shipments.tsv`: containers and their orders. `sim_data::garrison_shipments::CATALOGUE` reads it on first use.
- [ ] The cost of an order is the items and currencies that its spell takes (`SpellReagents`, `SpellReagentsCurrency`). INFERRED: the order rows have no cost columns.

## Followers

Evidence: answer 523-A. The rows are VERIFIED unless a line says INFERRED or UNKNOWN. Code: `src/c_api/c_garrison_followers/`; host input: `A_Admin.AddGarrisonFollower`.

- [ ] Retail, PTR and Forever register the functions. Forever has no catalogue, so each read gives its absent result. The player has no follower until the host adds one.
- [ ] A number names a `GarrFollower` row, a text an owned follower: `0x` and 16 hexadecimal digits. The client writes upper-case digits and reads either case; any other text names nobody. The getters of level, experience, quality, name and status raise an error without the owned follower.
- [ ] The average item level is the sum of the weapon and armor levels, halved toward zero.
- [ ] `SetFollowerFavorite` never changes a follower: it refuses each valid ID text and finds nobody for any other text.
- [ ] INFERRED: the name is the title of the row, else the name of the creature. A class without a name for the gender uses its plain name.
- [ ] INFERRED flags: a class with bit 0 is a troop. A covenant follower (type 123) without bit 0 of its row is an automatic troop, and one of quality 5 is a soulbind. An ability has bit 0 for a trait, bit 6 for a temporary one, bit 9 for a specialization and bit 10 for an empty equipment slot.
- [ ] INFERRED: height and scale are 1. The records omit the slot sound and the health and role of covenant combat, which the rows do not have.
- [ ] INFERRED: a follower is at its highest level when no experience row names the next one; from there the experience counts for the next quality.
- [ ] INFERRED: an inactive follower and a troop do not count as active. Taking a follower back costs the activation price and the one use of the day; putting it aside is free. A follower that works or is on a mission can do neither, and one on a mission cannot be removed.
- [ ] INFERRED: a building takes a follower that has the ability of the building and nothing else to do; it replaces the one that works there. `GARRISON_BUILDING_UPDATE(buildingID, plotInstanceID)` follows.
- [ ] INFERRED: no published row names a zone-support ability, so `GetFollowerZoneSupportAbilities` gives nothing.
- [ ] UNKNOWN: the rate limits of the requests and the bonus of the barracks to the follower limit; the simulator has none.

## Missions

Evidence: answer 523-B. The rows are VERIFIED unless a line says INFERRED or UNKNOWN. Code: `crates/sim-quests/src/c_api/c_garrison_missions/`; host input: `A_Admin.SetGarrisonMissions`.

- [ ] The host supplies the missions of the player. The mission row adds cost, type, position, environment and enemies. Supplied enemies win over the ones of the row. A read of a mission that the player does not have gives nothing, except `GetMissionSuccessChance`, which gives 0.
- [ ] INFERRED: an encounter set gives its first member.
- [ ] INFERRED chance: the base chance, plus the rest up to 100 in proportion to what the followers bring. Each follower counts 100 at the level of the mission, each counter its weight at the bias of the follower, and each mechanic asks for its factor. Traits add their effect. The chance at the start stays with the mission.
- [ ] INFERRED: the bias is the level of the follower against the mission, divided by the level range of the follower type; at the highest level the item level counts too. The follower with the mentor ability lifts the others to its own level.
- [ ] INFERRED effect actions, from the texts of the abilities: 0 counter, 2 success, 4 experience, 8 currency and gold, 17 duration, 18 mentor, 23 success against a mechanic, 27 troops die, 29 bonus loot, 35 troops recover, 39 cost. A threat without a counter applies the effects of its own ability.
- [ ] INFERRED: the chance ends at 100, or at 200 for a follower type with flag bit 1.
- [ ] INFERRED mission flags: 0x1 rare, 0x2 elite, 0x4 exhausting, 0x8 always fails, 0x10 combat ally or zone support.
- [ ] INFERRED: a mission starts when it is offered, its cost is paid, its named followers are there and the party is full (follower types 1 and 2) or has one champion (other types). A refused start changes nothing and sends no event.
- [ ] INFERRED: a follower joins when its type fits, a place is free, and it is not inactive, exhausted, at work or on a mission. It cannot leave a started mission.
- [ ] INFERRED: the simulated server answers at once. `MarkMissionComplete` completes a mission whose time is over, and `MissionBonusRoll` gives the rewards and frees the followers. A mission succeeds at any chance above 0, so a run gives the same result each time. A reward that does not fit in the bags waits with the mission.
- [ ] INFERRED: a combat ally comes back at any time, without a reward.
- [ ] INFERRED: champions get the experience of a success. A troop with vitality loses 1 on each mission, or all of it by a lethal threat, and leaves at 0.
- [ ] INFERRED: `GetMissionTimes` has no travel time, because the rows have none.
- [ ] The simulated server starts no bonus area, so `GetAllBonusAbilityEffects` gives an empty list for a known type. `CastSpellOnMission` gives false, because no spell that waits for a target takes a mission.
- [ ] UNKNOWN: the display of an enemy (0) and the rate limits of the requests (none).

## Buildings

Evidence: answer 523-C. The rows are VERIFIED unless a line says INFERRED or UNKNOWN. Code: `src/c_api/c_garrison_landing_page/{architect,buildings}.rs`; host input: `A_Admin.SetGarrisonArchitectSnapshot`.

- [ ] Retail, PTR and Forever register the functions of `buildings.rs`. Forever has no catalogue, so each building read gives its absent result.
- [ ] A building with an ID of the snapshot has the values of the snapshot; each other one comes from the catalogue. `GetBuildingInfo` has 17 results, `GetOwnedBuildingInfo` 25, `GetBuildingUpgradeInfo` 10; an unknown building or an empty plot gives nothing.
- [ ] The next level is the row with the same garrison type and building type.
- [ ] The two lists of specializations are empty. `GetBuildingSpecInfo`, `SetBuildingSpecialization` and `GetBuildingLockInfo` do and return nothing. INFERRED: the lists are empty because the original panel cannot show a specialization without its text.
- [ ] A new building is under construction from its start time for the build duration, then waits for its activation. An active building has 0 seconds left.
- [ ] `IsOnGarrisonMap` reads the flag of the instance map. INFERRED: `IsOnShipyardMap` compares the subzone with the areas 7703 and 7706.
- [ ] INFERRED: `HasGarrison` is true for the type of the landing page, a type with a minimap record, and type 2 with an architect snapshot.
- [ ] `CloseArchitect` and `CloseTalentNPC` close the interactions 30 and 35. INFERRED: they send `GARRISON_ARCHITECT_CLOSED` and `GARRISON_TALENT_NPC_CLOSED`.
- [ ] INFERRED: the simulated server answers each request at once. It builds when the building fits on the plot, the plan is known, the player can pay and the building is the next level of its kind. It refunds a cancelled construction. A refused request changes nothing and sends no event.
- [ ] INFERRED: `GARRISON_BUILDING_PLACED(plot, isNew)`, `GARRISON_BUILDING_REMOVED(plot, building)` and `GARRISON_BUILDING_ACTIVATED(plot, building)` follow the arguments that the original architect reads. A swap sends `PLACED` or `REMOVED` for each of the two plots.
- [ ] INFERRED: `UpgradeGarrison` needs `canUpgrade`, pays the shown cost and takes map, plots and next cost from the next level of the same site.
- [ ] INFERRED: `SetUsingPartyGarrison(true)` succeeds only while a visit is available.

## Work orders

Evidence: answer 523-D. The rows are VERIFIED unless a line says INFERRED or UNKNOWN. Code: `src/c_api/c_garrison_shipments.rs`; host inputs: `docs/admin-api/garrison-missions.md`.

- [ ] Retail, PTR and Forever register the 17 functions, `RequestLandingPageShipmentInfo` and `CloseTradeskillCrafter`. Forever has no catalogue, so each read gives its absent result.
- [ ] The landing page shows the copy of the last `RequestLandingPageShipmentInfo`: orders that are ready, all orders, start and duration of the running one. Only the text for the time left follows the clock. The answer to the request is `GARRISON_LANDINGPAGE_SHIPMENTS`. It comes after the caller, at the next timer pass (INFERRED: the stock report sends its request in `OnShow` before it registers the event, and shows the orders all the same).
- [ ] A building row has name, picture and capacity without an order, and all 13 values with one. A follower or loose container without an order gives nothing.
- [ ] INFERRED: a building uses the container of the player's faction with the same building type, else the one for both factions. Its capacity is the number in the text of the owned building ("up to 14 work orders"), or the capacity of the container when that is larger.
- [ ] INFERRED: the orders of one container run one after the other; an order stays pending until the player collects it.
- [ ] The NPC reads need an open work-order NPC. Without one `GetNumPendingShipments` gives nothing, and the reagent and currency counts are 0.
- [ ] `RequestShipmentInfo` is answered with `SHIPMENT_CRAFTER_INFO(1, orders, limit, 0, plotInstanceID)`. `RequestShipmentCreation(count)` pays for all orders and sends `SHIPMENT_UPDATE(true, hasFollower)`, or changes nothing when the reagents or the free places are too few (INFERRED). The simulated server answers at once (INFERRED).
- [ ] INFERRED: `CloseTradeskillCrafter` closes the interaction `ShipmentCrafter` and sends `SHIPMENT_CRAFTER_CLOSED`, as `CloseArchitect` does for its own.
- [ ] UNKNOWN: the number limits of the request counters (the simulator has none), result 6 of `GetPendingShipmentInfo` (0), the adjustment of currency costs (none), the rule of `IsOnShipmentQuestForNPC` (false), and flag bit 1 that stops the capacity bonus.

## Recruiter

Evidence: answers 523-A and 523-E. Arguments, results and errors are VERIFIED unless a line says INFERRED or UNKNOWN. Code: `src/c_api/c_garrison_followers/recruiter.rs`; host input: `A_Admin.OpenGarrisonRecruiter`.

- [ ] The two permissions, the preference and the recruits are what the server sent when the recruiter opened. `GetRecruitmentPreferences` tries the mechanic first, then the trait: `isMechanic, name, description, icon, id` (INFERRED: the three middle ones).
- [ ] `GetRecruiterAbilityList(traits [, table])` empties and fills the table of the caller. INFERRED: the mechanics are those that an ability of a garrison follower counters; the traits are those that the player's faction can get by chance. The meaning of the trait flags 0x2 (not by chance), 0x4 (Horde), 0x8 (Alliance) and 0x40 (temporary) is INFERRED from the rows.
- [ ] INFERRED: `GetRecruiterAbilityCategories` gives the names of the categories of these traits.
- [ ] INFERRED: `GenerateRecruits` needs the open recruiter and its permission, which it uses up. The event `GARRISON_RECRUITMENT_FOLLOWERS_GENERATED` comes later, because the original window shows a wait text first.
- [ ] INFERRED: a recruit is a garrison follower of quality 3 or less without a source text that the player does not own. Those that counter the wanted mechanic come first, then the order of the IDs decides, so a run gives the same recruits each time. Each has the abilities of its row and as many traits as its quality has: the wanted one, then the next offered ones.
- [ ] `RecruitFollower(index)` takes 1 to 3. INFERRED: it needs the open recruiter, gives the follower, removes the recruits, and sends `GARRISON_FOLLOWER_ADDED` and `GARRISON_RECRUIT_FOLLOWER_RESULT`.
- [ ] `CloseRecruitmentNPC` closes the interaction 34. INFERRED: it sends `GARRISON_RECRUITMENT_NPC_CLOSED`.

## Troop classes and mission messages

- [ ] INFERRED: `GetClassSpecCategoryInfo(followerType)` lists the classes with a limit that the player has followers of; icon and description are those of the first such follower. An unknown type gives nothing. `RequestClassSpecCategoryInfo` is answered with `GARRISON_FOLLOWER_CATEGORIES_UPDATED`.
- [ ] VERIFIED: `ShowFollowerNameInErrorMessage(missionID)` gives `true, followerID` for one required follower, `false, 0` for none, and only `false` for more.
- [ ] VERIFIED: the visuals of `GetShipDeathAnimInfo` are 58040, 58041 and 58041. INFERRED: the sounds 51557, 0 and 0.

Tests: `tests/garrison_recruiter.rs`, `crates/sim-data/src/garrison_followers.rs`, `crates/sim-data/src/garrison_missions.rs`, `crates/sim-data/src/garrison_buildings.rs`, `crates/sim-data/src/garrison_shipments.rs`, `tests/garrison_followers.rs`, `tests/garrison_missions.rs`, `tests/garrison_shipments.rs`, `tests/garrison_buildings.rs`.
