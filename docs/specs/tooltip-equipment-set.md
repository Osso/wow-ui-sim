# Equipment-set tooltip

## Requirements

- `C_TooltipInfo.GetEquipmentSet(setID)` summarizes a saved equipment set from
  `C_EquipmentSet` state as `native-evidence-70688/WM94-tooltipinfo-getters.md`
  §6 describes.
- Line order: a header double line with the set name and the formatted
  `ITEMS_VARIABLE_QUANTITY` count, then only the nonzero `ITEMS_EQUIPPED`
  (normal color), `ITEMS_IN_INVENTORY` (highlight color) and `ITEM_SLOTS_IGNORED`
  (disabled color) counts. The other clients list the unfilled, non-ignored slots (WM94 projection).
- **VERIFIED (Retail R88h243, Forever R88h218):** loss follows the saved instance. Empty slots are not lost, and a new copy of the same template does not replace a lost copy.
- **INFERRED (Retail R88h243):** the hover and row use the same equipped, carried and lost counts. Only saved unavailable instances produce localized `ITEM_MISSING` rows, in reverse slot order. Ignored slots do not contribute to the counts. The exact native count and `isEquipped` rules are UNKNOWN.
- **VERIFIED (Forever R88h218):** the title count is the sum of equipped, in-inventory and lost saved instances, excluding ignored slots. `GetEquipmentSetInfo` reports these same categories; the saved identity, not its template ID, determines availability. `isEquipped` separately compares the saved and current slot identifiers. A saved copy in a recognized bag is not lost. The original Camelot row is red only when `numLost > 0`.
- Inventory slots are the 19 equipment slots, using the pinned slot labels
  (`HEADSLOT` … `TABARDSLOT`, with distinct finger and trinket label keys).
- The identity is `Enum.TooltipDataType.EquipmentSet` with the set ID.
- **INFERRED (R88h182 pending):** `GetAction(slot)` for a placed equipment-set action uses the saved set's identity and the same modeled summary as `GetEquipmentSet(setID)`. The exact native action-bar body composition remains UNKNOWN; other action kinds retain their existing tooltip paths.
- An unknown set ID uses the shared `unknown_getter_failure` seam. Zero Lua
  return values are **EMULATED** simulator policy.
- The argument is a required signed number and passes the WM94 secret-access
  check before conversion.

## Model limits

- **UNKNOWN:** the native line types for this payload and the header's own color.
  They are published as plain lines; the header color is left to the shared
  default.
- **EMULATED PTR and Mists:** counting. "Equipped" counts saved slots whose current equipment
  holds the same item; "in inventory" counts saved items present in the bag map;
  "ignored" counts the set's ignored slot entries.
- **INFERRED Retail and Forever:** a saved instance equipped in a different slot remains available but the set is not equipped in its exact configuration. Native full swap mutation and exact notification emission timing remain UNKNOWN.
- The shared named-color lookup reads the raw global table, while the simulator
  synthesizes color constants through `_G.__index`. Miss lines therefore publish
  the shared default color instead of the pinned error color; that is a
  pre-existing simulator limitation shared with every tooltip color lookup.

## Profile boundary

Retail, PTR and Forever pinned `TooltipInfoDocumentation.lua:271` declare the
getter. The simulator registers it on all profiles; Mists
`GameTooltip:SetEquipmentSet` shows the same summary
([classic-tooltip-setters.md](classic-tooltip-setters.md)).

## Evidence and proof

`Blizzard_SharedXMLGame/Tooltip/TooltipDataHandler.lua:575` installs the original
`SetEquipmentSet` accessor and
`Blizzard_UIPanels_Game/Mainline/PaperDollFrame.lua:2173` hovers a set row with
`GameTooltip:SetEquipmentSet(self.setID)`.
`tests/tooltip_equipment_set.rs` builds three saved sets with distinct
equipped/inventory/ignored counts and asserts the header, the count selection and
the reverse-order miss list, plus the unknown-set route.

**VERIFIED source:** Retail, PTR and Forever `TooltipInfoDocumentation.lua:27,271` declare `GetAction` and `GetEquipmentSet`. Retail `Blizzard_ActionBar/Shared/ActionButton.lua:1081` and Forever `Shared/ActionButton.lua:1125` call `SetAction`, selected by `Blizzard_ActionBar.toc` (Retail 38–42, Forever 22–27); `TooltipDataHandler.lua:586` maps to `GetAction`. Forever `Camelot/PaperDollFrame.lua:2728` supplies the row-hover control through `SetEquipmentSet` (selected by `Blizzard_UIPanels_Game.toc:53`).

`tests/visible_ui_defects.rs::original_equipment_action_first_hover` and `original_equipment_action_second_hover` create two named sets in the original equipment manager, hover the selected row, and check visible tooltip identity on the original action button. Retail drags the row into the action slot; Forever supplies the placed action directly because the equipment-set cursor is not modeled there. The same action button's spell hover is the control.

`tests/forever_visible_ui_16.rs::original_equipment_set_lost_tooltip` and `original_equipment_set_lost_row` cover a saved sword and shield, actual movement into a bag, loss, same-template replacement, and original row refresh with supplied equipment/bag events. `tests/tooltip_equipment_set.rs` asserts the Retail and Forever title/count and reverse lost order separately from PTR unfilled slots. `tests/ui_fix_69.rs` checks the original Retail row hover for a moved, lost, and same-template replacement Main Hand or Head piece.
