The Azerite empowered ring catalog supplies per-item and per-class powers to the original Azerite UI. Behavior is a best guess; supplied values are scenario inputs, not a native item database.

## What it must do

- [ ] Read tiers by item location or item ID and class, and preview only items with a matching catalog entry.
- [ ] Read power spell and specialization records by ID.
- [ ] Track selected and viewed powers independently for each item location; a power requires an equipped Heart, sufficient supplied Heart level, and an unselected tier.

## Sources

VERIFIED declarations: Retail and Forever `Blizzard_APIDocumentationGenerated/AzeriteEmpoweredItemDocumentation.lua`:11, 37, 52, 77, 111, 127, 142, 187, 228, 260, 311-343. INFERRED behavior from `Blizzard_FrameXML/AzeriteEmpoweredItemDataSource.lua`:60-113 and `Blizzard_FrameXMLUtil/AzeriteUtil.lua`:32-81. R88h answer files contain no matching native semantics.

## Implementation inventory

- `src/c_api/c_azerite_empowered_item/catalog.rs`: `A_Admin.SetAzeriteEmpoweredCatalog(json)` accepts `items` keyed by item ID and class ID, lists of `{azeritePowerIDs,unlockLevel}`, `powers` keyed by ID with `{spellID,specs:[{classID,specID}]}`, `heartEquipped`, and `heartPowerLevel`.
- `src/c_api/c_azerite_empowered_item.rs`: item identity and select/respec model.

## Tests asserting this spec

- `azerite_catalog_tracks_rings_and_distinct_items` (lib)
- `azerite_util_counts_unselected_rings` (prefork_full_ui, Retail)

## Out of scope

Authoritative Azerite item tables and Heart progression.
