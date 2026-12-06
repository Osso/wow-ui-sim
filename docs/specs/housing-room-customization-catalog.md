# House editor room customization catalog

INFERRED: The offline Retail house editor exposes host-provided theme names, wallpaper catalogs and component variant support through `C_HousingCustomizeMode`. It does not infer service catalogs or change 3D rooms.

## What it must do

- [ ] INFERRED: `A_Admin.SetHousingThemeNames(json)` replaces the theme-name map (decimal theme ID keys, string values). `GetThemeSetInfo(id)` returns the supplied name or nil. The original theme menu displays the selected theme name.
- [ ] INFERRED: `A_Admin.SetHousingRoomWallpapers(componentType, json)` replaces that component type's ordered wallpaper records (`name`, `roomComponentTextureRecID`). `GetWallpapersForRoomComponentType` returns a fresh list, empty for an unknown type. The original wallpaper control displays these records and hides when the list is empty.
- [ ] INFERRED: `A_Admin.SetHousingRoomVariantSupport(componentID, variant, supported)` supplies or clears a keyed support observation. `RoomComponentSupportsVariant` returns false for absent pairs. The original ceiling option follows support for the Vaulted variant.

VERIFIED: Retail `Blizzard_HouseEditor.toc:3–5,13–16` selects `Blizzard_HouseEditorCustomizationRoomTemplates.lua:65–132,138–203,209–218`. `HousingCustomizeModeUIDocumentation.lua:215–245,297–312,472–479` declares the query signatures and record fields. The Forever copy is restricted by the standard game-type TOC; its prior compatibility implementation remains.

## Implementation inventory

- `src/c_api/c_housing/room_customization.rs`: supplied catalog records and public query projections.
- `src/lua_api/state/support_types.rs`: per-simulator state.

## Tests asserting this spec

- `tests/blizzard_house_editor_loads.rs`: `original_room_theme_menu_tracks_supplied_names`, `original_room_wallpaper_menu_tracks_supplied_catalog`, `original_ceiling_option_tracks_supplied_variant_support`.

## Out of scope

UNKNOWN: Native theme and wallpaper catalogs, service refresh and variant acquisition, default data, and malformed selector behavior. Mutating selected room geometry and native placement are out of scope.
