# Wrath merchant, loot, mail, trade, world map, taxi and pet stable

The original Wrath FrameXML windows over simulator state. The rules of [wrath-globals](wrath-globals.md) apply. VERIFIED here means read in the Wrath vendor file, not seen in a native client.

## What it must do

### Merchant
- [ ] `MERCHANT_SHOW` opens the window. Each offer shows name, icon and price. VERIFIED consumer: `MerchantFrame.lua`.
- [ ] `GetItemCount(item)` gives the carried and worn count. Wrath FrameXML does not call it; add-ons do. Bank items count only with the second argument; see [item-count](item-count.md).
- [ ] Right click buys. `UseContainerItem` at an open merchant sells. The buyback tab returns the item for the same money.
- [ ] A repair merchant gives the repair cost and repairs from the player's money. See [merchant repair](forever-merchant-repair.md#repair-cost).
- [ ] One purchase is one item and stock is unlimited. INFERRED (the offer model).
- [ ] Honor and arena costs are currencies 1901 and 1900. INFERRED.

### Loot
- [ ] The window lists item rows and a money row. `LootSlot` moves the item to the bags or the money to the player.
- [ ] The last taken slot closes the window with `LOOT_CLOSED`.
- [ ] The money row lists each coin on its own line. INFERRED.
- [ ] When the player is the master looter, a click on an item from the loot threshold on opens the list of the group members (`GetMasterLootCandidate`). `GiveMasterLoot` gives the item to the player or removes it for another member. INFERRED; VERIFIED consumer: `LootFrame.lua:244-308`.

### Mail
- [ ] `GetInboxHeaderInfo`, `GetInboxItem` and `GetInboxText` use the Wrath return order. VERIFIED consumer: `MailFrame.lua`.
- [ ] An opened mail gives its money and attachments. A sent mail takes postage and fires `MAIL_SEND_SUCCESS`.
- [ ] The stationery number of a mail gives its icon and the name of its background; see [letter stationery](mail-claim.md#letter-stationery). The name has no folder and no side number: `MailFrame.lua:465` adds both.

### Trade
- [ ] `InitiateTrade` opens the window with the partner name. Each side can offer items and money.
- [ ] `A_Admin.SetTradeTargetItem` and `SetTradeTargetMoney` (each client) and `AcceptTradeAsTarget` (Wrath) supply the partner.
- [ ] When both accept, items and money move and `TRADE_CLOSED` closes the window. A cancel returns the offer.
- [ ] An incoming offer that does not fit the bags moves nothing and shows `ERR_INV_FULL`. INFERRED.
- [ ] `PickupTradeMoney` and `CancelTradeAccept` are globals only; Wrath has no `C_TradeInfo` table. The money code is the shared `c_trade_info` module.

### World map
- [ ] The map opens on the player's zone, zooms out to continent, world and cosmic maps, and a click opens the zone at that point.
- [ ] Continent and zone names, tile folders and area IDs come from the static table `world_map/zones.rs`.
- [ ] `GetCurrentMapAreaID` is the `WorldMapArea` ID plus 1. INFERRED.
- [ ] Where zone rectangles overlap, a click takes the most central one. INFERRED.
- [ ] Only the player has a position.
- [ ] Zone rectangles come from the Retail `UiMapAssignment` rows. INFERRED equal for the Wrath zones.
- [ ] A quest with a modeled area has an icon on its zone map.
- [ ] `QuestMapUpdateAllQuests` and `QuestPOIGetQuestIDByVisibleIndex` give the quests whose objective area is the shown map, with the quest-log row of each. A collapsed header does not remove a quest. INFERRED from `WorldMap_OpenToQuest` and `WatchFrame_GetCurrentMapQuests`; dungeon floors are ignored.
- [ ] Complete quests come first, then open ones, each group in log order. Complete is the rule of `WorldMapFrame_UpdateQuests`: not failed, and complete or without objectives. The order is INFERRED: the POI button numbers of `WorldMapFrame.lua` and `QuestPOI.lua` have no gaps only with it. No native Wrath image was compared.

### Taxi
- [ ] `A_Admin.OpenTaxiMap` opens the map with its nodes and prices. A flight charges the fare and closes the map.
- [ ] A fare above the player's money fires `UI_ERROR_MESSAGE` with the text only.

### Pet stable
- [ ] Slot 0 is the current pet. Slots 1 to 4 are bought stable slots.
- [ ] `A_Admin.OpenPetStable` opens the window. Pets come from `A_Admin.SetStablePetInfo`.
- [ ] Slot prices are 500, 50000, 500000 and 1500000 copper. INFERRED.

### Events
- [ ] Each trade and close event reaches Lua handlers once. Trade replies wait in the event queue until the next timer pass ([event system](../event-system.md)); merchant and loot close events come at the call.

## Not modeled

- Map overlays, dungeon floors, landmark clicks, party positions, quest POI leader boards.
- A pet moved into slot 0 does not change the summoned pet.

## Implementation inventory

- `src/lua_api/globals/real/wrath_globals/world_trade.rs`: registration and aliases
- `world_trade/{merchant,loot,master_loot,mail,stable,world_map}.rs`, `world_map/{zones,quests}.rs`
- `src/lua_api/globals/real/wrath_trade.rs`: acceptance, settlement, partner side

## Tests asserting this spec

- `tests/wrath_world_trade.rs` and `tests/wrath_world_trade/`
