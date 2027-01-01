# Events of the owned items

One owner, `crates/sim-base/src/c_api/owned_stock.rs`, sends the events that follow a change of what the player owns: use, loot, purchase, sale, trade, mail, auction, split, merge, delete, quest item, craft and the `A_Admin` functions.

## What it must do

- [ ] Order of a change in bags: `ACTIONBAR_SLOT_CHANGED(slot)` for each action slot of a changed item, also of a macro; `BAG_UPDATE(bag)` for each changed bag; `BAG_UPDATE_DELAYED` once; `ITEM_COUNT_CHANGED(itemID)` for each item of which the player owns more or less. VERIFIED on Retail and Mists for a used stack (clean room answers 308 and 309). INFERRED: the other changes and the other clients.
- [ ] `ITEM_COUNT_CHANGED` exists on Retail, PTR and Forever. VERIFIED: Retail sends it and Mists does not. INFERRED: PTR and Forever as Retail, the others as Mists.
- [ ] A move sends no slot event and no `ITEM_COUNT_CHANGED`. A split or a merge changes the stacks, so it sends the slot events only. INFERRED: so does a deposit in a bank, which the button does not count.
- [ ] INFERRED: an item in a trade offer or in the sell slot of the auction house still belongs to the player. Its `ITEM_COUNT_CHANGED` comes when the trade or the post completes, and a canceled one sends none.
- [ ] A change of a worn item sends the slot events and `ITEM_COUNT_CHANGED` with its own events, and no bag event.
- [ ] The items present at the start and at login are known; they send no event. The items of an imported [server snapshot](server-snapshot-bags.md) are known before its bag events.

`BAG_UPDATE_DELAYED` is queued on the clients. The simulator sends it at once, in the same order.

A charge of an item is no change of a stack: see [item use](item-use.md#stack).

## Separate contracts

These keep their own events around the common ones: [bank slots and cursor](cursor-item-transfer.md), [equipment](item-equip-by-name.md), [classic professions](classic-professions.md), [bag sort](retail-bag-sort.md), [server snapshot](server-snapshot-bags.md).

## How it works

The senders of the bag events call the owner after the change. It compares the items with those of the last call. No caller names the items that it changed.

## Tests asserting this spec

`tests/owned_item_events.rs`; `tests/item_use.rs` for a used stack.

## Known gaps

- `GetQuestReward` gives no item: the model of a turn-in has no transfer of the rewards.
- A change of `SimState::bag_items` from Rust that nobody published sends nothing itself; it can show later as `ACTIONBAR_SLOT_CHANGED` or `ITEM_COUNT_CHANGED`, with the next bag event.
