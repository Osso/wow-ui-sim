# Item Upgrade cursor selection

VERIFIED: Retail `ItemUpgradeDocumentation.lua:168` declares the cursor setter. `Blizzard_ItemUpgradeUI/Mainline/Blizzard_ItemUpgradeUI.lua:952–974` uses it for both the original click and receive-drag routes.

## What it must do

- [ ] An eligible item from a bag can be selected with the original upgrade-slot control, and the preview shows the item that was picked up.
- [ ] An ineligible or stale cursor does not change the current selection.
- [ ] INFERRED: A valid selection returns the item to its still-empty bag origin and clears the cursor. The selection is not an upgrade transaction.

## Implementation inventory

- `src/c_api/item_upgrade_eligibility.rs` matches the displaced observation to the held item.
- `src/c_api/item_spell/c_container.rs` settles the cursor and publishes the selection.

## Tests asserting this spec

- `tests/retail_visible_ui_18.rs`: original bag pickup and upgrade-slot clicks with two distinct item previews.

## Out of scope

- UNKNOWN: native equipment cursor, stale origins and settlement ordering.
