# House editor room customization catalog

INFERRED: The offline Retail house editor exposes host-provided theme names, wallpaper catalogs and component variant support through `C_HousingCustomizeMode`. It does not infer service catalogs or change 3D rooms.

## What it must do

- [ ] INFERRED: `A_Admin.SetHousingThemeNames(json)` replaces the theme-name map (decimal theme ID keys, string values). `GetThemeSetInfo(id)` returns the supplied name or nil.
- [x] VERIFIED: The original theme menu displays and selects the supplied name for each of two observations.
- [ ] INFERRED: `A_Admin.SetHousingRoomWallpapers(componentType, json)` replaces that component type's ordered wallpaper records (`name`, `roomComponentTextureRecID`). `GetWallpapersForRoomComponentType` returns a fresh list, empty for an unknown type.
- [x] VERIFIED: The original wallpaper control displays and selects two supplied wallpaper records in succession and hides when the list is empty.
- [ ] INFERRED: `A_Admin.SetHousingRoomVariantSupport(componentID, variant, supported)` supplies or clears a keyed support observation. `RoomComponentSupportsVariant` returns false for absent pairs.
- [x] VERIFIED: The original ceiling option follows supplied and cleared support for the Vaulted variant on two component IDs.

VERIFIED: Retail `Blizzard_HouseEditor.toc:3–5,13–16` selects `Blizzard_HouseEditorCustomizationRoomTemplates.lua:65–132,138–203,209–218`. `HousingCustomizeModeUIDocumentation.lua:215–245,297–312,472–479` declares the query signatures and record fields. The Forever copy is restricted by the standard game-type TOC; Forever answers the queries from the same model.

- [ ] INFERRED: `A_Admin.SetHousingHoveredRoomComponent(json)` and `A_Admin.SetHousingSelectedRoomComponent(json)` replace independent room-component observations (`HousingRoomComponentInstanceInfo`), or clear them with JSON `null`. The respective info query returns the supplied record or nil; the corresponding presence query follows the record's presence.

VERIFIED: `HousingCustomizeModeUIDocumentation.lua:114–123,205–214,277–295,449–465` declares the info/presence queries and record structure. `Blizzard_HouseEditor.toc:8–9,15–20` selects the original hover and selection consumers. `Blizzard_HouseEditorCustomizationRoomTemplates.lua:311–333` defines the component label table; the tooltip distinguishes the supplied selected identity from other components.

- [ ] INFERRED: `ClearTargetRoomComponent()` clears only the selected room-component observation, leaving the hovered observation intact. The original room pane calls this when hidden.

VERIFIED: `HousingCustomizeModeUIDocumentation.lua:89–92` documents deselection. `Blizzard_HouseEditorCustomizationRoomTemplates.lua:306–309` calls the API from the original pane's hide handler.

- [ ] INFERRED: `ApplyThemeToSelectedRoomComponent(id)` changes the selected customizable component's current theme only when the supplied available-theme list contains the ID.
- [ ] INFERRED: `ApplyWallpaperToSelectedRoomComponent(textureID)` changes the selected customizable component's current texture only for an entry in its supplied wallpaper catalog. The separate wallpaper ID remains a host observation.
- [ ] INFERRED: `SetRoomComponentCeilingType(roomGUID, componentID, ceilingType)` changes the matching selected customizable ceiling to Flat or a supplied supported Vaulted variant. Changes publish `HOUSING_ROOM_COMPONENT_CUSTOMIZATION_CHANGED` with the selected identity; absent, unchanged or unsupported observations are not changed.

VERIFIED: `HousingCustomizeModeUIDocumentation.lua:46–77,332–342,419–426` declares the actions and synchronous change event. `Blizzard_HouseEditorCustomizationRoomTemplates.lua:112–117,183–188,226–235` supplies the original menu callbacks; `Blizzard_HouseEditorCustomizeMode.lua:140–146` refreshes the matching pane on the change event.

- [ ] VERIFIED (clean-room answer 578): `ApplyThemeToRoom(themeID)`, `ApplyWallpaperToAllWalls(textureID)` and `SetRoomComponentDoorType(roomGUID, componentID, doorType)` need the customize mode with a selected component, and only send a request. The component of the door call does not have to be the selected one.
- [ ] INFERRED: the service accepts each request, and the reply changes the customizable components of the room. The model knows only the selected and the hovered component. A theme must be in the available themes of the component, a wallpaper changes only walls, and a door type is None, Doorway or Threshold. Each changed component gives one `HOUSING_ROOM_COMPONENT_CUSTOMIZATION_CHANGED(roomGUID, componentID)`.
- [ ] INFERRED: a refusal (`A_Admin.SetHousingServiceResult`) changes nothing and gives `HOUSING_ROOM_COMPONENT_CUSTOMIZATION_CHANGE_FAILED(roomGUID, componentID, result)`. UNKNOWN: the native event order and the native eligibility rules.

## How it works

- [C API architecture](../wiki/systems/lua-api.md)
- [Consumer selection and RED proof](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `src/c_api/c_housing/room_customization.rs`: supplied catalog records and public query projections.
- `src/c_api/c_housing/room_requests.rs`: requests for a whole room and for a door, and their replies.
- `src/lua_api/state/support_types.rs`: per-simulator state.

## Tests asserting this spec

- `tests/blizzard_house_editor_loads.rs`: `original_room_theme_menu_tracks_supplied_names`, `original_room_wallpaper_menu_tracks_supplied_catalog`, `original_ceiling_option_tracks_supplied_variant_support`, `original_room_hover_projects_component_tooltip`, `original_room_selection_projects_component_pane`, `original_room_pane_hide_clears_selection`, `original_room_tooltip_tracks_supplied_selection`, `original_room_theme_menu_applies_selected_theme`, `original_room_wallpaper_menu_applies_selected_texture`, `original_room_ceiling_menu_applies_selected_variant`, `original_room_pane_buttons_change_the_whole_room`.
- `tests/housing_service_and_editor_input.rs`: `a_room_changes_its_components_with_the_reply`, `a_refused_room_change_reports_the_result`, `a_room_change_needs_the_customize_mode_and_a_target`.

## Out of scope

UNKNOWN: Native theme and wallpaper catalogs, service refresh and variant acquisition, default data, and malformed selector behavior. Mutating 3D room geometry and native placement are out of scope. UNKNOWN: native invalid-change failure results, timing and changes to the independent hover snapshot. UNKNOWN: Native room targeting, selection-change events and interactions with the existing decor selection workaround.
