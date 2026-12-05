# Collection, recipe and party read projections

The modeled observation producer is compiled for Retail and WoW Forever. PTR declarations are cited for source accounting; PTR remains compile-check only.

## Collection acquisition

VERIFIED declarations: Retail/Forever `TransmogItemsDocumentation.lua:180,230,407/408,582/583,646/647`; PTR has the Forever positions. Retail original `Blizzard_FrameXMLUtil/CollectionsUtil.lua:146,227,367` displays artifact names, drops and holiday restrictions; `Blizzard_TransmogShared/Blizzard_TransmogShared.lua:120,489` selects a fallback and validates paired weapons.

INFERRED: `A_Admin.SetCollectionObservation` accepts `wardrobeAcquisition`, with a `sources` map keyed by source ID and an optional `fallbackWeaponSourceId`. Known sources may have an `artifact` (`name`, `hyperlink`), `pairedSourceId`, `holiday` or `drops` array. Encounter rows contain `instance`, `instanceType`, `tiers`, `encounter` and `difficulties` (generated structure at Retail line 1151). Source queries return no results without the matching record/field; an explicitly empty drops array returns an empty array. `GetFallbackWeaponAppearance` returns one nullable source ID. Inputs are scenario facts, not native constants. Source ID argument access follows the existing authenticated source selector.

## Group activity

VERIFIED declarations: Retail/Forever `PartyInfoDocumentation.lua:207,411`; PTR `:216,420`. Original Retail `Blizzard_UnitPopupShared/UnitPopupSharedButtonMixins.lua:1012–1024` displays remaining cooldown, and `Blizzard_DelvesCompanionConfiguration/Blizzard_DelvesCompanionConfiguration.lua:428–451` restricts configuration changes during delves.

INFERRED: `A_Admin.SetGroupActivityState` accepts `delveInProgress` and `abandonVoteCooldown` (`durationSeconds`, `timeLeftSeconds`). `IsDelveInProgress` requires active and not complete. `GetInstanceAbandonVoteCooldownTime` returns both supplied seconds when remaining is positive, otherwise no values. Snapshots replace previous input; they do not advance autonomously.

VERIFIED: `ClosestUnitPosition` is declared in all three mainline-family caches, `UnitDocumentation.lua:53`. INFERRED: `nearbyCreatures` maps each creature ID to a list of scene rows (`x`, `y`, `distance`). The global returns the three values from the nearest row, or no results when there are no matching units. The `AllowedWhenUntainted` selector uses authenticated decoding; coordinate secrecy uses the existing unit-stat restriction state pending native evidence. This supplies the previously absent dependency of the original Delves companion slot consumer.

## Recipe projections

VERIFIED: `C_Spell.GetSpellSkillLineAbilityRank` is declared in Retail `SpellDocumentation.lua:520`, Forever `:561`, PTR `:578`. The Retail Mainline alert reads ranks and skill lines (`Blizzard_FrameXML/Mainline/AlertFrameSystems.lua:985–1015`). The tracked-recipe chat-link handler calls `GetRecipeLink` (`Blizzard_ObjectiveTracker/Blizzard_ProfessionsRecipeTracker.lua:34–39`). The two legacy `C_TradeSkillUI` methods have no pinned generated declaration. Forever `Blizzard_ProfessionsTemplates/Blizzard_ProfessionsTemplates.toc:12–13` selects the recipe list whose original modified-click handler calls `GetRecipeLink` at `Blizzard_ProfessionsRecipeList.lua:48–57`; publish that method on Retail and Forever. `GetTradeSkillLineForRecipe` remains Retail-only.

INFERRED: `A_Admin.SetClientCatalog` accepts `rankedRecipeSpells` (spell ID to rank). `GetSpellSkillLineAbilityRank` reads this map through existing public spell-identifier resolution; an absent rank gives no result. Secret selectors remain conservatively rejected pending native evidence. `GetRecipeLink` uses the shared supplied spell/recipe link map (`A_Admin.SetSpellTradeSkillLink`). On Forever, known catalog recipes without a supplied link use the existing legacy recipe hyperlink encoding (recipe ID and name); unknown recipes give no results. Retail retains the supplied-only contract. The exact native Forever encoding and unlearned-recipe policy remain UNKNOWN. The original recipe row must insert its distinct link into the active chat edit box; `tests/forever_visible_ui_16.rs::original_learned_recipe_rows_insert_distinct_chat_links` exercises Copper Chain Pants (2662) and Rough Sharpening Stone (2660). The shared host setter accepts a known recipe even when it is absent from the compact spell table. `GetTradeSkillLineForRecipe` projects the existing recipe's profession skill line ID and name with nil parent for the base catalog; unknown recipes give no results.
