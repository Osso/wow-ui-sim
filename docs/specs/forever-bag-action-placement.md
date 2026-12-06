# Forever ordinary item action placement

- VERIFIED: Forever `Blizzard_UIPanels_Game/Mainline/ContainerFrame.lua:1830–1835` invokes the original item-button drag route; `Blizzard_ActionBar/Shared/ActionButton.lua:1441–1445,1575–1576` passes the slot to PlaceAction. The existing GetActionInfo projects item-ID cursor bindings as `item`.
- INFERRED: Placing a bag item on a Forever action slot restores the owned stack to its source bag slot, binds the action to its item ID, and clears the cursor. A binding supplies the existing item icon and tooltip; it can be picked up as an item-ID action without moving the stack. An occupied source bag slot prevents placement instead of losing the owned item.
- UNKNOWN: Native item action identity after ownership changes, replacement rules, and exact cursor settlement sequence.
