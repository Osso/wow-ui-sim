# Placement of a received item

A merchant purchase, a commodity purchase and a crafted product use one placement in the bags.

## What it must do

- [ ] Choice of the simulator, not a client fact (clean room answer 287, part 5: the server decides the order): the item first fills the stacks with room of the carried bags, in slot order. Then it takes free slots of the general bags.
- [ ] No stack exceeds the stack limit of the item. A larger count makes several stacks. An item without a record does not stack.
- [ ] Only stacks with equal item data merge: link, durability, appearance and the records of the item identity (refund, binding).
- [ ] Another item never loses its slot.
- [ ] INFERRED: without room for the full count nothing changes: a merchant sells nothing, a commodity purchase fails and costs nothing, a craft keeps the reagents. The native result with full bags is UNKNOWN for commodities and crafts.
- [ ] `BAG_UPDATE` names each changed bag.

## Known gaps

- A bag with a family (quiver, herb bag) gives no free slot.
- A room test does not count a slot that the used reagents free.

## Implementation inventory

- `src/c_api/bag_placement.rs`: `plan_placement` and `Placement::store`.
- `src/lua_api/globals/real/merchant_purchases.rs`, `src/c_api/auction_commodity.rs`, `src/c_api/crafting_execution.rs`, `src/c_api/classic_professions/mod.rs`: the callers.

## Tests asserting this spec

- `tests/bag_placement.rs`
- `tests/classic_profession_panels.rs`: `a_crafted_stack_respects_the_limit`, `a_crafted_item_does_not_stack_in_the_first_bank_bag`
