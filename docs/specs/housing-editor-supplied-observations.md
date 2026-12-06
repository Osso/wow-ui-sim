# House editor supplied observations

INFERRED: the Retail offline editor accepts independent presentation observations for preview restrictions, dye removal counts, and basic-mode exterior selection. No server-side placement or dye transaction is implied. Additional supplied observations cover preview dye slot rows, recent dye IDs, and door attachments.

## What it must do

- [x] `A_Admin.SetHousingPreviewModeDisabled(mode, disabled)` sets or clears the supplied restriction for that mode. `C_HousingDecor.IsModeDisabledForPreviewState(mode)` returns it. Unspecified modes are unrestricted in the offline scenario.
- [x] `A_Admin.SetHousingDyeRemovalCount(count)` supplies a nonnegative count. `C_HousingCustomizeMode.GetNumDyesToRemoveOnSelectedDecor()` returns it; the original dye pane displays the exact removal warning, clearing it for zero.
- [x] `A_Admin.SetHousingBasicExteriorSelected(selected)` supplies whether the house exterior is being moved. `C_HousingBasicMode.IsHouseExteriorSelected()` projects it. The original basic-mode escape handler consumes escape when the exterior is selected even without a decor selection.

- [x] INFERRED: `A_Admin.SetHousingPreviewDyes(json)` replaces an ordered array of `{dyeSlotID, dyeColorID}` rows. `C_HousingCustomizeMode.GetPreviewDyesOnSelectedDecor()` returns fresh rows; an empty array clears the observations. The original pane projects the dye item IDs.
- [x] INFERRED: `A_Admin.SetHousingRecentDyes(json)` replaces the ordered recent dye ID array. `C_HousingCustomizeMode.GetRecentlyUsedDyes()` returns that array afresh; the original popout shows the supplied recent swatches.
- [x] INFERRED: `A_Admin.SetHousingDoorHasAttachedDecor(bool)` supplies the attachment observation. `C_HouseExterior.IsAnyDecorAttachedToDoor()` returns the observation in ExteriorCustomization mode on an owned plot, otherwise false (VERIFIED documentation gate). The original door option prompts for decor handling if attached, otherwise proceeds.

VERIFIED additional declarations: Retail `HousingCustomizeModeUIDocumentation.lua:144–161,463–470` and `HouseExteriorUIDocumentation.lua:111–118`. `Blizzard_HouseEditor.toc:13–14,33–34` selects the dye and exterior option templates. UNKNOWN: native preview and history population, lifetime, and door attachment acquisition.

VERIFIED declarations: Retail `HousingDecorUIDocumentation.lua:311–323`, `HousingCustomizeModeUIDocumentation.lua:124–131`, `HousingBasicModeUIDocumentation.lua:98–105`. The original `Blizzard_HouseEditor.toc:3–5,10–14,40–41` selects the basic mode, dye pane and mode button sources. The addon is standard-only; these scenarios do not establish original consumer reachability on Forever. Non-Retail compatibility remains unchanged.

## Implementation inventory

- `src/c_api/c_housing/editor_observations.rs`: scenario inputs and queries.
- `src/lua_api/state/support_types.rs`: profile-scoped housing state.

## Tests asserting this spec

- `tests/blizzard_house_editor_loads.rs`: independent original-consumer selectors.

## Out of scope

UNKNOWN: native restriction policy and invalidation, dye-cost calculation, native selection lifecycle and cancellation acknowledgement. The supplied queries are not a simulation of these transactions.
