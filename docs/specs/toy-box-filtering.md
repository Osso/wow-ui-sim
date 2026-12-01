# Retail Toy Box category filters and search

The original Retail Toy Box uses `C_ToyBox` to select source and expansion categories and search the same displayed catalog.

## What it must do

- [ ] `SetAllSourceTypeFilters(selected)` and `SetAllExpansionTypeFilters(selected)` set all selections in their own category family. Individual setters and getters use the same family selection.
- [ ] `SetFilterString(text)` changes search without resetting category selections. Counts and one-based displayed indices use the same filtered list. Clearing the text clears only the search.

**VERIFIED:** Retail `Blizzard_Collections/Mainline/Blizzard_ToyBox.lua:61–89,121–139,451–461` calls these APIs and refreshes the displayed list; `data/secure-publication/retail-12-1-5-70688.csv:4062–4066` records the three Game publications. **VERIFIED (Forever 70707 native filters, R88h136):** bulk and single setters share a per-family selection, with separate source and expansion state.

## How it works

**INFERRED for Retail:** Search matches a lowercase name substring; source, expansion and text filters all apply. `A_Admin.SetToyBoxCategories(itemID, sourceFilterIndex, expansionFilterIndex)` supplies the one-based indices for a known toy. Unclassified toys follow each family's bulk setting. Category reset retains search. The native normalization and matching fields are UNKNOWN.

## Implementation inventory

- `src/c_api/c_toy_box_filters.rs` — Retail state, catalog projection, and publication.

## Tests asserting this spec

- `src/c_api/api_gaps_44_tests.rs` — two names, both family transitions, individual toggles, and reset behavior.

## Known gaps (current cycle)

- [ ] Native text matching and classification of unsupplied toy records.

## Out of scope

Toy pickup and cursor payload, collection progress, and the existing collected/uncollected/usable controls do not change.
