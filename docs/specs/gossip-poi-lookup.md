# Gossip POI lookup

Status: implemented simulator model; Rust state except on Wrath.

Authority: runtime-selected `GossipDataProvider` consumers in the
Retail/Forever/Ptr/Mists/Era/Anniversary Blizzard UI caches (see
Consumer evidence). No decomp answer covers the record shape.

## What it must do

- [x] `C_GossipInfo.GetPoiForUiMapID(uiMapID)` returns the supplied
      POI ID for the map, or exactly one nil when none is supplied.
- [x] `C_GossipInfo.GetPoiInfo(uiMapID, gossipPoiID)` returns the POI
      record (`name`, `textureIndex`, `atlasName`,
      `position.x`/`position.y`, `position:GetXY()`) when the IDs
      match, or no values otherwise.
- [x] `inBattleMap` is published only when an admin argument
      supplies it (`A_Admin.SetGossipPoi` argument 8). Otherwise the
      field is omitted; no constant is fabricated.
- [x] `A_Admin.SetGossipPoi(uiMapID, poiID, name, x, y, atlasName,
      textureIndex[, inBattleMap])` supplies the record
      (coordinates must be in 0..=1).
- [x] Both getters register from `src/c_api/c_gossip_info_poi.rs`
      on every profile except Wrath, backed by
      `SimState.gossip.pois`. Wrath keeps the base Lua nil default
      for `GetPoiForUiMapID` and registers neither getter nor the
      admin effect.

## Consumer evidence

- VERIFIED (Retail/Forever/Ptr/Mists/Era/Anniversary caches):
  `GossipDataProvider.lua` calls `GetPoiForUiMapID(mapID)` in
  `RefreshAllData` and `GetPoiInfo(mapID, gossipPoiID)`;
  `GossipInfoDocumentation.lua` declares both.
- VERIFIED (Wrath cache, 0 hits): no provider, no declaration.

## Evidence labels

- Retail/Forever Rust registration: VERIFIED (pre-existing model).
- Consumer call sites: VERIFIED from the profile caches above.
- Record shape and admin seam on Ptr/Mists/Era/Anniversary:
  INFERRED (reuses the existing Retail/Forever model verbatim).
- `inBattleMap` omission: VERIFIED absence of any host-supplied
  battle-map state in the base model (it fabricated `false`).

## Tests asserting this spec

`tests/keep_models_88.rs`:
`gossip_poi_lookup_returns_supplied_poi`,
`gossip_poi_getters_are_rust_producers`,
`gossip_poi_absent_on_wrath`,
`gossip_poi_in_battle_map_only_when_supplied`.
Reachability through the `GossipDataProvider` map path: UNVERIFIED —
the provider itself is not exercised end-to-end; the getters and
admin seam are the tested surface.
