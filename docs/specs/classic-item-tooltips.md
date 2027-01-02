# Classic item tooltips

The `GameTooltip` setters of merchant, loot and quest reward rows on Mists, Era, Anniversary and Wrath. These clients have no `TooltipDataHandler` accessors on `GameTooltip`. Source: `merchant_loot.rs` and `quest.rs` in `src/lua_api/frame/methods/widgets/tooltip/`.

## What it must do

### Merchant and loot

| Method | Row | Stock caller (Mists; Era and Anniversary where the path differs) |
|---|---|---|
| `SetMerchantItem(index)` | merchant offer | `TBC/MerchantFrame.lua:631`; `Vanilla/MerchantFrame.lua:620` |
| `SetBuybackItem(index)` | buyback entry | `TBC/MerchantFrame.lua:635`; `Vanilla/MerchantFrame.lua:624` |
| `SetMerchantCostItem(index, ordinal)` | part of an extended cost | `Blizzard_MoneyFrame/Classic/MoneyFrame.xml:331` |
| `SetLootItem(slot)` | item loot slot | `Classic/LootFrame.lua:356` |
| `SetLootCurrency(slot)` | currency loot slot | `Classic/LootFrame.lua:361` |
| `SetLootRollItem(rollID)` | group loot roll | `Classic/LootFrame.xml:516` |

Wrath has all of them except `SetLootCurrency`: the 3.3.5a UI does not call it.

The native rules are VERIFIED for Mists 5.5.4.70631 (clean room answer 195, static analysis), except `SetLootCurrency`. Era, Anniversary and Wrath were not examined: the same rules are INFERRED there.

- [ ] No method returns a value. A slot, index or ID argument may be a numeric string; another type raises an error.
- [ ] An item row shows the lines of `SetItemByID` for its item, and `OnTooltipSetItem` runs on the new lines before the tooltip shows.
- [ ] A currency loot slot, and a currency part of a cost, show the lines of `C_TooltipInfo.GetCurrencyByID` of the client. No `OnTooltipSet*` script runs.
- [ ] The cost index is compact and one-based: the currencies with a nonzero ID first, then the items. INFERRED: `GetMerchantItemCostItem` uses the same index. Wrath indexes the items first, because its getters count items only.
- [ ] An empty or unknown row raises no error and keeps the old content.
- [ ] `SetBagItem` and `SetInventoryItem` of an item run `OnTooltipSetItem` on their lines before the tooltip shows, on Mists (VERIFIED, answer 195), Era and Anniversary (INFERRED).

### `GetItem`

- [ ] `GameTooltip:GetItem()` returns the name and the link of the shown item, else two nils. VERIFIED consumer: `local name, link = self:GetItem()` in the Mists `Blizzard_PTRFeedback_Tooltips.lua:54`; Wrath is INFERRED. No stock or wowless source shows a third value.
- [ ] A bag or worn item gives the link of that item, with its enchants and gems. A bare `item:` link gets the catalog color and name (INFERRED). Every other item row gives the catalog link.
- [ ] `OnTooltipSetItem` already sees the new item. A spell, a unit, `SetText`, `ClearLines`, `SetOwner` and `Hide` leave no item. On every client, not only these, `Hide` of a tooltip clears its item link (`release_tooltip_owner`).
- [ ] Retail, PTR and Forever always return two nils.

### `SetCompareItem`

`firstShown, secondShown = first:SetCompareItem(second, source)` fills the comparison tooltips beside `source`. The rules are VERIFIED for Mists 5.5.4 (clean room answers 339 and 346) and INFERRED for Era and Anniversary, which run the same stock `GameTooltip_ShowCompareItem`.

- [ ] Both arguments must be tooltips; another type raises `Usage: <tooltip>:SetCompareItem(shoppingTooltipTwo, primaryMouseover)`.
- [ ] The shown item is the item of `source`, also from a link. Class, level and "is this item worn" are not tested. Without an item, or with nothing worn in its slot, the result is `false, false`. A false result leaves that tooltip as it is.
- [ ] Two worn rings or trinkets: `first` has the item of the higher slot, `second` the other. On Era and Anniversary a ranged weapon, thrown weapon, wand or relic compares with slot 18 (INFERRED).
- [ ] Hand items: `first` has the main hand item if the shown item can go there or the worn one needs both hands, else the off hand item if the shown item can go there or needs both hands. `second` has the off hand item if the shown item needs both hands or can go in each hand, and the worn main hand item does not need both. Dual wield is known from its spell only, and Titan's Grip from its marker.
- [ ] A filled tooltip has `CURRENTLY_EQUIPPED`, the lines of the worn item and, if a stat differs, a blank row, `ITEM_DELTA_DESCRIPTION` and one `TOOLTIP_ITEM_COMPARE_FORMAT` row for each changed stat: shown minus worn. The number shows the color of its color code. A shown item that replaces both hands has one list, in `first`, against the sum of both, below `ITEM_DELTA_MULTIPLE_COMPARISON_DESCRIPTION`.
- [ ] `OnTooltipCleared` runs only if the tooltip had lines. `OnTooltipSetItem` runs before the tooltip shows and before the change rows exist. Armor and jewelry set the owner to `source` with `ANCHOR_PRESERVE`; hand items keep the owner.
- [ ] The tooltip then shows as after each [content setter](classic-tooltip-setters.md): `OnShow` only if it was hidden, and before the change rows. The change rows run no script and no `Show`.
- [ ] A true result means that a worn item was found. Hand items without an owner stay hidden: `Show` removes the item rows, and the change rows are then added to the hidden tooltip.
- [ ] A worn item without a record has only the row `RETRIEVING_ITEM_INFO`, without `CURRENTLY_EQUIPPED`; script, `Show` and result stay the same. UNKNOWN: change rows below it. The simulator adds none and does not fill the tooltip again later.
- [ ] `IsEquippedItem()` is true only while the item that `SetInventoryItem` named is in slot 1 to 19. It is false for a link.
- [ ] `ResetSecondaryCompareItem` and `AdvanceSecondaryCompareItem` have no visible effect and return nothing.
- [ ] Known gaps: the stats are the host-supplied ones of [tooltip comparison](tooltip-comparison.md), in label order and not in stat-ID order. An item without supplied stats has no change rows. The rows for damage per second and sockets, and the skipped and hidden stats, are not modeled.

