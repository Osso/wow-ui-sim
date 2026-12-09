# Equipment slot tooltip unit selection

## Requirements

- [x] `C_TooltipInfo.GetInventoryItem(unit, slot)` uses the same unit and slot lookup as `GetInventoryItemID`. A missing item returns no values; it must not select another unit's equipment. INFERRED simulator contract.
- [x] The original Inspect hover on an empty slot keeps its empty-slot behavior independent of local equipment. The original local Character hover still shows the equipped item. VERIFIED failure and controls in Forever audit 28; corrected behavior requires the regression test.

- INFERRED (Retail audit 52): an upgraded local equipped item presents its current owned-instance level in the original Character slot tooltip, without changing the empty-slot or repair-quote behavior.

## Evidence and limits

- VERIFIED: Retail and Forever `Blizzard_APIDocumentationGenerated/TooltipInfoDocumentation.lua:389` declare the unit and slot accessor. Retail `Blizzard_InspectUI/Mainline/InspectPaperDollFrame.lua:149–156` and Forever `:227–234` pass `InspectFrame.unit` to `GameTooltip:SetInventoryItem` and own the empty-slot presentation.
- VERIFIED: The existing inventory lookup models local equipment and carried bag slots, not remote equipped items. UNKNOWN: native remote equipment population and data lifetime. This change does not invent remote equipment.

## Test

`tests/tooltip_hover.rs::original_inspect_empty_equipment_does_not_show_local_items` exercises two distinct equipment slots, the remote empty-slot control, and the original local Character hover in Forever and Retail.
