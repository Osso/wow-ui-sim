# Totem bar

The totem bar has the actions 133 to 144: three pages with one action for each of the four totem slots. The behavior comes from clean-room answer 548 (Retail); for the other clients it is INFERRED.

## What it must do

- [ ] The host supplies the totem spells of each slot with `A_Admin.SetMultiCastTotemSpells(totemSlot, spellID, ...)`. The simulator has no spell data for this, so the default is empty.
- [ ] `GetMultiCastTotemSpells(slot)` returns each spell as a separate value. The argument is a totem slot or an action (INFERRED from `MultiCastActionBarFrame.lua`). Without spells it returns nothing.
- [ ] `SetMultiCastSpell(slot, spellID)` changes only the actions 133 to 144; no other action changes (VERIFIED). Spell 0 or no spell clears the action (INFERRED). When neither argument is a number, the error is `Usage: SetMultiCastSpell(slot, spellID)`.
- [ ] A change fires `ACTIONBAR_SLOT_CHANGED` with the action and queues one `ACTIONBAR_UPDATE_COOLDOWN` for the next update. The same spell again does nothing. `UPDATE_MULTI_CAST_ACTIONBAR` does not fire (VERIFIED: it is a different event).
- [ ] A spell that does not belong to the slot is refused with the game error `ERR_MULTI_CAST_ACTION_TOTEM_S` (VERIFIED). The name in the text is that of the totem category (INFERRED).

## Tests asserting this spec

- `tests/multi_cast_totems.rs`
