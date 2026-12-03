# Forever explored-area labels

The original Forever World Map resolves explored-area IDs beneath the cursor through the existing Rust map exploration subsystem and a profile-owned area-name catalog. The [contract](../../specs/forever-map-area-labels.md) describes the visible behavior.

## Content

- **VERIFIED (simulator source):** Forever `C_Map.GetAreaInfo` reads `SimState.map_area_names`, not UI map IDs or the old Lua table. A host input can replace or remove an area name independently of exploration geometry.
- **INFERRED:** three classic names are seeded from the verified Retail AreaTable rows. The existing Forever Westfall exploration data identifies the two subareas used in the consumer proof. This is a scenario catalog, not the full native Forever data table.
- **VERIFIED (selected Forever source):** the original `AreaLabelFrameMixin:OnUpdate` uses `MapUtil.FindBestAreaNameAtMouse` when it does not resolve a child map. Its FontString paints the selected name.

## Sources

- [Forever area labels contract](../../specs/forever-map-area-labels.md)
- [C_Map model](../../../src/c_api/c_map.rs)
- [Original consumer test](../../../tests/forever_shipped_scenario.rs)

## See Also

- [Map art data](../../specs/map-art-data.md) — distinct geometry and art ownership.
