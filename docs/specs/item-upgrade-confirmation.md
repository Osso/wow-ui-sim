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

## Original equipment flyout selection

VERIFIED: Retail `Blizzard_ItemUpgradeUI_Mainline.toc:4–7` and Forever `Blizzard_ItemUpgradeUI.toc:4–8` select `Mainline/Blizzard_ItemUpgradeUI.lua`, which calls `SetItemUpgradeFromLocation` at line 908; the original `EquipmentFlyout.lua` supplies the clicked row's `ItemLocation`. Both `ItemUpgradeDocumentation.lua:172` declare the setter.

- [ ] INFERRED: A selected equipment location must resolve its owned item for all supplied preview reads and the upgrade-item tooltip, as a selected bag location does. Selection must preserve the item in its original slot.
- [ ] The original flyout closes after selection and shows the supplied item name and current level with an enabled Upgrade button for the eligible sword (1728, slot 16) and helm (221125, slot 1). The corresponding backpack routes still work.

Tests: `tests/retail_visible_ui_18.rs` and `tests/forever_visible_ui_16.rs` (`original_upgrade_equipped_sword`, `original_upgrade_equipped_helm`).

UNKNOWN: native equipped-item upgrade execution and event ordering. The existing free bag-only transaction is unchanged; equipped selection does not establish equipped transaction semantics.
