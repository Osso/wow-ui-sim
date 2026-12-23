# Enchants and gems of a moved item

An item keeps its enchant and gems when it moves between the equipment, the bags, the bank, a trade, a letter and the auction house.

## Model

- A worn item (`EquippedItem`) has an enchant ID and three gem IDs.
- A container item (`BagItem`) keeps them in its item link: field 1 after the item ID is the enchant, fields 2 to 4 are gems.
- The two forms change into each other when the item is put on or taken off. An item without enchant and gems keeps no link of its own and shows the catalog link.

INFERRED: gem fields hold gem item IDs on all clients, as `C_Item.GetItemGemID` reads them. UNKNOWN: the native Wrath 3.3.5 gem fields can be enchant IDs.

## What it must do

- [ ] Put on and take off by cursor, right click, equipment set and classic bag slot keep enchant and gems.
- [ ] `GetInventoryItemLink`, `C_Item.GetItemLink` and the comparison tooltip show the worn item's own enchant and gems.
- [ ] A trade offer shows the item's own link. A cancelled trade gives the same item back.
- [ ] A letter carries the whole item: link, durability and identity. The draft, the inbox and the received item show the same link. A letter supplied by the admin API has a catalog item.
- [ ] A cancelled classic auction mails the same item back.
- [ ] Guild bank and buyback links are the item's own link.
- [ ] Wrath: the socket panel of a bag item reads the socket types of the item record and the gems of the link. An accepted gem is written to the link, so it stays when the item is put on.

## Known gaps

- A worn item keeps no other link data. Suffix, bonus IDs and modifiers of a bag item are lost when it is put on.
- Retail `GetCursorInfo` gives a link built from the item ID (WM46).
- An item bought at the auction house, received in a trade or looted has no enchant or gems, because its source has only an item ID.
- Retail and Forever: the socket panel of a bag item reads the supplied socket rows, not the link.

## Implementation inventory

- `src/c_api/item_spell/item_attachments.rs`: both directions and the Wrath gem write.
- `src/c_api/container_inventory.rs`, `src/c_api/classic_bag_slots.rs`, `src/c_api/item_spell/c_equipment_set/retail_relocation.rs`: put on and take off.
- `src/lua_api/state_types/collections.rs`: `MailAttachment.owned_item`.

## Tests

- `tests/item_attachments.rs`. Not run yet. The modern auction house return has no test of its own.
