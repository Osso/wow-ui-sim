# Forever dynamic template initial visibility

VERIFIED: the original `Mainline/NavigationBar.xml:207` installs `NavButtonTemplate_OnShow`; `NavigationBar.lua:77–130,288–312` creates and shows already-visible navigation buttons and installs the dropdown generator from OnShow.

## What it must do

- [ ] INFERRED: when public `CreateFrame` completes a visible template instance, it runs initial OnShow after template children and OnLoad are installed. Loader-owned XML finalization retains its own lifecycle dispatch.
- [x] The original zone dropdown presents and selects distinct available map rows without re-running the setup callback.

## Implementation inventory

- `src/lua_api/globals/create_frame/mod.rs`: runtime frame initialization.
- `src/lua_api/frame/methods/core_state/visibility.rs`: dispatch initial effective visibility through the existing visibility bindings.

## Tests asserting this spec

- `tests/forever_visible_ui_13.rs`: `original_world_map_zone_dropdown_selects_distinct_zones`.

## Out of scope

- UNKNOWN: native lifecycle ordering for unrelated dynamic child templates and reentrant OnLoad visibility changes.
