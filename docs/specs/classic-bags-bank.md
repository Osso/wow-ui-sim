# Classic bags, bank and keyring

Mists, Era, Anniversary (Vanilla interface) and Wrath use the simulator's one bag model (`bag_items`, `bag_info`) with their own container and inventory numbers.

## Numbers

| | Mists | Era, Anniversary | Wrath |
|---|---|---|---|
| Carried bags 1..4, inventory slots | 31..34 (V) | 31..34 (I) | 20..23 (I) |
| Bank items, inventory slots | 60..87 (V) | 40..63 (I) | 40..67 (I) |
| Bank bag containers | 5..11 (V) | 5..10 (I) | 5..11 (I) |
| Bank bags, inventory slots | 88..94 (V) | 68..73 (I) | 68..74 (I) |
| Keyring (-2), 32 slots, inventory | 107..138 (V) | 87..118 (I) | 87..118 (I) |

V = VERIFIED (clean-room answers 90 and 91, Mists 5.5.4). I = INFERRED. Era and Anniversary follow the FrameXML `CONTAINER_BAG_OFFSET = 30` and `BANK_CONTAINER_INVENTORY_OFFSET = 39`; the second constant is stale on Mists, so their bank numbers are doubtful. Wrath follows the 3.3.5 FrameXML. No image exists for these three clients.

## What it must do

- [ ] Only the client's Lua defines `NUM_BAG_SLOTS` (4). The simulator does not seed it, or `NUM_TOTAL_EQUIPPED_BAG_SLOTS`, which no classic Lua file defines. INFERRED: the classic native client does not define it.
- [ ] Every carried bag opens with its name, portrait, 16 slots, item icons, counts and tooltips. The character starts with a Traveler's Backpack in each carried bag slot.
- [ ] VERIFIED (Mists): `C_Container.ContainerIDToInventoryID` returns nothing for a container without an inventory slot.
- [ ] VERIFIED (Mists): `BankButtonIDToInvSlotID(id, isBag)` reads a bank bag only when `isBag` is a number.
- [ ] VERIFIED (Mists): `GetFirstBagBankSlotIndex()` is 28. `GetNumBankSlots()` returns the bought count and whether no slot is left.
- [ ] Bank bag slot prices come from `BankBagSlotPrices` (wago.tools: Era 1.15.9.71313, Mists 5.5.4.71317, 3.4.3.54261 for Wrath, INFERRED).
- [ ] VERIFIED (Mists): `PurchaseSlot()` sends a request and fires no event. The answer takes the money, adds the slot and fires `PLAYERBANKBAGSLOTS_CHANGED` (no argument) and `PLAYER_MONEY` on the next timer pass (order INFERRED). Too little money raises `UI_ERROR_MESSAGE` with `ERR_BANKSLOT_INSUFFICIENT_FUNDS`, Lua value 306 (clean room request 109). INFERRED: the same error on Wrath, Era and Anniversary; its number there is UNKNOWN.
- [ ] VERIFIED (Mists): a change of bank item slot `s` fires `PLAYERBANKSLOTS_CHANGED(s)` and no `BAG_UPDATE(-1)`; a change of bank bag slot `k` fires it with `28 + k`; a change inside a bank bag fires `BAG_UPDATE(container)`.
- [ ] VERIFIED (Mists): a change of a bag slot fires `BAG_CLOSED` if a bag left, `BAG_UPDATE` if a bag entered, then `BAG_CONTAINER_UPDATE` (not on Wrath). INFERRED: `BAG_UPDATE_DELAYED` follows.
- [ ] `A_Admin.OpenBank()` opens the bank. VERIFIED (Mists): `CloseBankFrame()` fires `BANKFRAME_CLOSED`, then `PLAYER_INTERACTION_MANAGER_FRAME_HIDE(8)`, only while the bank is open.
- [ ] Items move between bags, bank, bank bags and keyring by click and drag. A right click at the open bank moves the item to the first free slot on the other side.
- [ ] A bag goes into a bought bank bag slot and opens from its button. A bag with contents stays in its slot.
- [ ] All seven clients: a bag that leaves its slot (cursor, swap, destroy, refund) leaves no item, no link and no slots; it counts only where it is. Another bag sets the size and family of the slot. INFERRED for Retail, PTR and Forever: a bag with contents stays in its slot, and the bag events are those of Mists.
- [ ] `ClearCursor()` puts a held item back (INFERRED); on Retail, PTR and Forever this rule adds only a held bag from a bag slot.
- [ ] The keyring takes items of class 13. Uncataloged items pass, because the catalog has one key.
- [ ] VERIFIED (Mists): `IsKeyRingEnabled()` is false while container -2 has 32 slots. INFERRED: Era and Anniversary enable it.
- [ ] Wrath `GetContainerItemInfo` returns `texture, count, locked, quality, readable, lootable, link`, `locked` as 1 or nil; `HasKey` returns 1 or nil.
- [ ] INFERRED: the portrait of container 0 is `Interface\Buttons\Button-Backpack-Up`; Vanilla tracks no backpack currency.

## Implementation inventory

- `crates/sim-inventory/src/lib.rs`: carried bag inventory slots.
- `src/lua_api/state/classic_bag_layout.rs`: numbers and prices per client.
- `src/c_api/classic_bag_slots.rs`: bag slots of all clients (`take_bag` is the one way out), bank and keyring mirrors, bank transfers, events.
- `src/lua_api/globals/real/classic_bank.rs`, `classic_keyring.rs`, `wrath_containers.rs`: globals.

## Tests asserting this spec

- `tests/classic_bags_bank.rs`: original frames of the four clients.
- `tests/carried_bag_range.rs`: the two bag slot constants before and after the client UI loads, all clients. Not run yet.
- `tests/bag_slot_changes.rs`: bags on and off, all clients. Not run yet.
- `tests/inventory_counts.rs`, `tests/close_frames.rs`: container numbers and bank close.

## Known gaps

- UNKNOWN: Era and Anniversary native inventory numbers, key capacity of bags, event order outside the items above.
- The catalog holds two bags (4500, 21841). Sizes and families of all bags come from `ItemSparse` (`tools/gen_bag_capacities.py`); a bag that a client lacks has its Retail values.
- Retail, PTR and Forever: only a reagent bag goes into the reagent bag slot, and a received item does not go into that bag. The item data has no crafting-reagent flag, so the bag does not refuse another item that the player puts there, and a received reagent goes into a general bag.
- UNKNOWN: a native swap of two bags with contents. Here the slot keeps its bag.
- `GetContainerItemPurchaseInfo`, `ShowContainerSellCursor` and `SocketContainerItem` are not modeled on the classic clients.
- Mists `ContainerFrame_Shared.lua:944` calls `SetTexture` on a string when it opens the keyring. No Mists button opens it.

## Out of scope

Guild bank, void storage, bag sorting and bag filters.
