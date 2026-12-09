# Retail audit 48: inventory, Calendar, and Toy Box

VERIFIED: The Retail audit reproduced two inputs for each route through the installed Blizzard controls. The [replays](../../../tests/ui_fix_67.rs) use those controls, not replacements for the API or handlers.

| Route | Producer boundary and evidence limit |
|---|---|
| Split deletion dialog | VERIFIED: `Blizzard_StaticPopup_Game/GameDialogDefs.lua:1533–1554` selects `ClearCursor` on **No** and `DeleteCursorItem` on **Yes**. R88h237 observes non-extracting native staging. INFERRED: roll back the simulator's extracted units to their same source; native alternate-slot behavior is UNKNOWN. |
| Equip Set | VERIFIED: `Blizzard_FrameXML/Mainline/EquipmentManager.lua:259–266` checks the lock observation and requests the set once. R88h237 verifies saved item-instance references. INFERRED: locally swap the saved item with its replacement; native destinations and whole-set failure policy are UNKNOWN. |
| Calendar rows and links | VERIFIED: `Blizzard_Calendar/Mainline/Blizzard_Calendar.lua:1098–1116,2409–2447` handles opening notifications and row clicks; `Blizzard_UIPanels_Game/Mainline/ItemRefHandlers.lua:179–192` passes three strings unchanged. INFERRED: accept the decimal tuple after existing secret checks and signal after storing the selection. Native malformed and secret string behavior and request timing are UNKNOWN. |
| Active Toy Box | VERIFIED: `Blizzard_Collections/Mainline/Blizzard_CollectionTemplates.lua:8–46` repaints an open toy button on `SPELL_UPDATE_COOLDOWN`. INFERRED: add that notification to supplied toy updates without removing the bag event. The native event order and toy effects are UNKNOWN. |
| Carryover | VERIFIED (R88h235): equipped repair shortfall selects reporter 47 and generic merchant checkout clears before offer lookup. INFERRED: use the existing `LE_GAME_ERR_NOT_ENOUGH_MONEY` Lua message type and return the simulator's extracted bag item to its source. The native Lua payload is UNKNOWN. Trade edit stays UNKNOWN and unchanged. |

## Sources

- [Original consumer tests](../../../tests/ui_fix_67.rs)
- [Cursor transfer contract](../../specs/cursor-item-transfer.md), [equipment set contract](../../specs/equipment-set-command.md), [Calendar selection](../../specs/calendar-event-selection.md), and [Toy Box cooldown](../../specs/toy-cooldown-visibility.md)
- [Equipped repair](../../specs/retail-inventory-transactions.md) and [generic merchant checkout](../../specs/bag-purchase-and-merchant-actions.md)