### `SetHyperlinkCompareItem` (Wrath)

`hasComparison = tooltip:SetHyperlinkCompareItem(link, index, shift, owner)` fills one tooltip with the worn item number `index` for the item of `link`. No native source of Wrath was examined, so everything here is INFERRED. The basis is the stock `GameTooltip_ShowCompareItem` (`GameTooltip.lua:217`) and the public API note of patch 2.1.0 (`data/third-party/warcraft-wiki/patch-api/sources/2.1.0-api-changes.txt:37`).

- [ ] The result is true if there is that comparison item, else false, and false keeps the tooltip as it is.
- [ ] Index 1 and 2 are the first and the second tooltip of `SetCompareItem`, with the same slots, rows and script order. The owner does not change.
- [ ] Each tooltip has the change for its own item, also for a two-hander: Wrath has `ITEM_DELTA_DESCRIPTION`, but no text for two items. The rows use `GREEN_FONT_COLOR` and `RED_FONT_COLOR`, because Wrath has no stat colors and no `TOOLTIP_ITEM_COMPARE_FORMAT`.
- [ ] UNKNOWN: index 3 and `shift`. The stock code asks for index 3 and passes `shift` = 1 from an item tooltip and nil from the auction house. Index 3 gives false; `shift` and `owner` are not read.

### Quest rewards

| Method | Row | Registered on |
|---|---|---|
| `SetQuestItem(type, index)` | reward of the NPC dialog | all four clients |
| `SetQuestLogItem(type, index [, questID])` | reward of a quest in the log | all four clients |
| `SetQuestCurrency(type, index)` | currency reward of the dialog | Mists, Era, Anniversary |
| `SetQuestLogCurrency(type, index [, questID])` | currency reward of a quest in the log | Mists, Era, Anniversary |
| `SetQuestLogSpecialItem(logIndex)` | usable item of a watched quest | Mists, Wrath |

- [ ] The `type` is `reward` or `choice`. The row is the one that the quest getters of the client read: the selected quest, or `questID`; on Wrath the dialog rows come from the open dialog.
- [ ] An item row follows the item rules above, with `OnTooltipSetItem` (not `OnTooltipSetQuest`) before the tooltip shows. A currency row runs no script.
- [ ] A missing item row raises `Invalid quest item in SetQuestItem("type", index)` or `Invalid quest item in SetQuestLogItem("type", index [, questID])` (VERIFIED for Mists; INFERRED for Era and Anniversary). Wrath raises no error: it was not examined.
- [ ] A reward row without item ID, a missing currency row and a quest without watched item keep the old content.

### Currency loot button

- [ ] `GetLootSlotInfo` of a currency slot gives the icon and name of the currency, the quantity of the slot, the currency ID, the quality and `locked = false`, in the order that `Classic/LootFrame.lua:183` reads. Wrath keeps its own 3.3.5a order, which has no currency slot.
- [ ] A coin slot and an unknown item or currency keep the name "Unknown Item".

## Tests asserting this spec

- `tests/classic_item_tooltips.rs` (Mists, Era, Anniversary)
- `tests/tooltip_shown_item.rs` (Mists, Era, Anniversary, Wrath)
- `tests/tooltip_compare_item.rs` (Mists, Era, Anniversary, Wrath)
- `tests/classic_merchant.rs` (Mists, Era, Anniversary)
- `tests/wrath_world_trade/merchant.rs` (Wrath)
- `tests/wrath_world_trade/quest_tooltips.rs` (Wrath)

## Known gaps (current cycle)

- [ ] The simulator has no `required` progress items on these clients, so that `type` has no row.
- [ ] Native item rows can show conditional lines of the item object: binding, refund time, trade time and price (with `OnTooltipAddMoney`). The simulator shows the item data only. UNKNOWN: the price and stack format.
- [ ] On Wrath `SetHyperlink`, `SetItemByID`, `SetBagItem`, the trade and the mail item setters run `OnTooltipSetItem` after the tooltip shows, and `SetInventoryItem` runs no item script.
