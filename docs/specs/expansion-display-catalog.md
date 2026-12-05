# Expansion display catalog

VERIFIED: Retail and Forever `ExpansionDocumentation.lua:55–66` and `:64–75` declare `GetExpansionDisplayInfo(expansionLevel, desiredReleaseType)` with a nilable `ExpansionDisplayInfo`. Retail `Blizzard_GlueXML_Mainline.toc:33` selects `Mainline/CharacterSelect.lua:1152–1164`, which reads the upgrade expansion display to obtain its features and texture kit.

## What it must do
- [ ] INFERRED: `A_Admin.SetGlobalObservations` accepts `expansionDisplayRecords`, each with `expansionLevel`, optional `releaseType`, and `info` matching the documented structure.
- [ ] INFERRED: the original upgrade panel displays the supplied expansion's feature rows and texture kit. An explicit catalog without a matching row returns nil; a wholly unsupplied catalog retains the previous empty simulator display fixture.
- UNKNOWN: native release-type default resolution, expansion catalog and storefront updates.

## Implementation inventory
- `src/lua_api/globals/real/global_observations.rs`: supplied display catalog and query.

## Tests asserting this spec
- `tests/glue_character_select.rs::original_upgrade_banner_projects_supplied_expansion_display`.
