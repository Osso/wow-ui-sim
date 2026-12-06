# House editor supplied observations

INFERRED: the Retail offline editor accepts independent presentation observations for preview restrictions, dye removal counts, and basic-mode exterior selection. No server-side placement or dye transaction is implied.

## What it must do

- [x] `A_Admin.SetHousingPreviewModeDisabled(mode, disabled)` sets or clears the supplied restriction for that mode. `C_HousingDecor.IsModeDisabledForPreviewState(mode)` returns it. Unspecified modes are unrestricted in the offline scenario.
- [x] `A_Admin.SetHousingDyeRemovalCount(count)` supplies a nonnegative count. `C_HousingCustomizeMode.GetNumDyesToRemoveOnSelectedDecor()` returns it; the original dye pane displays the exact removal warning, clearing it for zero.
- [x] `A_Admin.SetHousingBasicExteriorSelected(selected)` supplies whether the house exterior is being moved. `C_HousingBasicMode.IsHouseExteriorSelected()` projects it. The original basic-mode escape handler consumes escape when the exterior is selected even without a decor selection.

VERIFIED declarations: Retail `HousingDecorUIDocumentation.lua:311–323`, `HousingCustomizeModeUIDocumentation.lua:124–131`, `HousingBasicModeUIDocumentation.lua:98–105`. The original `Blizzard_HouseEditor.toc:3–5,10–14,40–41` selects the basic mode, dye pane and mode button sources. The addon is standard-only; these scenarios do not establish original consumer reachability on Forever. Non-Retail compatibility remains unchanged.

## Implementation inventory

- `src/c_api/c_housing/editor_observations.rs`: scenario inputs and queries.
- `src/lua_api/state/support_types.rs`: profile-scoped housing state.

## Tests asserting this spec

- `tests/blizzard_house_editor_loads.rs`: three independent original-consumer selectors.

## Out of scope

UNKNOWN: native restriction policy and invalidation, dye-cost calculation, native selection lifecycle and cancellation acknowledgement. The supplied queries are not a simulation of these transactions.
