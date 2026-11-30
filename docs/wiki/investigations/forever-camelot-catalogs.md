# Forever Camelot catalog isolation

The legacy panels and class tree were initially fed Retail-shaped records. The 70707 public DB2 exports supply exact Camelot records, unlike the previous empty or cross-profile fixture data.

## Content

**VERIFIED (70707 CSV bytes):** TraitTree has 17 rows and TraitNode has 556 nodes; trees 1187–1189 each have nine nodes and reference trait currency 4225 (SourcedMax 16). ChrSpecialization has one class row per original class, including Paladin 1486; SkillLineXTraitTree maps the Paladin skill line 184 to tree 1100. The selected Camelot class-talents UI maps specialization 1486 to `talent-background-paladin`. The export has no TraitSubTree table; the original hero container exists but the pinned class trees supply no hero subtrees.

**INFERRED (R88h96 / R88h99):** The simulator uses local opaque config IDs derived from tree IDs (legacy) and spec IDs (class). Challenge completion history supplies earned legacy points from `TraitCurrencySource`. The authored non-beta scenario chooses source set 61 (65 points unbounded; SourcedMax 16). Set 60 includes an explicit beta gift. Class point sources include player levels and five Adventure Talented entry-dependent points. The per-tree spent count derives from purchased ranks. These are not claims about native IDs or entitlement mechanics.

**VERIFIED (70707 CSV bytes):** The challenge category catalog contains class, tradeskill, dungeon, raid, PvP and adventure records; the challenge category subset contains 201 rows and 28 categories. **INFERRED (R88h97):** The empty search selects this catalog; text searches select matching names. Duplicate currency-source candidates are selected against source set 61; non-currency-source records remain. The native district assignment is unknown. The completion filter consumes the existing earned history.

**VERIFIED (70707 CSV bytes):** Covenant 48 maps faction 2802 to currency 3485, with maximum quantity 90. Its RenownRewards records specify milestones at levels 15, 25, 40 and 55, with icons and item IDs. **INFERRED (R88h98):** The milestone list supplies one card per reward-bearing rank, and rank comparison supplies lock/earned state.

**INFERRED (authored scenario):** Level-20 Uther is in Westfall (verified AreaTable ID 40 and UiMap ID 1436); the two quest IDs 12 and 9 exist in QuestV2. Quest descriptions, objectives and levels are authored. Equipped IDs and attributes are taken from Item and ItemSparse exports. The Retail fixture is unchanged. The default map and its parents use exact `UiMapXMapArt`, `UiMapArt`, `UiMapArtStyleLayer`, and `UiMapArtTile` rows: 1436→2165, 1415→2140, 947→2141. Native completion/visibility rules and exact currency entitlement remain separate gaps.

## Currency, group finder and recipe rows

**VERIFIED (70707 CSV bytes):** CurrencyTypes has nine rows, four in the Hidden category (142). The five visible rows are Darkmoon Prize Ticket, Honor Points, Rank Points, Tarnished Undermine Real, and Merchant’s Favor. **INFERRED scenario:** 3 Faire tickets and 2 Merchant’s Favor are watched; no PvP or dungeon earnings. Other shared metadata remains available for explicit non-scenario queries, but is not discovered or watched by default. The original Camelot TokenUI reads `GetCurrencyListInfo` and `GetBackpackCurrencyInfo`.

**VERIFIED (70707 CSV bytes):** GroupFinderActivity has 109 records, GroupFinderCategory has five, and six nonzero GroupFinderActivityGrp IDs are referenced. Deadmines (799) has a suggested range 17–26; Scholomance (797) has 58–60. LFGDungeons uses a separate ID space and has no suggested-level columns. **INFERRED:** use the activity's MinLevel and MaxLevelSuggestion in the existing group-finder query; the original Vanilla-style consumer applies both limits. Example search listings refer to the exact activity IDs. Legacy LFD queue catalog is not changed by this listing-specific work.

