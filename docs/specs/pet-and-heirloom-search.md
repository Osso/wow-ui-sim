# Pet and heirloom search

The original Collections search boxes limit their respective displayed lists. See [Retail visible UI audit 8](../wiki/investigations/retail-visible-ui-audit8.md#collections).

## What it must do

- [x] **INFERRED (R88h147):** Pet search uses a case-insensitive literal substring of the catalog name. An empty term restores normal results. Displayed indexes remain dense and in catalog order.
- [x] **VERIFIED (R88h147, native 70688, enUS):** Heirloom name search matches a substring without ASCII case sensitivity, and an empty term removes the text criterion. Other locale behavior is UNKNOWN.
- [ ] **INFERRED:** Changing the Pet Journal term dispatches `PET_JOURNAL_LIST_UPDATE` and projects the same filtered list through the displayed count and index lookup. The collection's total owned count is not reduced by search.
- [ ] **INFERRED:** Heirloom search combines with the existing collection, source, class and spec filters. The original callback rebuilds the layout after changing the term.

- [ ] **INFERRED:** Retail `C_PetJournal.GetSearchFilter()` returns the exact most recently supplied search text, including capitalization (empty initially). The housing customization pane caches and restores it. The declaration is `PetJournalInfoDocumentation.lua:219–225`; consumer `Blizzard_HouseEditorCustomizationPetTemplates.lua:190–236`.

## How it works

- [Selected consumers and data flow](../wiki/investigations/retail-visible-ui-audit8.md#collections)

## Implementation inventory

- `src/c_api/c_pet_journal.rs` and `src/lua_api/globals/font_strings_collection/pet_journal.rs` — the Pet Journal term, notification and display projection.
- `src/c_api/c_heirloom/filters.rs` and `src/lua_api/globals/missing_surface/heirloom.rs` — the Heirloom term and display projection.

## Tests asserting this spec

- `tests/retail_visible_ui_8.rs` — `pet_journal_search_replaces_visible_matching_rows` and `heirloom_search_rebuilds_the_original_journal_layout`.

## Known gaps (current cycle)

- [ ] **UNKNOWN:** Native locale rules, matching of custom pet names, and notification timing.

## Out of scope

- Changes to existing non-search filters or ownership.
