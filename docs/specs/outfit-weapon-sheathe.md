# Outfit weapon sheathe choices

The simulator projects host-supplied weapon sheathe choices by appearance ID. The selected category is a pending edit on the viewed appearance slot, not a change to the account-wide catalog. See [Transmog outfits](../wiki/systems/transmog-outfits.md#weapon-sheathe-choices).

Forever declares both calls at `Blizzard_APIDocumentationGenerated/TransmogOutfitInfoDocumentation.lua:141–154,744–753`. The Forever `Blizzard_Transmog.toc` selects the original wardrobe consumer (`Blizzard_Transmog.lua:2379–2424`).

## What it must do

- [ ] **INFERRED:** `A_Admin.SetTransmogSheatheCategories(imaID, rowsJson)` replaces the ordered choices for one positive item modified appearance ID. Each row supplies a distinct `sheatheCategory` enum and a nonempty `categoryName`. An empty array removes the entry. No catalog match returns no values.
- [ ] **INFERRED:** `SetPendingTransmogSheatheCategory(slot, option, category)` edits the viewed appearance record for that slot and option only when the catalog offers the category. A changed choice is visible on the next slot read and is part of the existing pending edit. Reverting the same illusion slot does not clear the appearance edit.
- [x] The original Retail wardrobe shows the dropdown when the viewed weapon offers multiple choices, and hides it when the pending appearance is removed and no choices remain.

- [ ] **INFERRED:** Forever uses the same catalog and pending edit. Its original dropdown hides for missing choices, lists distinct supplied labels, and retains the selected category on refresh.

## How it works

- [Sources and pending lifecycle](../wiki/systems/transmog-outfits.md#weapon-sheathe-choices)

## Implementation inventory

- `crates/sim-housing/src/c_api/c_transmog_outfit_info/sheathe.rs` — per-appearance catalog and pending category writer of all clients but Wrath.
- `crates/sim-housing/src/c_api/c_transmog_outfit_info/pending.rs` — shared pending-slot validation, commit, revert, and clear.

## Tests asserting this spec

- `tests/retail_namespace_consumers.rs::original_transmog_dropdown_reads_two_weapon_sheathe_catalogs`

- `tests/forever_shipped_scenario.rs::original_sheathe_dropdown_reads_distinct_appearance_choices`
- `tests/transmog_outfit_info.rs::transmog_outfit_info_methods_track_outfit_and_sheathe_state`

## Known gaps (current cycle)

- [ ] **UNKNOWN:** Native 70783 candidate selection and save-completion timing. The simulator uses its existing outfit transaction instead of claiming those client rules.

## Out of scope

- Catalog extraction, rules for carrying a category across an appearance change, and native pricing or save acknowledgments.
