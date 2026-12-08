# Expansion display catalog

**INFERRED (Retail):** `CanUpgradeToCurrentExpansion` compares the supplied account-owned expansion with the advertised current expansion. If ownership is not supplied, the account owns the current expansion in the default scenario. The original Character Select lock uses the Boolean to decide whether an expansion purchase can unlock a character (`Mainline/CharacterSelect/CharacterSelectListElements.lua:1230–1232`). `ExpansionDocumentation.lua:10` verifies the Boolean result; other native offer gates remain UNKNOWN. `tests/api_gaps_76.rs` tests both owned and unowned cases.

**INFERRED (Forever):** The same account comparison applies to `CanUpgradeToCurrentExpansion`. `Blizzard_GlueXML.toc` selects the Mainline row whose purchase predicate calls it at `CharacterSelectListElements.lua:1295`. `ExpansionDocumentation.lua:10` declares the Forever member. `tests/forever_startup_services.rs` supplies two ownership levels.

VERIFIED: Retail and Forever `ExpansionDocumentation.lua:55–66` and `:64–75` declare `GetExpansionDisplayInfo(expansionLevel, desiredReleaseType)` with a nilable `ExpansionDisplayInfo`. Retail `Blizzard_GlueXML_Mainline.toc:33` selects `Mainline/CharacterSelect.lua:1152–1164`, which reads the upgrade expansion display to obtain its features and texture kit.

## What it must do
- [ ] INFERRED: `A_Admin.SetGlobalObservations` accepts `expansionDisplayRecords`, each with `expansionLevel`, optional `releaseType`, and `info` matching the documented structure.
- [ ] INFERRED: the original upgrade panel displays the supplied expansion's feature rows and texture kit. An explicit catalog without a matching row returns nil; a wholly unsupplied catalog retains the previous empty simulator display fixture.
- UNKNOWN: native release-type default resolution, expansion catalog and storefront updates.

## Implementation inventory
- `src/lua_api/globals/real/global_observations.rs`: supplied display catalog and query.

## Tests asserting this spec
- `tests/glue_character_select.rs::original_upgrade_banner_projects_supplied_expansion_display`.
