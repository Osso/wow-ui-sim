# Mists item upgrade

Client: Mists. Consumer: `Blizzard_ItemUpgradeUI` (TOC `mists`). The other Classic clients do not load it.

The model is the Retail one: supplied previews and eligibility, not an upgrade table.

- `A_Admin.SetItemUpgradePreview(itemID, json)` supplies `info`, the vendor `ItemUpgradeItemInfo`. On Mists `upgradeLevelInfos` is indexed by rank from 0.
- `A_Admin.SetItemUpgradeEligibility(location, true)` lets the bag item enter the slot.
- `A_Admin.SetCurrencyQuantity(currencyID, quantity)` supplies Justice or Valor as stored: 30000 is 300 points.
- `A_Admin.OpenItemUpgrade()` starts the `ItemUpgrade` interaction and fires `PLAYER_INTERACTION_MANAGER_FRAME_SHOW`, which opens the frame (`PlayerInteractionFrameManager.lua:188-193`).
- VERIFIED: a rank's `itemLevelIncrement` is the difference to the previous rank. The client data stores cumulative values (0, 4, 8); supplied rows hold the differences (0, 4, 4).
- INFERRED: a cost is in shown points, because the panel compares it with the divided `GetCurrencyInfo` quantity. `UpgradeItem` charges the currencies of each bought rank, adds the sum of their increments, and fires `ITEM_UPGRADE_MASTER_UPDATE`. An unaffordable or excess request changes nothing and fires `ITEM_UPGRADE_FAILED`.

## Not modeled

Equipped items cannot be dragged into the slot. No table derives which items are upgradable or what a rank costs.
