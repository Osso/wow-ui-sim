# Housing storage limit and exemption counts

The house chest capacity and owned-item totals are current service observations. The original House Editor subtracts exempt items from the total for its capacity display.

## What it must do

- [x] VERIFIED (Retail 70783 documentation and UI, R88h161): `GetDecorTotalOwnedCount()` returns total storage count and exempt storage count; `GetDecorMaxOwnedCount()` returns storage capacity. The original tooltip chooses its over-limit text using total minus exempt and displays the full total separately.
- [ ] INFERRED: `A_Admin.SetHousingStorageCounts(total, exempt, maximum)` replaces one coherent host snapshot. An exempt count greater than the total is invalid. A snapshot may exceed the capacity; zero is the unsupplied simulator capacity. VERIFIED (Forever 70707 native): the maximum reads housing state and missing-state branches prepare zero.
- [ ] INFERRED: storage totals are supplied independently of variant data and placed items. Do not guess a decrement when a placement or destruction is requested.

## How it works

- [Catalog variant storage](housing-storage-entry-updated.md) — separate observation and event boundary.

## Implementation inventory

- `src/c_api/c_housing/catalog/limits.rs` — snapshot inputs and numeric getters.
- `src/c_api/c_housing/catalog.rs` — stores capacity and counts.
- `crates/sim-housing/src/c_api/c_housing/without_houses.rs` — zero counts on Mists, Era and Anniversary.

## Tests asserting this spec

- `tests/api_gaps_48_consumers.rs::original_storage_limit_tooltip_reads_supplied_counts` — two storage snapshots through the XML-created label's original hover callback.

## Known gaps

- [ ] UNKNOWN: exact exemption rules, per-house capacity changes and native placement/destruction notification timing.

## Out of scope

- Placement transactions and calculation of the server's capacity.

**VERIFIED (Retail 70783):** `Blizzard_HouseEditor.toc:3–5,42–43` selects the standard LoD storage Lua/XML; `Blizzard_HouseEditorStorageFrame.lua:7–20,83–99,781–798` consumes both getters. `HousingCatalogUIDocumentation.lua:217–236` declares and describes both counts in Retail and Forever caches. The House Editor is restricted to standard, not the Forever Camelot game type.
