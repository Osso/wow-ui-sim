# Forever explored-area labels

The original Forever World Map resolves explored-area IDs beneath the cursor through the existing Rust map exploration subsystem and the `AreaTable` of the client. The [contract](../../specs/forever-map-area-labels.md) describes the visible behavior.

## Content

- **VERIFIED (simulator source):** `C_Map.GetAreaInfo` reads `data/blizzard/areas/wowforever.tsv` through `crates/sim-base/src/areas.rs`, as `GetSubZoneText` does.
- **VERIFIED (selected Forever source):** the original `AreaLabelFrameMixin:OnUpdate` uses `MapUtil.FindBestAreaNameAtMouse` when it does not resolve a child map. Its FontString paints the selected name.

## Sources

- [Forever area labels contract](../../specs/forever-map-area-labels.md)
- [C_Map model](../../../src/c_api/c_map.rs)
- [Original consumer test](../../../tests/forever_shipped_scenario.rs)

## See Also

- [Map art data](../../specs/map-art-data.md) — distinct geometry and art ownership.
