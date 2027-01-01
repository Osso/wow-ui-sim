# `C_ColorOverrides` (Retail, PTR, Forever)

This spec defines the Retail `C_ColorOverrides` API and its state model. PTR registers the same modeled surface since lane `ptr-actionbar-321`: **VERIFIED (PTR pin)** `ColorOverridesDocumentation.lua` declares the full `C_ColorOverrides` surface identically to Retail, and PTR `ColorManager` consumer tests pass on the modeled namespace. **INFERRED:** PTR GlobalColor defaults reuse the Retail rows (see [C_UIColor.GetColors](c-ui-color-get-colors.md)). See the [color overrides system page](../wiki/systems/color-overrides.md) for the implementation and evidence boundaries.

## What it must do

### Quality colors

- [x] For Poor and Epic quality, `GetDefaultColorForQuality` returns the matching `GlobalColor` colors. It does not read overrides.
- [x] `GetColorForQuality` uses overrides for two backed quality/type pairs and returns defaults after clear.
- [x] VERIFIED (70688/70707): Heirloom (7) and WoW Token (8) share override provider index 7. A provider miss selects the original quality's named default, and the default accessor does not consult the override provider.
- [x] VERIFIED (Mainline ColorManager): the original bag-border helper only maps Heirloom to provider 7; WoW Token retains its default border.
- [ ] A missing default row returns the native magenta fallback. This branch is not reachable with the current generated catalog.

### Override records

- [x] `SetColorOverride` accepts RGBA table components, clamps finite values to `[0, 1]`, converts them to byte channels, and stores two distinct types.
- [x] `GetColorOverrideInfo` returns one record for each stored type and exactly one nil for an absent type. The returned RGB color has no `a` field.
- [x] `RemoveColorOverride` removes two selected records and accepts a missing type.
- [x] `ClearColorOverrides` removes two stored records.
- [x] The original Retail `ColorManager` consumer uses the model's default and overridden colors.

### Namespace and persistence

- [ ] The Retail secure environment exposes the six simulator-implemented `C_ColorOverrides` members selected by VERIFIED flag-3 R88y rows, without publishing unimplemented members. Evidence: pr46-49-decomp-answers.md, sections R88y.
- [ ] On Forever the secure environment has the same six members with the same records. The stock `ColorManager.lua` calls them there when a secure addon depends on `Blizzard_Colors`. INFERRED from Retail (flag 3).
- [x] Explicit save/load seams round-trip two active records through `playerColorOverrides`; loading replaces stale active records.

## How it works

- [Color overrides system](../wiki/systems/color-overrides.md)
- [GlobalColor catalog](../wiki/systems/global-color-catalog.md)
- [Lua API architecture](../lua-api.md)

## Implementation inventory

- `src/c_api/c_color_overrides.rs`: Retail/PTR/Forever API registration, active records, validation, color publication, and explicit setting save/load seams.
- `src/c_api/mod.rs`: public re-export of the save/load seams.
- `src/c_api/c_ui_color.rs`: shared `ColorMixin` copying and packed-color channel conversion.
- `src/lua_api/env_init/mod.rs`: ordinary-environment registration after secure snapshot creation.

**VERIFIED (Q2):** `C_ColorOverrides` is absent on Mists 5.5.4. The Era, Anniversary and Wrath name lists do not have it and no stock file of these clients uses it, so the simulator does not register it there. **VERIFIED (Q8):** Forever quality defaults resolve from the `ITEM_*_COLOR` tags of its own GlobalColor rows (`c_ui_color::forever_packed_color_for_tag`).

## Tests asserting this spec

- `tests/blizzard_ui_unit.rs::original_color_manager_tracks_globalcolor_defaults_and_color_overrides`
- `tests/blizzard_ui_unit.rs::original_color_manager_bag_quality_uses_default_without_override`
- `tests/blizzard_ui_unit.rs::original_color_manager_token_and_heirloom_share_provider_not_bag_override`
- `src/loader/tests/wow_api_globals/startup_namespaces.rs::test_bootstrap_registers_color_override_members`
- `src/c_api/c_color_overrides.rs::tests::secure_color_override_namespace_matches_verified_r88y_members`
- `src/c_api/c_color_overrides.rs::tests::player_color_overrides_setting_roundtrips_and_replaces_active_records`

## Known gaps (current cycle)

- [ ] Exercise the missing-GlobalColor-row magenta fallback. The current generated catalog contains every required tag.
- [ ] Verify the JSON byte-row encoding against native `playerColorOverrides` data; the current encoding is inferred, and the test checks round-trip effects only.
- [ ] Verify native callback-to-event mapping, `overrideColorString` byte order, and mutation return arity. These choices are inferred; tests do not assert them.

## Out of scope

- Automatic ReloadUI/logout save/load triggers and final storage or failed-save behavior. The native lifecycle remains unknown; callers choose when to use the neutral seams.
