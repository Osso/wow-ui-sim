# Origin of published data and notes

This list covers tracked files in `data/`, `crates/*/data/`, `docs/`, the listed source tables and assets, and the addon and test trees. It does not list game files in a local World of Warcraft installation or in the simulator's Blizzard UI cache. A row gives the main origin of a file. A project file can contain a quotation, and a generated table can contain both client values and simulator choices.

**How to read the paths:** `*` matches within a path component; `**` also matches across directories. `{a,b}` lists alternatives. A path after `except` does not belong to that row.

**Folders:** `data/` and each `crates/*/data/` have the same three folders, and `scripts/check-data-layout.py` rejects a file outside them:

- `blizzard/`: extracted from the client.
- `third-party/<project>/`: from another project; its `README.md` states the license.
- `project/`: written for this project.

A receipt (`provenance.json`, `PROVENANCE.md`, `README.md`) stays beside the data that it describes, so some project-written receipts are in `blizzard/`. A file with more than one origin is in the folder of its main origin: `client_enums_classic.rs`, `documented_enums_shared.rs` and `documented_globals_*.rs` are in `blizzard/` and also hold Wowless values. Who collected the identifiers in `data/blizzard/forever-spell-ids.txt` and `docs/wow-api-functions.txt` is not recorded; they are treated as client identifiers.

## Blizzard game data

In CSV files, a name ending in `_lang` marks a localized text column, even if its values are blank in this export. The table below also names non-localized client strings. A string token, such as an atlas name, is not a player-facing label. IDs, sizes, coordinates, colors, levels, masks, booleans and flags are not text. A file name, field label, header comment, hash or generated Rust wrapper is not a client record.

