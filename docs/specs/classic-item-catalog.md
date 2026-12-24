# Classic item classes and subclasses

Clients: Era, Anniversary (vanilla content), Mists.

## Data

- VERIFIED: `data/db2/<build>/ItemClass.csv` and `ItemSubClass.csv` are wago.tools exports; provenance is beside them.
- `tools/gen_classic_item_catalog.py` writes `data/classic-item-catalog-{era,mists}.json`.
- VERIFIED: Anniversary uses the Era rows because the simulator's Anniversary profile runs vanilla content. A 2.5.5 export was not available.

## Behavior

- `GetItemClassInfo` / `C_Item.GetItemClassInfo` return `ClassName_lang`.
- `C_Item.GetItemSubClassInfo` returns the verbose name, else the display name (INFERRED); an unknown pair returns nil.
- `GetAuctionItemSubClasses(classID)`, and `C_AuctionHouse.GetAuctionItemSubClasses(classID)` as a table, return the subclass IDs without `DisplayFlags` bit 2, sorted stably by `AuctionHouseSortOrder` (VERIFIED on Mists, INFERRED on Era and Anniversary). INFERRED: equal values keep the record order.
- VERIFIED: Mists hides every projectile and quiver row, so both lists are empty there; `Classic/Blizzard_AuctionData.lua:453-465` shows these categories only up to Wrath.
- INFERRED: Mists class 17 subclasses are the ten `BATTLE_PET_NAME_*` families.
- INFERRED from Wrath `ChatFrame.lua:1033` and `CastSequenceManager.lua` and `CastRandomManager.lua` of Retail, PTR and Forever, on all clients: `GetItemInfo` and `C_Item.GetItemInfo` give no values for a text that names no item, for example a spell name. An item name, an item link and `item:ID` give the item. Tests: `tests/item_info_names.rs`.
- Known gap: an item ID without a row gives a placeholder with the name "Unknown".
- `C_Item.GetItemInventorySlotInfo` returns the `INVTYPE_*` string of the inventory type.
