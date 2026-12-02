# Garrison talent reads

VERIFIED (R88h152, Retail native 70688): the tree reader joins `GarrTalentTree` to `GarrTalent` by tree ID. The standalone reader uses the same talent-record builder. Rank definitions and runtime progress are separate.

The Retail model indexes the committed 70783 catalog by tree and talent ID. The generator joins rank, primary cost, texture kit, ability and socket rows from the pinned exports. INFERRED: next rank uses the zero-based row at the observed rank, and the current perk uses the preceding row when researched. The flags for ignored talent slots and themed trees, the trait bit, and counter-factor scale are inferred from the data and original UI usage, not independently verified native mappings. Membership is emitted in ID order; the original consumers do their own sorting. Forever has no copy of the Retail catalog at runtime and takes an explicit host catalog.

The [Sanctum catalog](covenant-sanctum-catalog.md) assigns the selected tree. `Blizzard_CovenantSanctum.toc:3–6` and `Blizzard_CovenantSanctumUpgrades.xml:3,612–613` select its original OnShow route. Travel tile and list use `Blizzard_CovenantSanctumUpgrades.lua:739,461`; the intro and talent tooltip read the same ID at `:545,562,671`. This route distinguishes an unassigned tile from a numeric miss. Rank alone does not set the UI tier; the original Lua counts `UnavailableAlreadyHave` entries.

VERIFIED (Retail 70783 source): `Blizzard_OrderHallUI.toc:4,7–8` selects the original bootstrap and XML. `Blizzard_OrderHallTalents.lua:668–737,761,798–799,1098,1273` reads the collection, title, kit, tier, order, prerequisites and standalone refresh. `Blizzard_GarrisonLandingPage.lua:407–417` selects active or completed research rows for shipment display. Retail Order Hall reads the tree currency before rendering any rows (`Blizzard_OrderHallTalents.lua:471–478`). R88h155 verifies that a zero or missing tree currency becomes nil so that the panel uses the garrison-type currency. The same catalog supplies the layout type at `:684`; the independent completion lookup at `:761,965–970` reads the existing client settings, not the research timer. The test opens Paladin 119 and MOTHER's Research 271 through the original bootstrap and checks the visible rows and currency icons. VERIFIED (simulator diagnostic): once currency and type lookups worked, the original renderer stopped at `:756` because its `FrameTick` array was nil. `Blizzard_OrderHallTalents.xml:173,199–239` puts `parentArray` on the virtual FontString, not its instances. The simulator XML FontString generator now uses the template's `parentArray` when the instance does not set one. The Anima Conductor cost read uses the same rank/cost projection (`AnimaDiversionDataProvider.lua:283–330`).

## Sources

- [Garrison talent contract](../../specs/garrison-talent-reads.md)
- [Exact Retail CSV provenance](../../../data/db2/retail-12.1.5.70783/garrison-talent-catalog.provenance.json)
- [Host input format](../../admin-api/scenario-observations.md#garrison-talent-catalog-and-progress)

## See Also

- [[covenant-sanctum-catalog]] — active feature selection and soul currency IDs.
