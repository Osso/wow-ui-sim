# Gossip POI lookup

Status: implemented simulator model; Rust state on Retail and
Forever only (base gate). Every other profile keeps the base Lua
nil default.

Authority: runtime-selected `GossipDataProvider` consumers in the
Retail and Forever Blizzard UI caches (see Consumer evidence).
No decomp answer covers the record shape.

## What it must do

- [x] `C_GossipInfo.GetPoiForUiMapID(uiMapID)` returns the supplied
      POI ID for the map, or exactly one nil when none is supplied.
- [x] `C_GossipInfo.GetPoiInfo(uiMapID, gossipPoiID)` returns the POI
      record (`name`, `textureIndex`, `atlasName`,
      `position.x`/`position.y`, `position:GetXY()`) when the IDs
      match, or no values otherwise.
- [x] `inBattleMap` is always a boolean when the record is returned
      (the declarations mark it `Nilable=false`). The 7-arg admin
      call keeps the base default `false`; an explicit 8th argument
      (`A_Admin.SetGossipPoi` argument 8) overrides it.
- [x] `A_Admin.SetGossipPoi(uiMapID, poiID, name, x, y, atlasName,
      textureIndex[, inBattleMap])` supplies the record
      (coordinates must be in 0..=1).
- [x] Both getters and the admin effect register only on Retail and
      Forever (base gate), backed by `SimState.gossip.pois`.
      Ptr, Mists, Wrath, Era and Anniversary keep the base Lua nil
      default for `GetPoiForUiMapID` and register neither getter nor
      the admin effect; their publication and behavior are identical
      to base.

## Consumer evidence

- VERIFIED (Retail/Forever caches): `GossipDataProvider.lua` calls
  `GetPoiForUiMapID(mapID)` in `RefreshAllData` and
  `GetPoiInfo(mapID, gossipPoiID)`; `GossipInfoDocumentation.lua`
  declares both, with `inBattleMap` marked `Nilable=false`.
- VERIFIED (base): off Retail/Forever the simulator published only
  the Lua nil default (`gossip_poi_defaults.rs`); widening the Rust
  getters to those profiles is reverted.

## Evidence labels

- Retail/Forever Rust registration: VERIFIED (pre-existing model).
- `inBattleMap` default `false`: INFERRED — base fabricated `false`
  (the documented admin default in the base model); no host-supplied
  battle-map state exists, and the declaration forbids nil.
- Record shape on Retail/Forever: the pre-existing model.

## Tests asserting this spec

`tests/keep_models_88.rs`:
`gossip_poi_lookup_returns_supplied_poi`,
`gossip_poi_getters_are_rust_producers`,
`gossip_poi_in_battle_map_is_always_boolean` (Retail/Forever),
`gossip_poi_keeps_base_nil_default_off_retail_forever` (other
profiles).
`tests/api_gaps_45_consumers.rs`
(`world_map_gossip_pins_crop_two_sprite_indices`) drives the real
map/pin route on Retail/Forever.
