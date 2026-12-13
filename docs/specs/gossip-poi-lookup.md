# Gossip POI lookup

Status: implemented simulator model; Rust state on every profile.
Authority: runtime-selected `GossipDataProvider` consumers in the
Retail/Forever/Ptr/Mists/Era/Anniversary Blizzard UI caches (see
Consumer evidence). No decomp answer covers the record shape.

## What it must do

- [x] `C_GossipInfo.GetPoiForUiMapID(uiMapID)` returns the supplied
      POI ID for the map, or exactly one nil when none is supplied.
- [x] `C_GossipInfo.GetPoiInfo(uiMapID, gossipPoiID)` returns the POI
      record (`name`, `textureIndex`, `atlasName`, `inBattleMap`,
      `position.x`/`position.y`, `position:GetXY()`) when the IDs
      match, or no values otherwise.
- [x] `A_Admin.SetGossipPoi(uiMapID, poiID, name, x, y, atlasName,
      textureIndex)` supplies the record (coordinates must be in
      0..=1) and registers on every profile.
- [x] Both getters register from `src/c_api/c_gossip_info_poi.rs` on
      every profile, backed by `SimState.gossip.pois`. The temporary
      Lua nil default (`gossip_poi_defaults.rs`) is deleted. No
      profile loses a registration it previously had: Retail/Forever
      already had the Rust model; the others had the Lua nil-shaped
      `GetPoiForUiMapID` (and no `GetPoiInfo`).

## Consumer evidence

- VERIFIED (Retail/Forever/Ptr/Mists/Era/Anniversary caches):
  `GossipDataProvider.lua:25` calls `GetPoiForUiMapID(mapID)` in
  `RefreshAllData` and `:28` calls `GetPoiInfo(mapID, gossipPoiID)`;
  the Mainline/Mists/Classic SharedMapDataProviders TOCs select
  `GossipDataProvider.xml:3`, which loads that Lua. Wrath's cache has
  no such provider, but the API still registers there (the widened
  model is profile-uniform; no consumer is lost anywhere).

## Evidence labels

- Retail/Forever Rust registration: VERIFIED (pre-existing model).
- Consumer call sites: VERIFIED from the profile caches above.
- Record shape and admin seam on Ptr/Mists/Wrath/Era/Anniversary:
  INFERRED (reuses the existing Retail/Forever model verbatim).
- Nil/false shapes: preserved verbatim from the pre-existing model.

## Tests asserting this spec

`tests/keep_models_88.rs`:
`gossip_poi_lookup_returns_supplied_poi_on_every_profile`,
`gossip_poi_getters_are_rust_producers`. RED at base `bc52de85c7`
(commit `b603095019`): Lua nil default and missing
`A_Admin.SetGossipPoi` off Retail/Forever.
