# Obliterum Forge (Retail, PTR and Forever)

The rules of the client are VERIFIED by clean-room answer 542 unless noted.

## What it must do

- [ ] `C_TradeSkillUI.GetObliterateSpellID()` gives 193024.
- [ ] `DropPendingObliterateItemFromCursor()` makes the item of the cursor the pending item, clears the cursor and gives true. The item keeps its slot and is locked.
- [ ] An item without the obliteration flag stays on the cursor. The function gives false, without an event or an error message.
- [ ] A cursor without an item resets the pending item and gives true. Without a player there is no value and no change.
- [ ] `CanObliterateCursorItem()` gives true when the item of the cursor is eligible, and changes nothing. Without a player there is no value.
- [ ] `OBLITERUM_FORGE_PENDING_ITEM_CHANGED` comes only when the pending item changes.
- [ ] `ObliterateItem()` casts the spell on the pending item when the forge is open and an item is pending; the spell does not wait for a click on an item. If not, it does nothing.
- [ ] INFERRED: the item leaves its slot when the cast succeeds. An interrupted cast destroys nothing.

## Host data

- `A_Admin.SetObliterateItemEligible(itemID, eligible)` supplies the flag, which our item data does not have.
- `A_Admin.SetPendingObliterateItem(itemID, link)` shows an item that is not in a slot.

## Not modeled

- What the server gives for the item is UNKNOWN: nothing is added to the bags.
- Forever has no record of the spell, so the cast does not start there.

## Tests

`tests/forever_panel_state.rs`, `tests/visible_ui_defects.rs` (Retail panel).
