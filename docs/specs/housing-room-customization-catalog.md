# House editor room customization catalog

INFERRED: The offline Retail house editor exposes host-provided theme names, wallpaper catalogs and component variant support through `C_HousingCustomizeMode`. It does not infer service catalogs or change 3D rooms.

## What it must do

- [ ] INFERRED: `A_Admin.SetHousingThemeNames(json)` replaces the theme-name map (decimal theme ID keys, string values). `GetThemeSetInfo(id)` returns the supplied name or nil.
- [x] VERIFIED: The original theme menu displays and selects the supplied name for each of two observations.
- [ ] INFERRED: `A_Admin.SetHousingRoomWallpapers(componentType, json)` replaces that component type's ordered wallpaper records (`name`, `roomComponentTextureRecID`). `GetWallpapersForRoomComponentType` returns a fresh list, empty for an unknown type.
- [x] VERIFIED: The original wallpaper control displays and selects two supplied wallpaper records in succession and hides when the list is empty.
- [ ] INFERRED: `A_Admin.SetHousingRoomVariantSupport(componentID, variant, supported)` supplies or clears a keyed support observation. `RoomComponentSupportsVariant` returns false for absent pairs.
- [x] VERIFIED: The original ceiling option follows supplied and cleared support for the Vaulted variant on two component IDs.

VERIFIED: Retail `Blizzard_HouseEditor.toc:3–5,13–16` selects `Blizzard_HouseEditorCustomizationRoomTemplates.lua:65–132,138–203,209–218`. `HousingCustomizeModeUIDocumentation.lua:215–245,297–312,472–479` declares the query signatures and record fields. The Forever copy is restricted by the standard game-type TOC; its prior compatibility implementation remains.

## Room hover and selection

- [x] INFERRED: `A_Admin.SetHousingHoveredRoomComponent(json)` replaces the hovered component observation, or clears it for JSON `null`. `GetHoveredRoomComponentInfo()` returns a fresh record or nil; `IsHoveringRoomComponent()` reports its presence.
- [x] INFERRED: `A_Admin.SetHousingSelectedRoomComponent(json)` replaces the independent selection observation, or clears it for JSON `null`. `GetSelectedRoomComponentInfo()` returns a fresh record or nil; `IsRoomComponentSelected()` reports presence. `ClearTargetRoomComponent()` clears selection without changing hover.
- [x] VERIFIED declaration: Retail `HousingCustomizeModeUIDocumentation.lua:89–92,114–122,205–213,277–295,446–460` defines deselection, optional records, presence flags and the full `HousingRoomComponentInstanceInfo` structure. The input JSON uses those field names and types. `roomGUID`, `type`, `componentID`, `canBeCustomized`, `availableThemeSets`, `ceilingType`, and `doorType` are required; the other numeric fields are optional.
- [x] VERIFIED source selection: `Blizzard_HouseEditor.toc:3–8,15–20` selects `Blizzard_HouseEditorTemplates.lua:3–10,38–46`, `Blizzard_HouseEditorCustomizeMode.lua:287–309`, and the original component label table at `Blizzard_HouseEditorCustomizationRoomTemplates.lua:311–333`. The runtime tests exercise two types and two identities. The standard-only TOC excludes Forever consumers; other profiles retain their compatibility implementations.
- [ ] UNKNOWN: native acquisition, invalidation, mode/ownership gating, event ordering, and whether the two observations coexist. This is a supplied-state contract, not a model of 3D room interaction.

## How it works

- [C API architecture](../wiki/systems/lua-api.md)
- [Consumer selection and RED proof](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `src/c_api/c_housing/room_customization.rs`: supplied catalog records and public query projections.
- `src/lua_api/state/support_types.rs`: per-simulator state.

## Tests asserting this spec

- `tests/blizzard_house_editor_loads.rs`: `original_room_theme_menu_tracks_supplied_names`, `original_room_wallpaper_menu_tracks_supplied_catalog`, `original_ceiling_option_tracks_supplied_variant_support`, `original_room_hover_tracks_supplied_component`, `original_room_tooltip_tracks_supplied_selection`.

## Out of scope

UNKNOWN: Native theme and wallpaper catalogs, service refresh and variant acquisition, default data, and malformed selector behavior. Mutating selected room geometry and native placement are out of scope.
