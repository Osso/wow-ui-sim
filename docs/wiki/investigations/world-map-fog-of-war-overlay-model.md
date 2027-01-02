# World Map Fog Of War Overlay Model

The first follow-up after the fog-pin sizing fix went in the wrong direction.
The simulator stopped hard-coding a half-map fog shape, but it still invented
fog coverage by deriving the complement of exploration overlays. That was still
not Blizzard's model, and it produced visible overlap between explored tiles and
the fake fog overlay on the current world map.

## Symptom

The current world map showed real irregular exploration tiles, but an additional
fog layer still darkened parts of the same map. Hiding the `FogOfWarPin`
changed rendered pixels even though Blizzard has no fog-of-war DB entry for the
current `UiMapID`.

## Correct Root Cause

Two simulator assumptions were wrong:

- `C_FogOfWar.GetFogOfWarForMap()` returned a fog ID for any map that had art
- `src/iced_app/quad_builders.rs` rendered fog by synthesizing geometry from
  exploration overlay gaps

That meant the simulator rendered a fog layer for maps that should not have any
fog at all. The current world map (`UiMapID 2248`) has no `UiMapFogOfWar`
record, so the correct behavior is for the fog pin to stay hidden and render
nothing.

## Fix

- Added `data/blizzard/db2/UiMapFogOfWar.csv` and
  `data/blizzard/db2/UiMapFogOfWarVisualization.csv`
- Changed `C_FogOfWar` to use DB-backed map-to-fog lookup instead of inventing a
  fog ID from map art presence
- Stopped rendering synthetic fog geometry from exploration overlays
- Kept the exploration APIs on the real irregular `WorldMapOverlay` data

The current map then exposed another simulator simplification: all default-visible
exploration overlays were treated as already explored, so Isle of Dorn showed as
fully discovered. Until per-character exploration state exists, the simulator now
leaves one real overlay chunk (`WorldMapOverlay.ID = 4885`, The Three Shields /
Skolzgal Mill) unexplored. That keeps the state data and the rendered overlay
tiles aligned without hardcoding a fake fog shape.

The simulator still does not render Blizzard's real fog background+mask model.
That is intentional here: removing the fake overlay is safer than preserving a
known-wrong hardcoded shape.

## 2026-04-21 Follow-up: Runtime Bootstrap Override

The map exploration APIs regressed again on non-current maps: the post-enum Lua
bootstrap (`runtime_surface_bootstrap.lua`) still installed synthetic
`C_MapExplorationInfo` handlers with hardcoded geometry. Those Lua handlers only
returned overlays for `currentMapID` and map `1`, so all other maps looked
fully unexplored.

### Fix

- Added a real Rust `C_MapExplorationInfo` surface in
  `src/c_api/c_map_exploration_info.rs` backed by `src/map_exploration.rs`:
  - `GetExploredMapTextures(mapID)` now returns DB2-backed overlay geometry +
    tile `fileDataIDs` for any map with default-visible overlays
  - `GetExploredAreaIDsAtPosition(mapID, pos)` now resolves area IDs from real
    overlay hit rects
- Registered the new surface in
  `src/lua_api/globals/missing_surface.rs` so it loads with the other world-map
  namespaces.
- Converted the Lua bootstrap `C_MapExplorationInfo` functions into fallback
  stubs (`if type(...) ~= "function" then ... end`) so the Rust surface wins
  when present.

## Post-load workaround scope

The refresh workaround originated in `9fe3bf87a` and moved to the temporary
workaround module in `dbd854837`. It substitutes the native fog-frame map-change
refresh: pinned `FogOfWarPinMixin:OnMapChanged` calls `SetUiMapID`, then the
native `OnUiMapChanged` callback calls `TryFindingBestFogOfWarID`. The active
rilua `map_frames.rs` implementation stores the map ID without dispatching
that callback. The explicit refresh and missing-asset cleanup remain needed;
retire this workaround when the native callback/lifecycle is implemented and
original-pin preservation tests pass without it.

Its extra provider scan was wrong: `provider.pin` is not a fog-pin identity.
It copied the fog map callback and fog refresh method onto unrelated pins on
both WorldMap and BattlefieldMap. Mists runtime evidence identified group,
highlight, exploration and quest-blob pins affected by this mutation.

