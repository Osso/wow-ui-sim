# Toy Box category filters and search

The original Toy Box of Retail, Forever and Mists uses `C_ToyBox` to select source and expansion categories and search the same displayed catalog.

## What it must do

- [ ] `SetAllSourceTypeFilters(selected)` and `SetAllExpansionTypeFilters(selected)` set all selections in their own category family. Individual setters and getters use the same family selection.
- [ ] `SetFilterString(text)` changes search without resetting category selections. Counts and one-based displayed indices use the same filtered list. Clearing the text clears only the search.

**VERIFIED:** Retail `Blizzard_Collections/Mainline/Blizzard_ToyBox.lua:61–89,121–139,451–461` calls these APIs and refreshes the displayed list; `data/project/secure-publication/retail-12-1-5-70688.csv:4062–4066` records the three Game publications. **VERIFIED (Forever 70707 native filters, R88h136):** bulk and single setters share a per-family selection, with separate source and expansion state.

- [ ] Collected, uncollected, and unusable visibility setters and getters use per-environment state. These controls compose with existing category and search filters; displayed counts and indices come from the filtered rows. Reset restores the visibility defaults (all shown). **VERIFIED:** `Blizzard_ToyBox.lua:109–119` binds the checkboxes and `:143–158` refreshes pages on `TOYS_UPDATED` (declared in `ToyBoxInfoDocumentation.lua:78–88`). **INFERRED:** a visibility change and explicit refilter dispatch that event without a new-toy or fanfare payload. `tests/retail_ui_audit10.rs::original_toy_collected_checkbox_changes_list` exercises both values.

**VERIFIED (Mists):** `Blizzard_Collections/Classic/Blizzard_ToyBox.lua` calls the search, visibility and `PickupToyBoxItem` functions without a guard. The Mists `Blizzard_APIDocumentationGenerated` does not declare them. The Mists menu has only the collected and uncollected checks. **INFERRED:** the functions act there as on Retail.

## How it works

**INFERRED for Retail:** Search matches a lowercase name substring; source, expansion and text filters all apply. `A_Admin.SetToyBoxCategories(itemID, sourceFilterIndex, expansionFilterIndex)` supplies the one-based indices for a known toy. Unclassified toys follow each family's bulk setting. Category reset retains search. The native normalization and matching fields are UNKNOWN.

## Implementation inventory

- `src/c_api/c_toy_box_filters.rs` — state, catalog projection, and publication for the `collections_api` clients. `A_Admin.SetToyBoxCategories` is Retail only.

## Tests asserting this spec

- `src/c_api/api_gaps_44_tests.rs` — two names, both family transitions, individual toggles, and reset behavior.
- `tests/mists_collections_panel.rs::mists_collections_search_and_filter_toys_and_heirlooms` — the Mists search box, filter and drag.

## Known gaps (current cycle)

- [ ] Native text matching and classification of unsupplied toy records.

## Out of scope

Toy pickup and cursor payload, collection progress, and native default policy are outside this contract.