**VERIFIED (70707 CSV bytes and baseline CLI probe):** recipe 2660 creates item 2862, icon 135248, and recipe 2662 creates item 2852, icon 134583. Both schematic and output-item APIs already returned these values. Each `C_Spell.GetSpellName` returned nil, and the original `ProfessionsRecipeLoaderMixin:Load` waits for a successful `SPELL_DATA_LOAD_RESULT` callback before refreshing the output. The pinned SpellName, SpellMisc and SpellEffect rows supply the missing spell metadata; no form Lua or output API changes are needed. **VERIFIED (simulator CLI):** the favorite star was anchored after the empty 400-wide output text; completion runs the original `SetTextToFit`, reduces the text width to 225 in this capture, and brings the star inside the pane (right 700 <= pane right 724) for both recipes. No shared layout change is needed.

## Starter class spellbook and action fixture

**VERIFIED (70707 CSV bytes):** `SkillLineAbility`, `ChrClasses`, `SkillLine`, `SpellName`, `SpellMisc` and `SpellLevels` identify automatic class abilities. Warrior has Heroic Strike (78) and Battle Stance (2457); Mage has Fireball (133) and Frost Armor (168). The original Camelot SpellBookFrame builds its categories from the supplied skill lines. The action button consumes the supplied slot and icon; it does not infer class membership.

**INFERRED (R88h121, later 70959 UI evidence):** non-Paladin class selection supplies the automatically acquired, displayable class-mask records, with the existing general and profession scenario lines. A class change replaces the starting action fixture when the previous fixture is unmodified. This is not the complete learned rank or trained ability catalogue; the existing Paladin scenario remains separate. `SpecializationSpells` was unavailable for this build.

## Catalog migration regressions

**VERIFIED (simulator):** Shared tests formerly relied on Retail map, achievement, specialization, and quest records. The profile-selected startup stream also includes the Camelot group-finder LoD bootstrap. The regression fixes keep the 70707 catalog and Westfall defaults intact: test scenarios explicitly supply old authored quest observations, and the simulator's multi-quest NPC command supplies its own dialog state. Map exploration uses the 70707 WorldMapOverlay and WorldMapOverlayTile rows rather than Retail geometry.

**VERIFIED (70707 resolution DB and CDN bytes):** Talent preloading requires icons from the Paladin and Mage trees. The installed 70959 CASC root was not locally resident, although all 103 expected icon FDIDs were resolved in the cached 70707 database. The 75 missing textures were obtained from hash-validated local archive indices and CDN ranges; BLTE encoding keys, chunk hashes and decoded content keys matched. No simulator texture fallback, vendor changes or catalog rollback was required.

**INFERRED (R88h101; native values UNKNOWN):** Class-only specialization data does not provide a primary stat; the original Camelot PaperDoll displays class-dependent melee AP benefits. The [stat contribution contract](../../specs/forever-character-stat-contributions.md) records the coarse Classic coefficients used until native evidence is available. R88h101 verifies the public declarations and selected Lua call sites; it does not verify any coefficient or the Camelot `HasAPEffectsSpellPower()` result.

## Sources

- [Host quest scenario](../../admin-api/quests.md#host-quest-scenario)
- [Map exploration provenance](../../../data/db2/wowforever-1.60.1.70707/map-exploration-provenance.json)
- [Catalog contract](../../specs/forever-camelot-catalogs.md)
- [Trait provenance](../../../data/db2/wowforever-1.60.1.70707/camelot-traits-provenance.json)
- [Challenge provenance](../../../data/db2/wowforever-1.60.1.70707/legacy-achievements-provenance.json)
- [Legacy Track provenance](../../../data/db2/wowforever-1.60.1.70707/legacy-track-provenance.json)
- [Default map art provenance](../../../data/db2/wowforever-1.60.1.70707/default-map-art-provenance.json)
- [Currency catalog provenance](../../../data/db2/wowforever-1.60.1.70707/currency-catalog-provenance.json)
- [LFG catalog provenance](../../../data/db2/wowforever-1.60.1.70707/lfg-catalog-provenance.json)
- [Crafting output provenance](../../../data/db2/wowforever-1.60.1.70707/crafting-output-provenance.json)
- [Starter spellbook provenance](../../../data/db2/wowforever-1.60.1.70707/starter-spellbook-provenance.json)
- [Westfall scenario provenance](../../../data/db2/wowforever-1.60.1.70707/westfall-scenario-provenance.json)

## See Also

- [[client-profiles]] — profile selection
