# Covenant Sanctum feature catalog

Retail and Forever use an ordered client-held list of sanctum talent-tree IDs, with metadata from `GarrTalentTree`.

## What it must do

- [x] VERIFIED (R88h151, Retail 70688 and Forever 70707): `C_CovenantSanctumUI.GetFeatures()` returns one array with `garrTalentTreeID`, `featureType`, and `uiOrder` for each existing referenced tree. Skip missing records, preserve list order, do not sort by `uiOrder` or enumerate all trees.
- [x] VERIFIED (R88h151): the no-data result is one empty table.
- [x] INFERRED: `A_Admin.SetSanctumCatalog(json)` supplies `treeIDs` (ordered array), `trees` (object keyed by tree ID with `featureType` and `uiOrder`), and independent cost rows. The original upgrades tab selects the supplied travel tree on show.

## How it works

- [Sanctum catalog](../wiki/systems/covenant-sanctum-catalog.md)

## Implementation inventory

- `src/c_api/scenario_observations/sanctum_catalog.rs` — tree model and projection.

## Tests asserting this spec

- `tests/covenant_deposit_consumer.rs` — selected travel tree and ordered lookup.

## Known gaps (current cycle)

- [ ] UNKNOWN (R88h151): native list population and reset on close.

## Out of scope

- [Talent-tree contents and supplied research progress](garrison-talent-reads.md), which have separate APIs.
