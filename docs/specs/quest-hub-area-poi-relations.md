# Quest hub area POI relations

Both modern pins declare `C_QuestHub.IsAreaPOICurrentlyRelatedToHub(areaPoiID, hubAreaPoiID)` with a Boolean return in `QuestHubInfoDocumentation.lua:11–24` (VERIFIED R88h114). Both select `Blizzard_SharedMapDataProviders_Mainline.toc:27–28`, which loads `QuestOfferDataProvider.lua:829–848`, the original linkage query and cache.

## What it must do

- [ ] INFERRED: the host supplies current area POI relations, keyed by hub area POI ID. Unknown pairs return false. Quest membership is independent and does not establish an area POI relation.
- [ ] The original hub-pin consumer distinguishes two suppressible area POI pins and reads changed host relations when it acquires a fresh pin with an empty linkage cache.

## Implementation inventory

- `crates/sim-quests/src/c_api/c_quest_hub.rs` — source of the query.
- `SimState.quest_hub_related_area_pois` — supplied pair set, initially empty.

## Tests asserting this spec

- `tests/blizzard_shared_map_data_providers_loads.rs` — original pin mixins and opposite linkage selections.

## Known gaps

- [ ] Native eligibility/lifecycle is unknown; the host supplies relationship observations. Existing non-modern behavior remains unchanged.
