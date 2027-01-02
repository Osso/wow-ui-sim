# Placement of a received item

A merchant purchase, a commodity purchase and a crafted product use one placement in the bags.

## What it must do

- [ ] Choice of the simulator, not a client fact (clean room answer 287, part 5: the server decides the order): the item first fills the stacks with room of the carried bags, in slot order. Then it takes free slots of the general bags.
- [ ] No stack exceeds the stack limit of the item. A larger count makes several stacks. An item without a record does not stack.
- [ ] Only stacks with equal item data merge: link, durability, appearance and the records of the item identity (refund, binding).
- [ ] Another item never loses its slot.
- [ ] Without room for the full count nothing changes: a merchant sells nothing, a commodity purchase costs nothing and keeps its quote, a craft keeps the reagents. The client does not refuse (VERIFIED on Retail for merchant and commodity, INFERRED for a craft, clean room answer 287); the simulator plays the server, whose rule is UNKNOWN.
- [ ] A purchase or craft refused for room sends `UI_ERROR_MESSAGE` with `ERR_INV_FULL` and the `LE_GAME_ERR_INV_FULL` number of the client; Wrath sends the text only. INFERRED: the server gives this error to a merchant purchase and a craft. A commodity purchase sends no `COMMODITY_PURCHASE_FAILED` then (VERIFIED on Retail).
- [ ] A held offer that is dropped on a bag without room gives `ERR_BAG_FULL`, and one on a used slot `ERR_CANT_STACK`. Nothing is paid, and the cursor is empty. INFERRED: both errors.
- [ ] `BAG_UPDATE` names each changed bag.

## Known gaps

- A bag with a family (quiver, herb bag) gives a free slot only to an offer that the player drops on it. The simulator has no bag family of an item, so it does not test the fit.
- A room test does not count a slot that the used reagents free.

## Implementation inventory

- `src/c_api/bag_placement.rs`: `plan_placement`, `plan_placement_in_bag` and `Placement::store`.
- `src/lua_api/globals/real/merchant_purchases.rs`, `src/c_api/auction_commodity.rs`, `src/c_api/crafting_execution.rs`, `src/c_api/classic_professions/mod.rs`: the callers.

## Tests asserting this spec

- `tests/bag_placement.rs`
- `tests/merchant_cursor.rs`: `a_purchase_dropped_on_a_profession_bag_goes_into_it`
- `tests/classic_profession_panels.rs`: `a_crafted_stack_respects_the_limit`, `a_crafted_item_does_not_stack_in_the_first_bank_bag`, `a_craft_without_room_shows_the_inventory_error`
