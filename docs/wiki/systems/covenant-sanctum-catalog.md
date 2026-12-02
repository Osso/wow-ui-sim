# Covenant Sanctum catalog

VERIFIED (R88h151, Retail 70688 and Forever 70707): the sanctum features and soul currency queries start from the same ordered client-held list of tree IDs. The provider of that list and reset conditions remain UNKNOWN.

## Feature metadata

The model keeps the supplied list separate from metadata keyed by ID. `GetFeatures` looks up `GarrTalentTree` metadata for each ID in list order, omits missing records and does not sort `uiOrder`. This is distinct from the active Covenant Renown ID and the full garrison tree catalog. INFERRED: the host supplies the current list and source metadata together with `A_Admin.SetSanctumCatalog`.

## Soul currency types

VERIFIED (R88h151): the same tree list selects `GarrTalentCost` rows. Positive quantities with nonzero currency IDs other than 1813 contribute to a set of IDs. The Rust projection emits these IDs in increasing order for reproducibility; the native set order is unspecified. The original Lua sorts the returned table and inserts the independently queried anima currency. It reads quantities through `C_CurrencyInfo`, not this catalog.

## Sources

- [Feature contract](../../specs/covenant-sanctum-features.md)
- [Soul currency contract](../../specs/covenant-sanctum-soul-currencies.md)
- [Producer](../../../src/c_api/scenario_observations/sanctum_catalog.rs)
- [Consumer tests](../../../tests/covenant_deposit_consumer.rs)

## See Also

- [[covenant-renown-rewards]] — separate progression and reward inputs.
- [[garrison-talent-reads]] — selected tree contents and player research state.
