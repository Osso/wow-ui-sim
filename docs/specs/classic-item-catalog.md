# Classic item classes and subclasses

Clients: Era, Anniversary (vanilla content), Mists.

## Data

- VERIFIED: `data/db2/<build>/ItemClass.csv` and `ItemSubClass.csv` are wago.tools exports; provenance is beside them.
- `tools/gen_classic_item_catalog.py` writes `data/classic-item-catalog-{era,mists}.json`.
- VERIFIED: Anniversary uses the Era rows because the simulator's Anniversary profile runs vanilla content. A 2.5.5 export was not available.

## Behavior

- `GetItemClassInfo` / `C_Item.GetItemClassInfo` return `ClassName_lang`.
- `C_Item.GetItemSubClassInfo` returns the verbose name, else the display name (INFERRED); an unknown pair returns nil.
- `GetAuctionItemSubClasses(classID)` returns the subclass IDs without `DisplayFlags` bit 2, sorted stably by `AuctionHouseSortOrder` (VERIFIED on Mists, INFERRED on Era and Anniversary). INFERRED: equal values keep the record order.
- INFERRED: Mists class 17 subclasses are the ten `BATTLE_PET_NAME_*` families.
- INFERRED from Wrath `ChatFrame.lua:1033` and `CastSequenceManager.lua` and `CastRandomManager.lua` of Retail, PTR and Forever, on all clients: `GetItemInfo` and `C_Item.GetItemInfo` give no values for a text that names no item, for example a spell name. An item name, an item link and `item:ID` give the item. Tests: `tests/item_info_names.rs`.
- `GetItemInfo` and `C_Item.GetItemInfo` give no values for an item ID without a catalog row (VERIFIED on Mists and Retail for a missing item, clean room answer 113, item 9; INFERRED elsewhere).
- A failed lookup sends `GET_ITEM_INFO_RECEIVED(itemID, false)` once for each ID, after the call. A known missing item sends no event (VERIFIED on Mists and Retail, item 14). INFERRED: the lookup of an ID without a row fails. UNKNOWN: when the client asks again.
- `RequestLoadItemDataByID` sends only `ITEM_DATA_LOAD_RESULT(itemID, success)`, on all clients. INFERRED: during the call. The Classic `Item.lua:257` drops the callbacks of a failed item. Tests: `tests/item_info_names.rs`, `tests/c_item_probes.rs`.
- Known gap: the catalog has 2687 rows, so many real items count as missing. On Retail seven reward items of `shipped_scenario/honor.rs` have no row, so their tooltip (`Blizzard_PVPUI.lua:2069`) has no item name. The icon stays.
- Known gap: Wrath sends no event (UNKNOWN; its FrameXML does not name it).
- `C_Item.GetItemInventorySlotInfo` returns the `INVTYPE_*` string of the inventory type.