The repair removes that scan. `MapCanvasMixin:AcquirePin` acquires every pin
from `pinPools[pinTemplate]`, and `EnumeratePinsByTemplate` enumerates the active
pool. Therefore `FogOfWarPinTemplate` enumeration covers the actual fog pins
without changing unrelated provider pins. This is an identity constraint, not a
profile gate: each profile's selected WorldMap and provider XML owns which
pins exist. Classic Cata/Vanilla WorldMap source leaves its fog provider
commented out; the original fog refresh preservation case is Retail-only.

[Original WorldMap regression tests](../../../tests/fog_of_war_pin_scope.rs)
select the original startup-installed group and highlight pins and cross both
post-load passes. They preserve the group's original map callback and the
highlight pin's lack of a map callback or fog refresh method. Group callbacks
still consume supplied display state on
profiles that publish that separate query. Mists callback identity is tested
without replacing its independently missing query. The Retail fog case checks
map rebinding, stale background/mask cleanup and missing-fog hiding.

Verification at `96dee83ff`:

- Original group and highlight selectors independently fail before the repair
  and pass afterward on Retail, Mists and Era, with byte-identical tests.
- Original Retail fog refresh and cleanup preservation passes.
- Exact stock maps remain Retail 12 keys/14 occurrences, Mists 8/14 and Era 0/0,
  with equal CVar inputs and no added, removed or changed-count keys.
- All seven client profiles pass all-target checks with zero Cargo/plain
  warnings; formatting and changed-Rust readability pass.

## Verification

- `cargo test --test c_map_api test_c_fog_of_war_returns_nil_for_current_map_without_fog_data -- --nocapture`
- `cargo test --test c_map_api test_get_explored_area_ids_leave_one_current_map_sub_zone_unexplored -- --nocapture`
- `cargo test --test c_map_exploration_info -- --nocapture`
- `cargo test --test test_keybindings_panels_detail world_map_current_map_keeps_fog_of_war_pin_hidden_without_fog_data -- --nocapture`
- `cargo test --test render_order isolated_world_map_current_map_does_not_render_fog_of_war_without_db_entry -- --nocapture`
- `cargo test --test test_keybindings_panels_detail world_map_exploration_pin_has_visible_overlay_textures_after_opening -- --nocapture`

## Sources

- [Temporary fog refresh](../../../src/lua_api/workarounds/temporary/fog_of_war_pin.rs) — exact template scope and remaining refresh substitute
- [Active map-frame methods](../../../crates/sim-frames/src/lua_api/frame/methods/map_frames.rs) — map ID storage without native callback dispatch
- [Original WorldMap regression cases](../../../tests/fog_of_war_pin_scope.rs) — non-fog callback preservation and Retail fog cleanup

- [data/blizzard/db2/UiMapFogOfWar.csv](../../../data/blizzard/db2/UiMapFogOfWar.csv) — local fog
  presence data used by `C_FogOfWar`
- [src/c_api/c_fog_of_war.rs](../../../src/c_api/c_fog_of_war.rs) +
  [src/c_api/permanent_shims/c_map_api.rs](../../../crates/sim-loading/src/c_api/permanent_shims/c_map_api.rs)
  — DB-backed fog lookup and info table assembly
- [src/iced_app/quad_builders.rs](../../../src/iced_app/quad_builders.rs) —
  removal of synthetic fog geometry
- [src/map_exploration.rs](../../../crates/sim-base/src/map_exploration.rs) — exploration
  overlays still come from real irregular chunk data
- [src/c_api/c_map_exploration_info.rs](../../../crates/sim-quests/src/c_api/c_map_exploration_info.rs) —
  DB2-backed `C_MapExplorationInfo` surface for texture + area lookup
- [src/lua_api/env_init/runtime_surface_bootstrap.lua](../../../crates/sim-system/src/lua_api/env_init/runtime_surface_bootstrap.lua) —
  fallback-only map exploration stubs
- [tests/c_map_api.rs](../../../tests/c_map_api.rs) — fog API regression
- [tests/c_map_exploration_info.rs](../../../tests/c_map_exploration_info.rs) —
  non-current map exploration regressions
- [tests/render_order.rs](../../../tests/render_order.rs) — render regression
- [tests/test_keybindings_panels_detail.rs](../../../tests/test_keybindings_panels_detail.rs)
  — live world-map pin visibility regression

## See Also

- [[world-map-fog-of-war-first-open-size]] — the separate first-open fog-pin
  sizing bug
- [[world-map-texture-loading-budget]] — earlier first-frame world-map artifact
  investigation
