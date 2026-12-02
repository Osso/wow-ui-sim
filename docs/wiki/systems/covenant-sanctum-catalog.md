# Covenant Sanctum catalog

VERIFIED (R88h151, Retail 70688 and Forever 70707): the sanctum features and soul currency queries start from the same ordered client-held list of tree IDs. The provider of that list and reset conditions remain UNKNOWN.

## Feature metadata

The model keeps the supplied list separate from metadata keyed by ID. `GetFeatures` looks up `GarrTalentTree` metadata for each ID in list order, omits missing records and does not sort `uiOrder`. This is distinct from the active Covenant Renown ID and the full garrison tree catalog. INFERRED: the host supplies the current list and source metadata together with `A_Admin.SetSanctumCatalog`.

## Sources

- [Feature contract](../../specs/covenant-sanctum-features.md)
- [Producer](../../../src/c_api/scenario_observations/sanctum_catalog.rs)
- [Consumer tests](../../../tests/covenant_deposit_consumer.rs)

## See Also

- [[covenant-renown-rewards]] — separate progression and reward inputs.
