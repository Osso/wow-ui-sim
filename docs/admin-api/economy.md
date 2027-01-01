# Economy & Items

### A_Admin.SetMoney(copper)

Sets the player's total money in copper.

- **copper** `number` -- Total copper amount. Conversion: 1 gold = 10,000 copper (10 silver per gold, 100 copper per silver).
- **Affects:** `GetMoney()`
- **Fires:** `PLAYER_MONEY` synchronously after storing the supplied balance. The original wallet displays read the new balance. Native equal-write policy is UNKNOWN (Forever audit 52).
- **Example:**
```lua
A_Admin.SetMoney(1000000)   -- 100 gold
A_Admin.SetMoney(50000)     -- 5 gold
print(GetMoney())           -- 50000

-- Build from components
local gold, silver, copper = 10, 5, 23
A_Admin.SetMoney(gold * 10000 + silver * 100 + copper)
```

### A_Admin.SetAccountCharacterCurrencyData(currencyID, sources)

Supplies account-character currency balances for transfer UI tests.

- **currencyID** `number` -- Currency ID.
- **sources** `table[]` -- Character records with `characterGUID`, `characterName`, `fullCharacterName`, and `quantity` fields. The quantity must be a nonnegative integer.
- **Affects:** `C_CurrencyInfo.FetchCurrencyDataFromAccountCharacters(currencyID)` after account data completes.

```lua
A_Admin.SetAccountCharacterCurrencyData(1792, {
    { characterGUID = "Player-2-00000002", characterName = "Source", fullCharacterName = "Source-Realm", quantity = 200 },
})
```

### A_Admin.SetAccountCurrencyTransferEnabled(enabled)

Sets whether account currency transfer is enabled by the server.

- **enabled** `boolean`
- **Affects:** `C_CurrencyInfo.CanTransferCurrency(currencyID)`

### A_Admin.SetCurrencyTransferRules(currencyID, rules)

Supplies currency-specific transfer eligibility inputs. Fields that are not supplied remain unknown.

- **currencyID** `number` -- Currency ID.
- **rules** `table` -- Optional boolean fields: `faction_key_0`, `faction_key_1`, `award_condition_met`, `quantity_cap_reached`, and `weekly_cap_reached`.
- **Affects:** `C_CurrencyInfo.CanTransferCurrency(currencyID)`

### A_Admin.SetBagItemBattlePay(bagID, slotIndex, classified)

Supply the battle-pay classification of an occupied bag slot (Retail and Forever public query). The classification belongs to the owned item, not its template ID or slot. `C_Container.IsBattlePayItem` returns false for a missing item. The original bag button uses the classification to select its battle-pay or normal new-item texture. INFERRED: the host supplies this status; the simulator does not determine purchase origin. No event is emitted by this setter.

### A_Admin.SetBagItemDurability(bagID, slotIndex, current, maximum)

Supplies the durability pair of an existing bag item on every profile. `maximum` must be positive and `current` must be between 0 and `maximum`. Nil `maximum` clears the pair. An empty bag slot raises an error.

- **Affects:** `C_Container.GetContainerItemDurability(bagID, slotIndex)` (every client except Wrath) and the Wrath `GetContainerItemDurability` global.

### A_Admin.SetItemTooltipSellPriceQuantities(itemID, currentQuantity, preparedMaxQuantity)

Supplies the Retail no-instance SellPrice quantity pair for one item. Both quantities must be unsigned integers. Passing nil for either quantity clears the pair. The producer uses the prepared maximum only when it exceeds the current quantity; it does not derive either value from `Stackable`.

### A_Admin.SetItemTooltipSocketProjection(bagID, slotIndex, rows)

Supplies socket metadata for an existing carried bag item on Retail and WoW Forever. `bagID` is 0–4 and `slotIndex` is positive. Each row requires at least one of `socketType` (nonempty string), `gemIcon` (nonempty string), or `gemItemID` (unsigned integer). Nil or an empty table clears the projection. `GetInventoryItemByID` copies the selected instance's rows; no row is inferred from the item catalog.

### A_Admin.SetEquippedItemGUID(slot, guid)

Supplies or clears the opaque GUID used by `C_TooltipInfo.GetInventoryItemByID` for an equipped copy on Retail and WoW Forever. `slot` is an existing signed equipment-slot index. `guid` is a nonempty string, or nil to clear it. Equipping or unequipping an item clears the supplied GUID. This does not claim a native GUID format or writer.

### A_Admin.SetItemLevel(ilvl)

Sets the player's displayed average item level.

- **ilvl** `number` -- Item level value
- **Affects:** `GetAverageItemLevel()` -- returns ilvl for all three values (equipped, bag, pvp)
- **Example:**
```lua
A_Admin.SetItemLevel(480)
local equipped, bag, pvp = GetAverageItemLevel()
-- equipped=480
```

## Merchant offers and buyback (Retail)

Implementation: `src/lua_api/globals/real/merchant_purchases.rs`. Offers are
the rows of `A_Admin.SetMerchantItems`.

### A_Admin.OpenMerchant(canRepair, name, creatureID)

Opens the merchant interaction (`canRepair` makes it a repair merchant): fires
`PLAYER_INTERACTION_MANAGER_FRAME_SHOW(Enum.PlayerInteractionType.Merchant)`,
which shows `MerchantFrame`. `CloseMerchant()` ends it. `name` is the name of
the `npc` unit and the title of the window, `creatureID` its ID (default 0).
Without `name` the last merchant NPC stays; without any, it is `Merchant`.

### A_Admin.SetInteractionNPC(type, name, creatureID)

Names the NPC (units `npc` and `questnpc`) that interactions of an
`Enum.PlayerInteractionType` have from now on; gossip has the one of `QuestGiver`.
See [the spec](../specs/interaction-npc.md).

### A_Admin.SetMerchantOfferCost(index, price, itemCosts, currencyCosts)

Sets offer `index` (1-based) to `price` copper plus up to five
`{itemID, count}` item costs and five `{currencyID, amount}` currency costs
(`nil` for none; ids and amounts `>= 1`). Fires `MERCHANT_UPDATE`.
`GetMerchantItemCostInfo(index)` counts the extended costs;
`GetMerchantItemCostItem(index, i)` returns `texture, value, link,
currencyName` (item costs first, then currencies; an empty ordinal returns
`nil, 0`). `GetMerchantItemMaxStack(index)` is the item's stack size.
`BuyMerchantItem(index, quantity)` pays money, items and currencies, stores the
item in the first free bag slot and fires `PLAYER_MONEY`,
`CURRENCY_DISPLAY_UPDATE` (when a currency was spent), `BAG_UPDATE(bag)` and
`MERCHANT_UPDATE`. An unaffordable offer or full bags change nothing.

### A_Admin.AddBuybackItem(itemID, quantity, price, isUsable, isBound)

Appends a sold stack to the buyback tab and fires `MERCHANT_UPDATE`.
`BuybackItem(index)` pays `price`, returns the stack to the bags and removes the
buyback row; it fires the same events as a purchase.
`HideRepairCursor()` leaves repair mode (`ShowRepairCursor`) and restores the
pointer.
