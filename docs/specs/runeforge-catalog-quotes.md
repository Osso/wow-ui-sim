# Runeforge availability and quotes

VERIFIED (declarations): Retail and Forever `Blizzard_APIDocumentationGenerated/LegendaryCraftingDocumentation.lua` declare `GetRuneforgeLegendaryCost` (57), `GetRuneforgeLegendaryCurrencies` (81), `GetRuneforgeLegendaryUpgradeCost` (90), `GetRuneforgeModifiers` (125), `GetRuneforgePowerInfo` (134), `GetRuneforgePowerSlots` (149), `IsRuneforgeLegendary` (199), `IsRuneforgeLegendaryMaxLevel` (214), `IsUpgradeItemValidForRuneforgeLegendary` (229) and `IsValidRuneforgeBaseItem` (245). `LegendaryCraftingTypesDocumentation.lua:33,71` defines the cost and power records. `Blizzard_RuneforgeUI/Blizzard_RuneforgeUI.toc:1–10` selects the original load-on-demand panel on both profiles.

INFERRED (simulator contract): `A_Admin.SetRuneforgeAvailability(json)` replaces the supplied observations. Currency and modifier IDs are ordered arrays. The base, legendary and max-level predicates classify the item in the supplied inventory location by ID. `baseCosts` maps item IDs to arrays of `{currencyID, amount}`. Each `upgradeOffers` record contains `legendaryItemId`, `upgradeItemId` and `costs`. The ordered pair identifies a valid upgrade and supplies its price. `powers` maps power IDs to the declared power records, including their ordered slot names. Each read returns a fresh table. An absent cost or power record raises an explicit missing-observation error; absence is not interpreted as a free upgrade or a fabricated power. An absent eligibility record is false.

Craft functions (Retail, PTR and Forever; VERIFIED and UNKNOWN from clean-room 508-A):

- [ ] VERIFIED: `GetRuneforgePowers(baseItem, filter)` gives a primary and an other ID list for the optional item. INFERRED: a primary power matches the specialization and the covenant, an item keeps the powers whose slot names have its slot, `Relevant` leaves out the state `Invalid`, and no filter is `All`.
- [ ] VERIFIED: `GetRuneforgeLegendaryComponentInfo(item)` gives the power ID and the modifier list of a legendary item. The host supplies them in `components` (item ID to `{powerID, modifiers}`); an absent record raises the missing-observation error, for the documentation permits no nil.
- [ ] `GetRuneforgeItemPreviewInfo(baseItem, powerID, modifiers)` gives GUID, level and name of the base item, nil without an item. UNKNOWN: how the modifiers change the level.
- [ ] `GetRuneforgeModifierInfo(baseItem, powerID, index, modifiers)` gives a name and a list of lines. INFERRED: the name is that of the modifier item. UNKNOWN: the text rules, so the list is empty.
- [ ] VERIFIED: `MakeRuneforgeCraftDescription` gives `{baseItem, runeforgePowerID, modifiers}`, and `CraftRuneforgeLegendary(description)` casts spell 288097. INFERRED: nothing happens without the base item. The simulated server makes no item.
- [ ] VERIFIED: `UpgradeRuneforgeLegendary(item, upgradeItem)` only asks the server and reports no upgrade by itself.

UNKNOWN: native item-instance eligibility, quote calculation, missing and invalid argument semantics, power catalogue data, and upgrade validity restrictions. These observations do not simulate crafting or server acceptance. PTR publication is unchanged.

## Tests asserting this spec

- `tests/runeforge_crafting.rs`
- `tests/visible_ui_defects.rs` (`original_runeforge_*`)
