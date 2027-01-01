# Heirloom upgrades

An upgrade item raises the level of an heirloom in the journal.

## What it must do

- [ ] The use of an upgrade item on Retail and PTR starts a cast that waits for the ID of an heirloom ([cursor](spell-targeting-cursor.md)). `IsPendingHeirloomUpgrade` is true while it waits.
- [ ] `HEIRLOOM_UPGRADE_TARGETING_CHANGED` tells the start and the end of the wait. INFERRED: also the end by a cancel or a cast.
- [ ] `GetHeirloomMaxUpgradeLevel` is the number of the upgrade items of the heirloom in `Heirloom.UpgradeItemID`. It is 0 on the other clients and for an unknown item.
- [ ] `CanHeirloomUpgradeFromPending` is true if the player has the heirloom and the waiting item is the one for its next level.
- [ ] `UpgradeHeirloom` then sends the cast, raises the level and sends `HEIRLOOMS_UPDATED(itemID, "UPGRADE")`. INFERRED: the level changes at once. An heirloom that does not fit keeps the cast waiting.

The shipped character has ten heirlooms at their last level, and the amulet 122663 at level 0 of 6. Its next upgrade item is 122338: `A_Admin.AddBagItem(0, 1, 122338, 1)`.

## Implementation

`src/c_api/c_heirloom/upgrades.rs`, `data/heirloom_upgrades.tsv` from `tools/gen_heirloom_upgrades.py`.

## Tests

`tests/c_transmog_heirloom_api/heirloom.rs`.