| Path pattern | Client table or source | What it holds | Blizzard text and other fields |
| --- | --- | --- | --- |
| `data/blizzard/db2/**/GlobalStrings*.csv` | `GlobalStrings` | Localized labels, messages, format strings | `TagText_lang` is the text; `BaseTag` is the string key. `ID` and `Flags` are numbers. |
| `data/blizzard/db2/**/*.csv` except `data/blizzard/db2/**/{GlobalStrings*,listfile}.csv` | DB2 table named by the CSV basename, before a `-…-subset` suffix; see the local receipts for the build | Client rows or selected columns and rows | `_lang` columns are text: for example `Achievement.Title_lang`, `Description_lang`, `Reward_lang`; `SpellName.Name_lang`; `AreaTable.AreaName_lang`; `UiMap.Name_lang`; `CurrencyTypes.Name_lang`, `Description_lang`. See [other string columns](#other-string-columns-in-db2-csvs). Other columns are numeric or flags. |
| `data/blizzard/db2/**/*-seed-source.tsv`; `data/blizzard/db2/**/{profession-action-source,profession-mining-journal-spell,reputation-description-source,crafting-customer-catalog,trait-tree-systems}.tsv` | Selected or joined DB2 rows; the adjacent receipts name tables | Inputs to simulator scenarios | `name`, `Name_lang`, `Title_lang`, `Description_lang`, `titleText` where present are client text; `CategoryName` in the crafting customer catalog is also text. `uiTextureKit` and atlas values are asset keys. IDs, icon IDs, quantities, effects and flags are numeric. |
| `data/blizzard/db2/**/{CreatureFamily,CompanionSpeciesNames,FamilyDiet,ClassColors,GlobalColor,MajorFactionFontColors,MountLinkDisplays,VocalUISounds,LFGDungeons-queue-flags,BattlePetSpeciesRows,CharTitlesRows,MountRows}.tsv` | Named DB2 tables; `CompanionSpeciesNames` joins `BattlePetSpecies` to `Creature`, `FamilyDiet` uses creature families and food flags | Family, pet, title, mount, color, voice and queue rows | Family/species names, title strings and mount name, description and source text where present; `Filename`, `Name` in `GlobalColor` and `BaseTag` are keys. Food names in `FamilyDiet` label bits. Other data are IDs, masks and colors. |
| `data/blizzard/db2/**/{character-creation-catalog,character-names,covenant-display,expansion-display-records,garrison-talent-catalog,pet-ability-catalog,pet-ability-effects,LfgProposalEncounter-subset}.json` | DB2 projections; see the build's receipts (`NameGen` for name parts; `LFGDungeons` and journal data for the proposal subset) | Character options and names, display catalogs, pet abilities and encounter lists | Names, descriptions, ability labels, titles and encounter names are client text. Texture kits are asset keys; IDs, order, flags and values are numeric. JSON field names and indexes are the project's. |
| `crates/sim-data-profile/data/blizzard/global_strings*.rs`; `crates/sim-data-profile/data/blizzard/global_strings_flags/*.tsv` | `GlobalStrings` | Runtime string maps and separate flag tables | Rust map values are client strings; map keys and TSV column 1 are `BaseTag`. TSV column 2 is `Flags & 3`, not display text. |
| `crates/sim-data-profile/data/blizzard/achievement_{catalog,summary}_*.rs`; `data/blizzard/achievements/*.tsv` | `Achievement`, `Achievement_Category` | Achievement and category lookups | Achievement title, description and category name; IDs, parent, order, points, icons and flags are numbers. |
| `data/blizzard/adventure_journal.tsv`; `crates/sim-data/data/blizzard/encounter_journal.rs` | `AdventureJournal`, `JournalTier`, `JournalInstance`, `JournalEncounter`, `JournalEncounterSection`, `JournalEncounterItem` and linked item rows | Adventure suggestions, encounters, sections and loot | In `adventure_journal.tsv`, columns 2–5 are `Name_lang`, `Description_lang`, `ButtonText_lang`, `RewardDescription_lang`; column 17 is `ContinueDescription_lang`. In `encounter_journal.rs`, names, titles and descriptions are text. Instance/encounter/item IDs, file IDs, levels, gates, order and flags are numeric. |
| `data/blizzard/adventure_journal_items.tsv`; `crates/sim-data/data/blizzard/encounter_events.rs` | `AdventureJournalItem`, `EncounterEvent` | Reward links and encounter event records | IDs and numeric values only. |
| `data/blizzard/areas/**`; `crates/sim-data-profile/data/blizzard/area_{names,table}_*`; `crates/sim-data/blizzard/data/{ui_maps,ui_map_help_text_positions*,quest_ui_map,map_art,map_challenge_modes,mythic_plus_season_maps}.rs`; `crates/sim-data-profile/data/blizzard/ui_map_assignments_*.rs`; `data/blizzard/{ui_map_groups,taxi_network}/**`; `data/blizzard/{wrath_map_overlays,zone_stories,taxi_map_art}.tsv` | `AreaTable`, `UiMap`, `UiMapAssignment`, `UiMapGroupMember`, `QuestPOIBlob`, `UiMapArt*`, `MapChallengeMode`, `MythicPlusSeasonTrackedMap`, `TaxiNodes`, `TaxiPath`, `WorldMapOverlay*`, `ZoneStory` and joins in the generators | Maps, area names, positions, routes and quest-map links | Area/map/flight-node names where present. This quest POI projection has quest IDs and map data, not quest titles or prose. Other data are IDs, flags, positions and sizes. |
| `crates/sim-data-profile/data/blizzard/{atlas*,global_colors_*,model_scenes_*}`; `crates/sim-data/data/blizzard/manifest_interface_data.rs` | `UiTextureAtlas*`, `GlobalColor`, `UiModelScene*`, client interface manifest | Texture and scene lookups | Atlas/element names, paths, color tags and scene tags are client keys, not labels. Other fields are file/actor/camera IDs, coordinates, dimensions, flags and colors. |
| `data/blizzard/{character-creation,character-service-info,allied-races}/**`; `data/blizzard/chr-select-screen/*/{*.csv,tables.rs}` except `data/third-party/WoWDBDefs/character-service-info/*.dbd` | `ChrRaces`, `ChrClasses`, `CharBaseInfo`, `ChrCustomization*`, `ChrModel*`, `CharacterServiceInfo`, `AlliedRace` and linked spell/race tables | Character creation, service, selection and allied-race rows | Race/class names and lore, customization labels, `FlowTitle_lang`, `PopupTitle_lang`, `PopupDescription_lang`, ability names/descriptions where present. Race tokens and atlas names are keys. IDs, display/camera values and requirements are numeric. |
| `data/blizzard/{factions,emote_texts}/**`; `data/blizzard/{friendships,artifacts}.tsv` | `Faction`, `FriendshipReputation`, `FriendshipRepReaction`, `PlayerCompanionInfo`, `EmotesText*`, `Artifact*` | Reputations, companions, emotes and artifacts | Faction name and description, friendship name/text and rank names, emote text, artifact `Name_lang` and any trait/power text from joined rows. IDs, thresholds, colors and flags are numeric. |
| `data/blizzard/item_effect_texts/**` | `Spell`, `SpellEffect`, `SpellName`, `SpellMisc` and linked tables in `provenance.json` | Spell and aura tooltip inputs | `*-spells.tsv` and `*-auras.tsv`: column 3 is the spell or aura description; columns 1–2 hold spell ID and flag or blank. `*-amounts.tsv`, `*-curves.tsv`, `*-learn.tsv`, `*-cast-times.tsv`, `*-talent-points.tsv`: numeric inputs and project tags, not display prose. |
| `data/blizzard/{combat_ratings,spell_empower,range_modifiers}.tsv`; `data/blizzard/{item_states,recipe_products,creature_displays}/**` | Client tables named in the file headers and receipts | Combat ratings, empowered spells, spell range modifiers, item states, recipe products and known creature displays | See the file headers. |
| `data/blizzard/socket_texts/**` | `SpellItemEnchantment`, `GemProperties`, linked item rows | Gem and enchantment inputs | `*-texts.tsv`: column 3 is enchantment text. `*-gems.tsv`, bonus and condition records hold numbers/IDs. |
| `data/blizzard/{use_requirements,spell_requirements}/**` | `Spell*`, `Item*`, `SkillLine*`, `Faction`, `ChrRaces` and other tables in the receipts | Requirements and restrictions | Item/ability/enchantment/race/faction/skill/set names and tool/category labels where present. IDs, flags, skill thresholds and allowed classes are numeric. |
| `data/blizzard/{classic-item-catalog-*,wrath-auction-catalog}.json`; `data/blizzard/wrath-auction-catalog.provenance.json`; `crates/sim-data-profile/data/blizzard/{items_*,item_details_*,item_sets_*,item_sockets_*,item_values_*,bag_capacities_*,item_rules_*,gem_enchantments_*,wardrobe_*}`; `crates/sim-data/blizzard/data/{items,item_categories,gem_items,item_enchants}.rs` | `Item`, `ItemSparse`, `ItemClass`, `ItemSubClass`, `ItemSet`, `ItemSetSpell`, `ItemAppearance*`, `ItemLimitCategory`, `GemProperties`, `SpellItemEnchantment` and joins | Items, sets, appearance, bag, gem and auction lookups | Item display names and descriptions, class/subclass names, set names, enchantment text and appearance names where retained. IDs, stats, flags, sockets, bag sizes and selectors are numeric. |
| `data/blizzard/{item-bonus-trees,item-effects,item_use}/**`; `data/blizzard/item-descriptor/**/*.tsv`; `crates/sim-data-profile/data/blizzard/{item_effects_*,repair_costs_*}.rs`; `crates/sim-data/blizzard/data/item_{children,classifiers,cursor_grid,spec_inputs,spell_metadata,spell_ranges}.rs` | `ItemEffect`, `ItemXItemEffect`, `ItemBonus*`, `ItemSparse`, `ItemSpec*`, `DurabilityCosts`, `DurabilityQuality`, and linked spell/scale tables | Numeric records for item behavior, item effects and scaling | IDs, bonus values, charges, ranges, scaling, selector values, flags and masks. If the descriptor gives an ItemSparse display/description column, that column is text. |
| `data/blizzard/pet-item-catalog/**`; `crates/sim-data/data/blizzard/pet_talent_trees.rs` | `BattlePetSpecies`, `ItemSparse`, `CreatureFamily`, `ChrSpecialization` and joins | Pet-item and family/spec lookups | Pet `name`, `source`, `description`, spec `name`, `female_name`; item/creature/icon IDs and flags are numeric. |
| `data/blizzard/{professions,recipe_sources,skill_lines,class_trainers}/**`; `crates/sim-data/blizzard/data/{profession_rows,profession_spec_reminders}.rs` | `Profession`, `SkillLine`, `SkillLineAbility`, `SkillLineXTraitTree`, `SourceInfo`, `TraitCurrency`, `CurrencyTypes`, linked item and spell tables | Skill lines, recipes, trainers and currency reminders | Skill-line/display or recipe names and recipe-source text when present; ranks, skill caps, IDs, flags and masks are numeric. |
| `data/blizzard/{spellbook,talents,glyphs,pvp-talents}/**`; `crates/sim-data/blizzard/data/{class_talent_trees,traits,spec_display_spells,specializations,spell_descriptions,spell_effects}.rs`; `crates/sim-data-profile/data/blizzard/spells_*` | `Spell*`, `SkillLine`, `SkillLineAbility`, `SkillRaceClassInfo`, `Talent`, `TalentTab`, `PvpTalent*`, `Trait*`, `SpecializationSpells`, `ChrSpecialization` | Spell records, talent rows and tooltip data | Names, descriptions, aura/subtext, spec names and trait override text when retained. Spell IDs, tiers, levels, costs, effects and flags are numbers. A formatted tooltip may combine client text with project calculation. |
| `data/blizzard/{cast_times,channel_times,spell_cast_rows,spell_power,spell_ranges,spell_recovery,peaceful_spells,consolidated_buffs,shapeshift_forms,auto_place,class_power}/**`; `data/blizzard/{aura_stat_changes,priority_auras}.tsv`; `data/blizzard/{prompts_kept_on_escape.txt,shown_item_types.rs,assisted_combat.tsv,spell_secrecy_*.provenance.json}`; `crates/sim-data-profile/data/blizzard/{passive_auras,spell_secrecy}_*.rs` | `SpellMisc`, `SpellCastTimes`, `SpellDuration`, `SpellPower`, `SpellRange`, `SpellCategories`, `SpellCooldowns`, `SpellEffect`, `SkillLineAbility`, `ChrClasses`, `AssistedCombat*`, `ItemSparse`; see headers for joins | Numeric spell behavior, class power and rules | Spell/class/item IDs, times, ranges, masks, amounts, flags and order; not spell tooltip prose. |
| `data/blizzard/base_mana/**`; `data/blizzard/game-tables/**` | GameTables (`OCTBaseMPByClass`, `OCTRegen*` as identified in receipts) | Class base mana and regeneration curves, or their provenance | Table headings identify classes; rows hold levels and numeric amounts. |
| `data/blizzard/power_types/**`; `data/blizzard/lfg_locale_retail_70688.rs`; `crates/sim-data-profile/data/blizzard/{battlegrounds,war_games,stationery,movies,scripted_animation_effects}_*.rs` | `PowerType`, `Locale`, `BattlemasterList`, `Stationery`, `Movie`, `UIScriptedAnimationEffect` | Powers, locale groups, queues, letter backgrounds, movie and animation lookups | Power names/tokens and locale codes where retained. Queue, animation, file, movie and stationery IDs, flags, counts and dimensions are numeric. |
| `crates/sim-data/blizzard/data/{currencies,currency_containers,currency_transfer,perks_categories,garrison_auto_*,garrison_currency,garrison_follower_xp}.rs`; `crates/sim-data/blizzard/data/garrison_*.tsv`; `data/blizzard/currencies.source.json` | `CurrencyTypes`, `CurrencyCategory`, `CurrencyContainer`, `PerksVendorCategory`, `Garr*`, `CharShipment*`, linked `Creature` rows | Currencies, reward categories and garrison rows | Currency/category names and descriptions; follower, building, mission, shipment and ability names, descriptions and tooltips where present. IDs, quantity, cost, time, levels, icons and flags are numeric. |
| `data/blizzard/{heirloom_upgrades,illusions,runeforge_powers,guild_tabard,mount_capabilities}.tsv`; `data/blizzard/macro_icons/**` | `Heirloom`, `PlayerCondition`, `SpellItemEnchantment`, `RuneforgeLegendaryAbility`, `GuildColor*`, `MountCapability`, `MountTypeXCapability`, `ManifestInterfaceActionIcon` | Collection, tabard, riding and icon rows | Name/description text of an illusion or power where present; icon IDs, colors, spell IDs, conditions and flags are numeric. |
| `data/blizzard/blizzard-ui-files/*.txt`; `data/blizzard/blizzard-ui-builds/*.json` | Client CASC and selected Blizzard UI files | Lists of paths and build/content identifiers used to load the UI | File paths and names, not Lua/XML bodies. File data IDs, build IDs and hashes identify sources. |
| `data/blizzard/toc-evidence/*.json` | Blizzard TOC files | Selected source lines and hashes | `sources[].lines[].text` is copied TOC text. `line` and `sha256` identify it; the rest is an audit record. |
| `tests/fixtures/currency-types-12.1.0.69497.json`; `crates/sim-base/src/lua_api/globals/currency_data/mists/types.rs`; `crates/sim-items/src/c_api/item_spell/c_currency/categories/*.rs` | `CurrencyTypes`, `CurrencyCategory` | Currency test and runtime rows | `name` and `description`/category names are client text; IDs, icons, caps, quality and transfer percentage are numeric. |
| `crates/sim-base/src/{c_api/{c_character_creation_trial_boost_data,c_tooltip_info_pvp_talent_data,mists_glyphs,mists_talents}.rs,event/ptr_documented_events.rs,lua_api/game_data/allied_races.rs}` | Character upgrade, talent and allied-race DB2 tables named in the files; PTR `Blizzard_APIDocumentationGenerated` for events | Select client rows used directly by API code | Talent names/descriptions and race labels where present; `LE_` names and event names are identifiers. IDs, indices, restrictions and flags are numeric. |
| `crates/sim-base/src/lua_api/{state/defaults/lfg/{era,forever,mists,retail,wrath}.rs,globals/{profession_data/retail_recipes,spellbook_data/retail}.rs}`; `crates/sim-items/src/c_api/crafting_order_recipe_data.rs` | `LFGDungeons`, `GroupFinder*`, recipe and spellbook tables named in the headers | Client activity, order and learned-spell inputs | Activity/dungeon names and descriptions, recipe and category names when present; IDs, roles/masks, levels, ranks and order are numeric. Retail spellbook membership is inferred. |
| `data/blizzard/auction-house/*.json`; `data/blizzard/retail-70688-graphics-preset-projection.rs` | Named native producer observations | Auction selectors and graphics preset inputs | Category IDs, selectors and preset values are numeric; there are no filter labels in `retail-filter-groups.json`. The project defines the projection and labels cross-build inference. |
| `crates/sim-system/src/c_api/forever_enum_values.lua` | Forever `Blizzard_APIDocumentationGenerated` files named in comments | Client enum corrections as Lua assignments | Enum names and members are identifiers; numbers are values, not player-facing text. The Lua assignments are project code. |
| `data/blizzard/baselines/ptr-12-1-5-remaining-structures.lua`; `data/blizzard/wow-client-diff/diff_*.txt` | Native API probes, also compared to the simulator in the diff files | Captured structures or edited client/simulator deltas | API names, keys and string values where present. This is output from probes, not a copy of Blizzard source files. |

### Other string columns in DB2 CSVs

The `_lang` rule also covers titles, source text, notes, tooltip text, names and descriptions in the other CSVs. Non-localized string columns in the checked exports are:

- `AreaTable.ZoneName`; `ChrClasses.Filename`, `PetNameToken`; `ChrRaces.ClientFileString`, `ClientPrefix`; `NameGen.Name`; `LFGDungeonDetail.MapName`.
- `BattlePetEffectProperties.ParamLabel_0` through `_5`; `BattlePetState.LuaName`; `FactionGroup.InternalName`; `GarrPlot-architect-subset.Name`; `SkillLine.NeutralDisplayName`; `TraitCost.InternalName`.
- `GlobalColor.LuaConstantName`; `UiTextureAtlasElement.Name`; `UiTextureAtlasMember.CommittedName`; `UiTextureKit*.KitPrefix`; `UiWidget-delve-background-subset.WidgetTag`; `UiWidgetVisTypeDataReq-delve-background-subset.Name`; `UiWidgetVisualization-delve-background-subset.Name`.

## Third party

| Path pattern | Source and license stated in the repository | What it holds |
| --- | --- | --- |
| `data/third-party/wow-listfile/wow-ui-sim-listfile{.csv,.provenance.json}`; `data/third-party/wow-listfile/db2/**/listfile.csv` | [WoW community listfile](https://github.com/wowdev/wow-listfile); license not stated in the repo | File data IDs and asset paths; the first file is a project-selected subset. |
| `data/third-party/WoWDBDefs/db2/**/*.dbd`; `data/third-party/WoWDBDefs/chr-select-screen/definitions/*.dbd`; `data/third-party/WoWDBDefs/character-service-info/*.dbd` | [WoWDBDefs](https://github.com/wowdev/WoWDBDefs), CC BY-SA 4.0 per [notices](../THIRD-PARTY-NOTICES.md) | Table layouts, column names and types; not Blizzard row values. The same definitions also supply column names to some headers and generators in other rows. |
| `data/third-party/wowless/cvars-info/**`; `crates/sim-data-profile/data/third-party/wowless/{api_profile_*,cvar_info_*,cvar_profile_*,widget_methods_*}.rs`; `crates/sim-event/src/{product_events,valid_events*}.rs`; `crates/sim-base/src/xml/warning_schema.rs` | [Wowless](https://github.com/wowless/wowless) `data/products`; MIT notice in [`data/third-party/wowless/cvars-info/LICENSE.wowless`](../data/third-party/wowless/cvars-info/LICENSE.wowless) | API/widget/event names, CVar names, defaults, flags and capture metadata. Names and string defaults can be client values; event names are identifiers, not localized messages. |
| `crates/sim-data-profile/data/blizzard/{client_enums_classic,documented_enums_shared,documented_globals_*}.rs` | Mixed: Blizzard `Blizzard_APIDocumentationGenerated` and Wowless `globals.yaml`; same Wowless notice | Enum names, names and values of globals, member numbers and flags. `Str` values are strings; `Bool` and `Num` values are not. See the generator for which source supplies a member. |
| `crates/{sim-base,sim-system}/src/lua_api/globals/strings/string_data/game_errors/{era,mists,ptr,retail,wowforever}.rs`; `crates/sim-system/src/lua_api/globals/strings/string_data/{game_enums,more_strings,frame_tutorials}.rs`; `crates/sim-system/src/lua_api/globals/enum_data/{constants_values,missing_enums}.lua` | Wowless conversions identified in [notices](../THIRD-PARTY-NOTICES.md); same MIT notice | Game error indices and string keys, game enums, client UI and tutorial strings, constants and project additions. In string tuples, distinguish the key from the message; enum indices and flags are not text. |
| `data/third-party/warcraft-wiki/patch-api/sources/*.wikitext`; `data/third-party/warcraft-wiki/patch-api/sources/*-api-changes*.txt`; `data/third-party/warcraft-wiki/patch-api/source-cache/**/*-{response.json,wikitext.txt}` | [Warcraft Wiki](https://warcraft.wiki.gg/); CC BY-SA 4.0 as recorded in the [cache README](../data/third-party/warcraft-wiki/patch-api/source-cache/legacy-2026-10-09/README.md). See each source receipt for the page, revision and any other named source. | Wiki page bodies, text renderings, transcluded diff pages and MediaWiki response envelopes. These can include quoted client items. External links in a page are not sources of the entire file. |
| `tests/fixtures/ellesmere_hook_consumers.lua` | Archived measurement addons, named in the fixture; license not stated in the repo | Consumer excerpts; the fixture header identifies the excerpts as verbatim. |

## Written for this project

These are the project notes, reports, manifests, fixtures and code, not an author-by-author credit list. A simulator screenshot is a project capture; the game names, labels, icons and artwork visible in it can come from Blizzard. A probe can preserve client output without being Blizzard code.

| Path pattern | What the project wrote or recorded |
| --- | --- |
| `docs/*.md`; `docs/{addons,admin-api,examples,local,specs,wiki,wowdecomp-audit}/**`; `docs/gallery/README.md` | Owner/project notes, evidence, examples and probes. See [client excerpts in the wiki and specs](#client-excerpts-in-the-wiki-and-specs). A reference to a Lua/XML path does not copy the file. |
| `docs/gallery/*.{png,webp}` | Simulator screenshots listed in `docs/gallery/README.md`. These can show Blizzard UI artwork, item names and other labels as pixels. |
| `data/project/generated/**`; `data/project/baselines/**`; `docs/baselines/*.md`; `data/project/wow-client-diff/{README.md,WowBehaviorTest.lua,WowDiscovery.lua,generated_data_refresh_manifest.json}` | Generated checklists, local captures and reports, and project-authored probes. The baseline error JSON can contain client error messages. |
| `data/project/{calendar,forever-addon-audit,test-perf}/**`; `data/project/listfile-overrides.csv` | Demo IDs, addon and performance findings, and manual path mappings. Addon/file names in a report or mapping are identifiers from its subject. |
| `data/blizzard/db2/**/*.json`; `data/blizzard/db2/**/{.gitattributes,README.md,MountLinkModelCounts.tsv}` except `data/blizzard/db2/**/{character-creation-catalog,character-names,covenant-display,expansion-display-records,garrison-talent-catalog,pet-ability-catalog,pet-ability-effects,LfgProposalEncounter-subset}.json` | Provenance, verification, export configuration and join counts. Receipts can also preserve sample values or names of client records. |
| `data/blizzard/chr-select-screen/*/PROVENANCE.md`; `data/blizzard/item-descriptor/**/PROVENANCE.md`; `data/project/spell-catalog/**` | Source receipts and cross-build comparisons; quoted templates and named client rows remain client data. |
| `data/project/patch-api/*.json`; `data/{project,third-party/warcraft-wiki}/patch-api/sources/*.json`; `data/project/patch-api/sources/*-ptr-cache-manifest.txt`; `data/third-party/warcraft-wiki/patch-api/source-cache/**/{README.md,manifest.json}` | Patch audit scopes, page inventory, provenance, registers, results and cache manifests. Some JSON fields preserve wiki or client text; follow the record's source and line reference. |
| `data/project/secure-publication/**`; `data/project/native-screens.csv`; `crates/sim-loading/src/c_api/secure_publication_data.rs` | Project audit of global publication and generated mask/index data; names refer to client globals. See the evidence labels below. |
| `crates/sim-data-profile/data/project/{cvar_names.rs,gen_area_table.rs,native_keep_*.rs,missing_methods/*.txt,widget_method_corrections.tsv}`; `crates/sim-event/src/{known_events,lib}.rs` | Generator, lookup composition and project-curated lists or corrections. API, CVar and widget names are identifiers; omission from a list is not client data. |
| `Interface/AddOns/{Admin,SimCommands,TestFramework}/**`; `Interface/TestAddOns/Wowless/**` except `Interface/AddOns/SimCommands/textures/minimap-placeholder.webp` | Simulator addons and project tests for Wowless, not the external Wowless addon. |
| `tools/**`; `patch-tests/**`; `test_addons/**` | Project generators, test and addon facsimiles, measurement reports and fixture setup. For example, `tools/classic-addon-fixtures/` has small reproductions, not complete addon distributions. Reference names and literals retain their source. |
| `tests/**`; `crates/sim-data-profile/testdata/**` except `tests/fixtures/{ellesmere_hook_consumers.lua,currency-types-12.1.0.69497.json}` | Project test harnesses and fixtures, expected outputs and observations. These can include client names/text, extracted rows, consumer snippets or observed ordering marked in the fixture. Synthetic examples: `tests/fixtures/casc-installed-products.db` and the fonts generated by `tests/fixtures/overhang_font/generate.py`. |
| `src/lua_api/globals/{strings,enum_data}/**`; `crates/sim-*/src/lua_api/globals/{strings,enum_data}/**` except `crates/{sim-base,sim-system}/src/lua_api/globals/strings/string_data/game_errors/{era,mists,ptr,retail,wowforever}.rs` and `crates/sim-system/src/lua_api/globals/{strings/string_data/{core_strings,game_enums,more_strings,frame_tutorials}.rs,enum_data/{constants_values,missing_constants,missing_enums,wrath_game_errors}.lua}` | Publication code, re-exports, constants and compatibility choices. The project writes the mapping code; refer to the defining table, not a re-export, for the origin of an entry. |
| `{src,crates/{sim-base,sim-quests}/src}/lua_api/globals/quest_surface/data.rs`; `crates/sim-base/src/{lua_api/sim_substates/quest_log.rs,lua_api/sim_substates/quest_log/wrath_seed.rs,quest_poi_blobs.rs}` | Authored quest titles, descriptions, objectives, rewards and POI examples. `AuthoredQuest` entries 80000 and 80001 are examples, not DB2 rows. The Wrath attributes use inferred area IDs. Native names can also appear in the scenarios. |
| `crates/sim-system/src/c_api/c_tts_settings/preferences.rs` | Project TTS settings code with chat-type names and defaults from UI Lua named in the header. |
| `crates/sim-base/src/cvars.yaml`; `{src,crates/sim-*/src}/c_api/scenario_observations/**` | Simulator defaults and scenario choices. CVar keys name client settings; some defaults are captured (`344bd5904e`), others are simulator choices. The former `src/cvars.yaml` moved to `crates/sim-base/src/cvars.yaml`. Follow each record's source comment for copied values. |
| `{src,crates/sim-*/src}/lua_api/**/{currency_data,spellbook_data,profession_data,game_data}/**`; `crates/sim-base/src/lua_api/state/defaults/lfg/catalog.rs` except `crates/sim-base/src/lua_api/{game_data/allied_races.rs,globals/{currency_data/mists/types.rs,profession_data/retail_recipes.rs,spellbook_data/retail.rs}}` | Scenario values, projections and lookup code. For example, `seeded_auras.rs` holds spell IDs and simulator values, not spell prose. Look up the underlying record in the Blizzard rows above. |
| `{src,crates/sim-*/src}/**/{c_adventure_journal,mists_glyphs,mists_talents,warning_schema}.rs`; `src/c_api/{secure_publication_data.rs,c_legendary_crafting/catalog.rs}`; `crates/sim-quests/src/c_api/c_adventure_journal/reward.rs` except `crates/sim-base/src/{xml/warning_schema.rs,c_api/{mists_glyphs,mists_talents}.rs}` | Publication and lookup code, re-exports, and scenario inputs. Text values in the source tables have their own rows above. |

### Origin not established

| Path pattern | What is known |
| --- | --- |
| `data/blizzard/wow-api-functions.txt`; `data/blizzard/forever-spell-ids.txt` | API names and spell IDs, respectively; origin not established for the exact lists. |
| `crates/sim-system/src/lua_api/globals/{strings/string_data/core_strings.rs,enum_data/{missing_constants,wrath_game_errors}.lua}` | Origin not established for all entries. `core_strings.rs` includes UI/error string tuples. For example, `ERR_NOT_IN_COMBAT` matches `GlobalStrings`, but the file does not give an origin for each entry. These files also contain constants and legacy error names/numbers. The Wrath file header says it retains old numbers for which no source was available. |
| `Interface/AddOns/SimCommands/textures/minimap-placeholder.webp`; `installer/**/*.png` | Bundled placeholder map and launcher icons; origin not established for the artwork. |

### Derived or guessed values

- **INFERRED:** `crates/sim-data-profile/data/blizzard/area_table_retail.rs` uses `ContinentID` for the native unsigned-16 result. `ui_map_assignments_*.rs` uses CSV order where the native tie order is unknown. `global_colors_*.rs` describes which builds use inferred feed, tag and ordering rules. These are interpretations of extracted rows, not new extracted fields.
- **INFERRED:** `crates/sim-data/blizzard/data/{items,currency_containers,currency_transfer}.rs` identifies fields from their use (`ItemSparse` flag words and class/subclass, container columns, and `WarbondTransferPercentage`). `data/blizzard/auction-house/retail-filter-groups.json` labels use of 70688 evidence for 70783. `crates/sim-data-profile/data/blizzard/stationery_wrath.rs` labels use of the 3.4.3 table for 3.3.5a.
- **INFERRED:** `data/blizzard/db2/wowforever-1.60.1.70707/{camelot-traits,starter-spellbook,currency-catalog,westfall-scenario}-provenance.json` separates copied inputs from simulator config IDs, starter filters, currency balances, and Westfall quest names/text/levels/progress. The quest prose described as scenario-authored is not a quest DB2 text export. `data/blizzard/db2/retail-12.1.5.70783/statistics-scenario.provenance.json` identifies scenario quantities, not lifetime counts. Other seed receipts name their selection and projection rules.
- **INFERRED:** `data/blizzard/db2/retail-12.1.5.70688/{honor-milestone-seed,vault-raid-caption,wardrobe-set-seed,mythic-season-seed,weekly-reward-vault}-provenance.json` and `MountLinkDisplays.provenance.json` label milestone selection, display season/thresholds, set-source selection, map joins and mount conditions. `data/blizzard/db2/retail-12.1.5.70783/wardrobe-item-icons.provenance.json` labels the alternate icon join. The values in the input rows do not prove these selections.
- **INFERRED:** `data/blizzard/base_mana/provenance.json` names reuse of a client table. `tools/gen_adventure_journal.py` assigns quantity and sort order to unnamed columns used for `data/blizzard/adventure_journal_items.tsv`.
- **INFERRED:** `data/project/secure-publication/provenance.json` reports 209 inferred source rows and says the runtime output uses only verified rows. In `data/project/spell-catalog/retail-aura-description-comparison.json`, a match between two known source builds is not an extraction from the target build.
- **GUESS:** `data/project/forever-addon-audit/runtime-coverage.json` calls the secret-policy behavior a guess, not a measured client rule. The legacy numbers in `crates/sim-system/src/lua_api/globals/enum_data/wrath_game_errors.lua` have no established source; do not label them extracted.

### Client excerpts in the wiki and specs

Count each file once, even when it has more than one type of excerpt. **Lua/XML** means a matching code fragment, not necessarily a byte-for-byte block. **Text** means the quoted value matches a client text field; **key** identifies a matching client identifier, not display text. **Row** means at least the ID and one text field match on the same table line; other cells can be project prose or values. The number beside each type is a line in the file.

The scan compared inline examples and fenced Lua/XML with 7,856 distinct files from the seven local Blizzard UI caches (an exact run of at least 17 tokens, ignoring whitespace). It compared quoted labels with the tracked GlobalStrings and the text fields of DB2 CSV/TSV exports. It matched table cells against IDs and text in the same DB2 row. References, paraphrases and project probes do not count by themselves. A text match shows the same value, not how the author found it. Short or edited excerpts and builds not in the caches can escape this scan.

Sample checks: [`wiki/investigations/adventure-guide-boss-icons.md`](wiki/investigations/adventure-guide-boss-icons.md) has a Lua fence that names the Encounter Journal consumer; [`specs/forever-global-strings.md`](specs/forever-global-strings.md) quotes the value of `VOICE_CHAT_SERVICE`; [`specs/classic-merchant.md`](specs/classic-merchant.md) labels its DB2 `Flags_0` table. I also checked the short `format` call in the Wrath startup note against the cached source. The animation timing note has an adapted example, not a verbatim quote.

**`docs/specs/` — 69 files with matches or a marked adaptation**

- [addon-metadata-lookup.md](specs/addon-metadata-lookup.md) — text 10
- [allied-race-info.md](specs/allied-race-info.md) — text 10
- [api-contract-probe.md](specs/api-contract-probe.md) — text 73
- [base-spell-specialization-security.md](specs/base-spell-specialization-security.md) — text 10
- [button-script-click.md](specs/button-script-click.md) — text 14
- [c-factory-cf2-housing-supertracking.md](specs/c-factory-cf2-housing-supertracking.md) — key 9
- [calendar-event-creation.md](specs/calendar-event-creation.md) — text 15
- [chat-text-emote-feedback.md](specs/chat-text-emote-feedback.md) — text 7
- [classic-atlas-data.md](specs/classic-atlas-data.md) — key 9
- [classic-battleground-queue.md](specs/classic-battleground-queue.md) — text 24
- [classic-calendar-panel.md](specs/classic-calendar-panel.md) — text 9
- [classic-item-tooltips.md](specs/classic-item-tooltips.md) — text 33
- [classic-merchant.md](specs/classic-merchant.md) — row 64
- [classic-tooltip-setters.md](specs/classic-tooltip-setters.md) — text 11
- [classic-trainers.md](specs/classic-trainers.md) — text 47
- [cooldown-numeric-methods.md](specs/cooldown-numeric-methods.md) — text 8
- [death-recap-events.md](specs/death-recap-events.md) — text 20
- [documented-client-functions.md](specs/documented-client-functions.md) — text 84
- [encounter-event-sound-no-error.md](specs/encounter-event-sound-no-error.md) — Lua/XML 12, text 86
- [forever-atlas-data.md](specs/forever-atlas-data.md) — key 10
- [forever-global-strings.md](specs/forever-global-strings.md) — text 27
- [forever-seeded-content.md](specs/forever-seeded-content.md) — text 11
- [forever-visible-ui-61.md](specs/forever-visible-ui-61.md) — text 77
- [forever-visible-ui-62.md](specs/forever-visible-ui-62.md) — text 74
- [frame-alpha-gradient.md](specs/frame-alpha-gradient.md) — Lua/XML 15
- [glue-login-flow.md](specs/glue-login-flow.md) — text 801
- [housing-catalog-variants.md](specs/housing-catalog-variants.md) — text 23
- [housing-service-and-editor-input.md](specs/housing-service-and-editor-input.md) — text 39
- [interaction-npc.md](specs/interaction-npc.md) — text 8
- [item-levels.md](specs/item-levels.md) — text 51
- [item-values.md](specs/item-values.md) — text 42
- [mac-options.md](specs/mac-options.md) — text 8
- [mists-global-strings.md](specs/mists-global-strings.md) — text 9
- [mists-reputation-fixture.md](specs/mists-reputation-fixture.md) — text 8
- [patch-1-13-5-source-accounting.md](specs/patch-1-13-5-source-accounting.md) — text 12
- [patch-12-0-5-publication-sweep.md](specs/patch-12-0-5-publication-sweep.md) — text 8
- [pet-info-by-item.md](specs/pet-info-by-item.md) — text 50
- [quest-details.md](specs/quest-details.md) — text 9
- [retail-atlas-data.md](specs/retail-atlas-data.md) — key 9
- [script-object-environments.md](specs/script-object-environments.md) — text 88
- [session-finalization.md](specs/session-finalization.md) — text 10
- [shapeshift-forms.md](specs/shapeshift-forms.md) — text 48
- [spell-maw-powers.md](specs/spell-maw-powers.md) — Lua/XML 8
- [spell-tooltip-cost.md](specs/spell-tooltip-cost.md) — text 62
- [talents-panel.md](specs/talents-panel.md) — text 31
- [texture-file-dimensions.md](specs/texture-file-dimensions.md) — key 65
- [texture-filter-wrap-modes.md](specs/texture-filter-wrap-modes.md) — key 73
- [tooltip-artifact-power.md](specs/tooltip-artifact-power.md) — text 60
- [tooltip-hyperlink.md](specs/tooltip-hyperlink.md) — text 23
- [tooltip-item-detail-rows.md](specs/tooltip-item-detail-rows.md) — text 14
- [tooltip-item-use-line.md](specs/tooltip-item-use-line.md) — text 131
- [tooltip-layout-timing.md](specs/tooltip-layout-timing.md) — text 7
- [tooltip-loot-buyback.md](specs/tooltip-loot-buyback.md) — text 41
- [tooltip-named-rows.md](specs/tooltip-named-rows.md) — text 10
- [tooltip-owner-lifecycle.md](specs/tooltip-owner-lifecycle.md) — text 66
- [tooltip-pet-journal-unlock.md](specs/tooltip-pet-journal-unlock.md) — text 25
- [tooltip-spell-composition.md](specs/tooltip-spell-composition.md) — text 49
- [tooltip-spell-mount-identifiers.md](specs/tooltip-spell-mount-identifiers.md) — row 103
- [transmog-illusion-source-display.md](specs/transmog-illusion-source-display.md) — text 11
- [vanilla-example-quests.md](specs/vanilla-example-quests.md) — text 7
- [voice-audio-devices.md](specs/voice-audio-devices.md) — text 12
- [weapon-defense-skills.md](specs/weapon-defense-skills.md) — text 41
- [wrath-globals.md](specs/wrath-globals.md) — text 36
- [wrath-legacy-lod-apis.md](specs/wrath-legacy-lod-apis.md) — text 80
- [wrath-quest-log-projection.md](specs/wrath-quest-log-projection.md) — Lua/XML 15
- [wrath-reputation-rows.md](specs/wrath-reputation-rows.md) — text 36
- [wrath-tooltip-attachment.md](specs/wrath-tooltip-attachment.md) — text 38
- [xml-colors.md](specs/xml-colors.md) — Lua/XML 37
- [zone-ability-icon.md](specs/zone-ability-icon.md) — text 30

**`docs/wiki/` — 49 files with matches or a marked adaptation**

- [index.md](wiki/index.md) — key 5218, text 354
- [investigations/action-button-icon-mask.md](wiki/investigations/action-button-icon-mask.md) — key 53
- [investigations/adventure-guide-boss-icons.md](wiki/investigations/adventure-guide-boss-icons.md) — Lua/XML 10
- [investigations/api-contract-probes.md](wiki/investigations/api-contract-probes.md) — text 41
- [investigations/backpack-background-texture.md](wiki/investigations/backpack-background-texture.md) — key 9
- [investigations/casc-root-v2-parsing-missing-textures.md](wiki/investigations/casc-root-v2-parsing-missing-textures.md) — text 83
- [investigations/class-talents-trait-loadout-state.md](wiki/investigations/class-talents-trait-loadout-state.md) — key 60
- [investigations/consumer-selection-and-red-proof.md](wiki/investigations/consumer-selection-and-red-proof.md) — text 12
- [investigations/final-unit-frame-click-aura-proof.md](wiki/investigations/final-unit-frame-click-aura-proof.md) — text 21
- [investigations/fontstring-default-anchors.md](wiki/investigations/fontstring-default-anchors.md) — text 30
- [investigations/forever-camelot-catalogs.md](wiki/investigations/forever-camelot-catalogs.md) — key 7
- [investigations/forever-character-panel.md](wiki/investigations/forever-character-panel.md) — key 47
- [investigations/forever-login-startup.md](wiki/investigations/forever-login-startup.md) — text 146
- [investigations/forever-reputation-loot-party-recap.md](wiki/investigations/forever-reputation-loot-party-recap.md) — text 12
- [investigations/frame-position-baseline-drift.md](wiki/investigations/frame-position-baseline-drift.md) — key 46
- [investigations/generated-stubs-audit.md](wiki/investigations/generated-stubs-audit.md) — text 12
- [investigations/hero-spec-icon-bug.md](wiki/investigations/hero-spec-icon-bug.md) — key 16
- [investigations/lfd-dungeon-list-empty.md](wiki/investigations/lfd-dungeon-list-empty.md) — text 3
- [investigations/lua-owned-fallback-retirement.md](wiki/investigations/lua-owned-fallback-retirement.md) — text 128
- [investigations/mask-texture.md](wiki/investigations/mask-texture.md) — key 66
- [investigations/mists-cast-startup-visibility.md](wiki/investigations/mists-cast-startup-visibility.md) — text 11
- [investigations/mists-ej-summary-parser.md](wiki/investigations/mists-ej-summary-parser.md) — Lua/XML 39
- [investigations/mists-global-strings.md](wiki/investigations/mists-global-strings.md) — text 13
- [investigations/mists-spellbook-size.md](wiki/investigations/mists-spellbook-size.md) — text 7
- [investigations/partyframe-portrait-composition.md](wiki/investigations/partyframe-portrait-composition.md) — key 3
- [investigations/partyframe-statusbar-textures.md](wiki/investigations/partyframe-statusbar-textures.md) — key 34
- [investigations/patch-1-13-5-api-audit.md](wiki/investigations/patch-1-13-5-api-audit.md) — text 15
- [investigations/patch-12-0-5-api-audit.md](wiki/investigations/patch-12-0-5-api-audit.md) — text 744
- [investigations/patch-12-1-5-api-audit.md](wiki/investigations/patch-12-1-5-api-audit.md) — text 77
- [investigations/retail-allthethings-name-lookups.md](wiki/investigations/retail-allthethings-name-lookups.md) — text 9
- [investigations/retail-visible-ui-audit8.md](wiki/investigations/retail-visible-ui-audit8.md) — text 19
- [investigations/store-secure-pool-constructors.md](wiki/investigations/store-secure-pool-constructors.md) — text 3
- [investigations/talent-sheen.md](wiki/investigations/talent-sheen.md) — adapted example 29, key 7
- [investigations/target-aura-private-count.md](wiki/investigations/target-aura-private-count.md) — text 23
- [investigations/three-slice-button-tiling.md](wiki/investigations/three-slice-button-tiling.md) — key 19
- [investigations/tooltip-alignment.md](wiki/investigations/tooltip-alignment.md) — text 9
- [investigations/tooltip-double-box.md](wiki/investigations/tooltip-double-box.md) — text 10
- [investigations/tooltip-layout-timing.md](wiki/investigations/tooltip-layout-timing.md) — text 8
- [investigations/tooltip-owner-lifecycle.md](wiki/investigations/tooltip-owner-lifecycle.md) — text 3
- [investigations/ui-capture-fidelity.md](wiki/investigations/ui-capture-fidelity.md) — text 32
- [investigations/world-map-voice-chat-alerts.md](wiki/investigations/world-map-voice-chat-alerts.md) — key 70
- [investigations/wrath-startup-u-residuals.md](wiki/investigations/wrath-startup-u-residuals.md) — Lua/XML 13
- [investigations/xml-scale-attribute.md](wiki/investigations/xml-scale-attribute.md) — key 12
- [log.md](wiki/log.md) — text 1352
- [reference/layout-lock-inventory.md](wiki/reference/layout-lock-inventory.md) — text 26
- [systems/casc-asset-cache.md](wiki/systems/casc-asset-cache.md) — key 27
- [systems/layout-system.md](wiki/systems/layout-system.md) — text 62
- [systems/lua-api.md](wiki/systems/lua-api.md) — row 759, text 664
- [systems/rendering-pipeline.md](wiki/systems/rendering-pipeline.md) — key 87, text 154

## Check one record

1. Find the file in the tables above. In a generated file, read the `Generated by`/`Generated from` header. In a packed file, use the generator's column or encoding map, not the appearance of the bytes.
2. Read the neighboring `*.provenance.json`, `*-provenance.json`, `provenance.json` or `PROVENANCE.md`. Check the product, build, locale, table and source hash. A project's selected subset, join, order, or default can differ from the exported table.
3. For a `wago.tools` export, use the recorded table and build, for example `https://wago.tools/db2/GlobalStrings/csv?build=12.1.5.70448&locale=enUS`. Match by ID or by `BaseTag` for GlobalStrings. For local CASC data, use the build and file data ID in the receipt. `wago.tools` is the delivery source for those exports, not the author of the client text.
4. In a note or audit, keep the surrounding project explanation separate from a quoted block, literal value or source row. If neither the file nor a cited source identifies a value, its origin is not established. Do not infer origin from a matching name alone.
