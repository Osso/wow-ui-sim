# Item Upgrade cursor selection

VERIFIED: Retail and Forever (70707) `ItemUpgradeDocumentation.lua:168` declares the cursor setter. `Blizzard_ItemUpgradeUI/Mainline/Blizzard_ItemUpgradeUI.lua:952–974` uses it for both the original click and receive-drag routes.

VERIFIED: Forever `Blizzard_ItemUpgradeUI.toc:4–8` selects the Mainline panel through `[Family]`.

## What it must do

- [ ] An eligible item from a bag can be selected with the original upgrade-slot control, and the preview shows the item that was picked up.
- [ ] An ineligible or stale cursor does not change the current selection.
- [ ] VERIFIED (R88h171): selection precedes cursor clear. INFERRED: the simulator restores its displaced bag record to keep the existing selection projection resolvable; this is not a claim of native item movement.

## Implementation inventory

- `src/c_api/item_upgrade_eligibility.rs` matches the displaced observation to the held item.
- `src/c_api/item_spell/c_container.rs` settles the cursor and publishes the selection.

## Tests asserting this spec

- `tests/retail_visible_ui_18.rs`: original bag pickup and upgrade-slot clicks with two distinct item previews.

- `tests/api_shape_item_upgrade.rs`: Forever original upgrade-slot click with two selected items.

## Out of scope

- UNKNOWN: native equipment cursor, stale origins and settlement ordering.
