# Retail item upgrade confirmation

Contract for the original Retail panel consumer.

## What it must do

- [x] With a selected owned bag item and supplied preview, Upgrade opens a confirmation with that item link.
- [ ] The confirmation reads the binding flag supplied with the preview.
- [ ] INFERRED: confirmation of a cost-free eligible transition advances the supplied rank and level, then emits `ITEM_UPGRADE_MASTER_UPDATE` and `BAG_UPDATE`; failed or unsupported transitions emit `ITEM_UPGRADE_FAILED` without mutation.

## Implementation inventory

- `src/c_api/item_upgrade_preview.rs`.

## Tests asserting this spec

- `tests/retail_visible_ui_12.rs`.

## Known gaps (current cycle)

- Native currency and item cost deductions, instance-specific ownership and server acknowledgement remain unverified; paid requests are not simulated. Retail `ItemUpgradeDocumentation.lua:84,159,182,196–211`.
