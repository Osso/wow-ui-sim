# Enchants and gems of a moved item

An item keeps its enchant and gems when it moves between the equipment, the bags, the bank, a trade, a letter and the auction house.

## Model

- A worn item (`EquippedItem`) has an enchant ID and three gem IDs.
- A container item (`BagItem`) keeps them in its item link: field 1 after the item ID is the enchant, fields 2 to 4 are gems.
- The two forms change into each other when the item is put on or taken off. An item without enchant and gems keeps no link of its own and shows the catalog link.

Gem fields of a link:
- INFERRED: Wrath holds the enchantment ID of the gem. Source: "Embedded gems re-use EnchantId indices" (https://addonstudio.org/wiki/WoW:ItemString). The clean room has no evidence (request 99).
- Other clients hold the gem item ID, as `C_Item.GetItemGemID` reads it. The Mists, Era and Anniversary vendor sources show no other format.

A worn item has gem item IDs on all clients. The Wrath pairs come from the 3.4.3.53788 tables, because no 3.3.5 table is available: `ItemSparse.Gem_properties`, `GemProperties.Enchant_ID` and `SpellItemEnchantment.GemItemID`.

## What it must do

- [ ] Put on and take off by cursor, right click, equipment set and classic bag slot keep enchant and gems.
- [ ] `GetInventoryItemLink`, `C_Item.GetItemLink` and the comparison tooltip show the worn item's own enchant and gems.
- [ ] A trade offer shows the item's own link. A cancelled trade gives the same item back.
- [ ] A letter carries the whole item: link, durability and identity. The draft, the inbox and the received item show the same link. A letter supplied by the admin API has a catalog item.
- [ ] A cancelled classic auction mails the same item back.
- [ ] Guild bank and buyback links are the item's own link.
- [ ] Wrath: `GetContainerItemGems` gives gem item IDs from the enchantments in the link.
- [ ] Wrath: the global `GetItemGem` gives the name and link of the gem item that belongs to the enchantment in the link. Only an item with a gem enchantment goes into a socket.
- [ ] Wrath: the socket panel of a bag item reads the socket types of the item record and the gems of the link. An accepted gem is written to the link, so it stays when the item is put on.

## Known gaps

- Wrath: six enchantments belong to more than one gem item. After a move, such a gem reads as the item that `SpellItemEnchantment` names.
- Wrath: a gem field with an unknown enchantment ID is lost when the item is put on.

- A worn item keeps no other link data. Suffix, bonus IDs and modifiers of a bag item are lost when it is put on.
- Retail `GetCursorInfo` gives a link built from the item ID (WM46).
- An item bought at the auction house, received in a trade or looted has no enchant or gems, because its source has only an item ID.
- Retail and Forever: the socket panel of a bag item reads the supplied socket rows, not the link.

## Implementation inventory

- `src/c_api/item_spell/item_attachments.rs`: both directions and the Wrath gem write.
- `src/c_api/item_spell/gem_link_field.rs`, `tools/gen_wrath_gems.py`: the gem field of a link.
- `src/c_api/container_inventory.rs`, `src/c_api/classic_bag_slots.rs`, `src/c_api/item_spell/c_equipment_set/retail_relocation.rs`: put on and take off.
- `src/lua_api/state_types/collections.rs`: `MailAttachment.owned_item`.

## Tests

- `tests/item_attachments.rs`. Not run yet. The modern auction house return has no test of its own.
