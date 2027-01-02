# Classic item classes and subclasses

Clients: Era, Anniversary (vanilla content), Mists.

## Data

- VERIFIED: `data/blizzard/db2/<build>/ItemClass.csv` and `ItemSubClass.csv` are wago.tools exports; provenance is beside them.
- `tools/gen_classic_item_catalog.py` writes `data/blizzard/classic-item-catalog-{era,mists}.json`.
- VERIFIED: Anniversary uses the Era rows because its client is the same 1.15.9 product and build.

## Behavior

- `GetItemClassInfo` / `C_Item.GetItemClassInfo` return `ClassName_lang`.
- `C_Item.GetItemSubClassInfo` returns the verbose name, else the display name (INFERRED); an unknown pair returns nil.
- `GetAuctionItemSubClasses(classID)`, and (Mists only) `C_AuctionHouse.GetAuctionItemSubClasses(classID)` as a table, return the subclass IDs without `DisplayFlags` bit 2, sorted stably by `AuctionHouseSortOrder` (VERIFIED on Mists, INFERRED on Era and Anniversary). INFERRED: equal values keep the record order.
- VERIFIED: Mists hides every projectile and quiver row, so both lists are empty there; `Classic/Blizzard_AuctionData.lua:453-465` shows these categories only up to Wrath.
- INFERRED: Mists class 17 subclasses are the ten `BATTLE_PET_NAME_*` families.
- INFERRED from Wrath `ChatFrame.lua:1033` and `CastSequenceManager.lua` and `CastRandomManager.lua` of Retail, PTR and Forever, on all clients: `GetItemInfo` and `C_Item.GetItemInfo` give no values for a text that names no item, for example a spell name. The name of an item that the player has, an item link and `item:ID` give the item. Tests: `tests/item_info_names.rs`.
- `GetItemInfo` and `C_Item.GetItemInfo` give no values for an item ID without an `ItemSparse` row (VERIFIED on Mists and Retail, clean room answers 113 and 129; INFERRED elsewhere). See [client item tables](client-item-tables.md).
- A failed lookup sends `GET_ITEM_INFO_RECEIVED(itemID, false)` once for each ID, after the call. A known missing item sends no event (VERIFIED on Mists and Retail, item 14). INFERRED: the lookup of an ID without a row fails. UNKNOWN: when the client asks again.
- `RequestLoadItemDataByID` sends only `ITEM_DATA_LOAD_RESULT(itemID, success)`, on all clients. INFERRED: during the call. The Classic `Item.lua:257` drops the callbacks of a failed item. Tests: `tests/item_info_names.rs`, `tests/c_item_probes.rs`.
- Known gap: Wrath sends no event (UNKNOWN; its FrameXML does not name it).
- `C_Item.GetItemInventorySlotInfo` returns the `INVTYPE_*` string of the inventory type.
