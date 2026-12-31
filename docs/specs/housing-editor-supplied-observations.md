# House editor supplied observations

INFERRED: the Retail, PTR and Forever offline editor accepts independent presentation observations for preview restrictions, dye removal counts, and basic-mode exterior selection. No server-side placement or dye transaction is implied. Additional supplied observations cover preview dye slot rows, recent dye IDs, and door attachments.

## What it must do

- [x] `A_Admin.SetHousingPreviewModeDisabled(mode, disabled)` sets or clears the supplied restriction for that mode. `C_HousingDecor.IsModeDisabledForPreviewState(mode)` returns it. Unspecified modes are unrestricted in the offline scenario.
- [x] `A_Admin.SetHousingDyeRemovalCount(count)` supplies a nonnegative count. `C_HousingCustomizeMode.GetNumDyesToRemoveOnSelectedDecor()` returns it; the original dye pane displays the exact removal warning, clearing it for zero.
- [x] `A_Admin.SetHousingBasicExteriorSelected(selected)` supplies whether the house exterior is being moved. `C_HousingBasicMode.IsHouseExteriorSelected()` projects it. The original basic-mode escape handler consumes escape when the exterior is selected even without a decor selection.

- [x] INFERRED: `A_Admin.SetHousingPreviewDyes(json)` replaces an ordered array of `{dyeSlotID, dyeColorID}` rows. `C_HousingCustomizeMode.GetPreviewDyesOnSelectedDecor()` returns fresh rows; an empty array clears the observations. The original pane projects the dye item IDs.
- [ ] VERIFIED (clean-room answer 574): `GetRecentlyUsedDyes`, `GetRecentlyUsedThemeSets` and `GetRecentlyUsedWallpapers` read three lists of at most four IDs, the newest at the end. A repeated ID moves to the end. A dye commit and the theme and wallpaper functions, for one component or the room, write them. INFERRED: with the request, not with its reply. UNKNOWN: whether a list survives a logout.
- [x] INFERRED: `A_Admin.SetHousingRecentDyes(json)` replaces the ordered recent dye ID array. `C_HousingCustomizeMode.GetRecentlyUsedDyes()` returns that array afresh; the original popout shows the supplied recent swatches.
- [x] INFERRED: `A_Admin.SetHousingDoorHasAttachedDecor(bool)` supplies the attachment observation. `C_HouseExterior.IsAnyDecorAttachedToDoor()` returns the observation in ExteriorCustomization mode on an owned plot, otherwise false (VERIFIED documentation gate). The original door option prompts for decor handling if attached, otherwise proceeds.

VERIFIED additional declarations: Retail `HousingCustomizeModeUIDocumentation.lua:144–161,463–470` and `HouseExteriorUIDocumentation.lua:111–118`. `Blizzard_HouseEditor.toc:13–14,33–34` selects the dye and exterior option templates. UNKNOWN: native preview and history population, lifetime, and door attachment acquisition.

VERIFIED declarations: Retail `HousingDecorUIDocumentation.lua:311–323`, `HousingCustomizeModeUIDocumentation.lua:124–131`, `HousingBasicModeUIDocumentation.lua:98–105`. The original `Blizzard_HouseEditor.toc:3–5,10–14,40–41` selects the basic mode, dye pane and mode button sources. The addon is standard-only; these scenarios do not establish original consumer reachability on Forever. Forever uses the same model; the classic clients keep their earlier answers.

## Decoration budget and hover observations

- [x] INFERRED: `A_Admin.SetHousingDecorPlacementBudgets(indoorMax, indoorSpent, outdoorMax, outdoorSpent)` replaces the existing optional indoor and outdoor decor budgets. A nil argument clears that observation; negative counts are rejected. `C_HousingDecor.GetMaxPlacementBudget()` and `GetSpentPlacementBudget()` read the active owned context's budgets, not the number of decor objects. Outside either owned context the native providers return nil (VERIFIED declaration). VERIFIED: the original mainline `Blizzard_Deprecated/Mainline/Deprecated_12_1_0.lua:4–22` wraps both nil results as zero when `loadDeprecationFallbacks` is enabled; the test preserves this selected wrapper. `HasMaxPlacementBudget()` reports whether there is a supplied maximum in that context. The original decor counter formats the spent and maximum observations. INFERRED: an owned interior takes precedence when both ownership flags are supplied.
- [x] INFERRED: `A_Admin.SetHousingExteriorHovered(bool)` supplies the house exterior hover observation, returned by `C_HousingDecor.IsHouseExteriorHovered()`. The original customize mode's base-show handler displays the house tooltip when hovered and no decor is hovered. The offline default is not hovered.
- [x] INFERRED: `A_Admin.SetHousingFixtureHovered(bool)` supplies the independent fixture hover observation returned by `C_HouseExterior.HasHoveredFixture()`. The original exterior mode's show handler displays its occupied hookpoint tooltip when hovered. The offline default is not hovered.

VERIFIED declarations: Retail `HousingDecorUIDocumentation.lua:193–200,242–261,291–298`; `HouseExteriorUIDocumentation.lua:77–83`. The standard-only `Blizzard_HouseEditor.toc:3–8,19–20,37–38` selects `Blizzard_HouseEditorTemplates.lua:3–10,321–330`, `Blizzard_HouseEditorCustomizeMode.lua:280–285` and `Blizzard_HouseEditorExteriorCustomizationMode.lua:88–105,247–259`, and their XML. UNKNOWN: native observation invalidation and context precedence (R88h185). Forever uses the same model; the classic clients keep their earlier answers.

## Implementation inventory

- `src/c_api/c_housing/editor_observations.rs`: scenario inputs and queries.
- `src/lua_api/state/support_types.rs`: profile-scoped housing state.

## Tests asserting this spec

- `tests/blizzard_house_editor_loads.rs`: independent original-consumer selectors.

## Out of scope

UNKNOWN: native restriction policy and invalidation, dye-cost calculation, native selection lifecycle and cancellation acknowledgement. The supplied queries are not a simulation of these transactions.

## Retail preview placements

- [ ] VERIFIED (Retail `HousingDecorUIDocumentation.lua:37–44,213–219,326–333`): The preview API has distinct enter, exit, active-state, and placement-count operations.
- [ ] INFERRED: Entering preview does not create decor. `A_Admin.SetHousingPreviewDecorCount(count)` supplies a nonnegative integer during preview. Explicit exit or leaving the editor discards the count.
- [ ] INFERRED: The original leave action prompts only when at least one preview placement remains. Native placement generation and replication are outside this scenario input.

Consumer: `Blizzard_HousingEventHandler.lua:14–38`. Tests: `api_gaps_32_housing::original_house_editor_exit_confirms_only_when_preview_has_placements` and `housing_decor::preview_placement_count_is_cleared_on_exit_and_editor_close`.
