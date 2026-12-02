# Covenant Sanctum soul currency list

The Retail and Forever Sanctum UI reads the currency types associated with the current tree list, not the player's currency balances.

## What it must do

- [x] VERIFIED (R88h151, Retail 70688 and Forever 70707): `C_CovenantSanctumUI.GetSoulCurrencies()` returns one array of distinct currency IDs from matching `GarrTalentCost` rows of the ordered Sanctum tree list. Skip IDs 0 and 1813 and quantities less than or equal to zero; return one empty table when there are no qualifying costs.
- [x] INFERRED: `A_Admin.SetSanctumCatalog(json)` supplies the list and `costs` (tree ID keyed object of `{currencyID,quantity}` arrays). It shares `treeIDs` with the feature query. The original tab displays the supplied qualifying currency rows and its separate anima row.

## How it works

- [Sanctum catalog](../wiki/systems/covenant-sanctum-catalog.md)

## Implementation inventory

- `src/c_api/scenario_observations/sanctum_catalog.rs` — cost filtering and deduplication.

## Tests asserting this spec

- `tests/covenant_deposit_consumer.rs` — original row display with distinct tree lists and cost filters.

## Known gaps (current cycle)

- [ ] UNKNOWN (R88h151): native session population and reset on close.

## Out of scope

- Balance calculations, deposit settlement and talent research.
