# Item upgrade confirmation and preview

Contract for the original Retail and Forever panel consumer. VERIFIED: Forever 70707 `ItemUpgradeDocumentation.lua:30,84,94,105,123,133,150,159,168,182` declares the ten preview and transaction functions; `Blizzard_ItemUpgradeUI.toc:4–8` selects the Mainline original consumer.

## What it must do

- [x] With a selected owned bag item and supplied preview, Upgrade opens a confirmation with that item link.
- [ ] The confirmation reads the binding flag supplied with the preview.
- [ ] INFERRED: confirmation of a cost-free eligible transition advances the supplied rank and level, then emits `ITEM_UPGRADE_MASTER_UPDATE` and `BAG_UPDATE`; failed or unsupported transitions emit `ITEM_UPGRADE_FAILED` without mutation.

- [ ] INFERRED: the current preview shows the supplied item level, effect and PvP levels; the target preview shows the corresponding upgraded values.
- [ ] INFERRED: hiding the original panel clears the chosen preview.

## Implementation inventory

- `src/c_api/item_upgrade_preview.rs`.

## Tests asserting this spec

- `tests/retail_visible_ui_12.rs`.

- `tests/api_shape_item_upgrade.rs`: Forever selected previews, confirmation and close.

## Known gaps (current cycle)

- Native currency and item cost deductions, instance-specific ownership and server acknowledgement remain unverified; paid requests are not simulated. Retail `ItemUpgradeDocumentation.lua:84,159,182,196–211`.
