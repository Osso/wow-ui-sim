# Expansion display catalog

**INFERRED (Retail):** `CanUpgradeToCurrentExpansion` compares the supplied account-owned expansion with the current expansion of the client. If ownership is not supplied, the account owns the highest expansion of the client (simulator choice); it does not follow the display level. The original Character Select lock uses the Boolean to decide whether an expansion purchase can unlock a character (`Mainline/CharacterSelect/CharacterSelectListElements.lua:1230–1232`). `ExpansionDocumentation.lua:10` verifies the Boolean result; other native offer gates remain UNKNOWN. `tests/api_gaps_76.rs` tests both owned and unowned cases.

**INFERRED (Forever):** The same account comparison applies to `CanUpgradeToCurrentExpansion`. `Blizzard_GlueXML.toc` selects the Mainline row whose purchase predicate calls it at `CharacterSelectListElements.lua:1295`. `ExpansionDocumentation.lua:10` declares the Forever member. `tests/forever_startup_services.rs` supplies two ownership levels.

VERIFIED: Retail and Forever `ExpansionDocumentation.lua:55–66` and `:64–75` declare `GetExpansionDisplayInfo(expansionLevel, desiredReleaseType)` with a nilable `ExpansionDisplayInfo`. Retail `Blizzard_GlueXML_Mainline.toc:33` selects `Mainline/CharacterSelect.lua:1152–1164`, which reads the upgrade expansion display to obtain its features and texture kit.

## Display level and account level

VERIFIED (clean-room request 141): `GetClientDisplayExpansionLevel` returns `Locale.ClientDisplayExpansion` and 0 without a record; the native account level is 0 before a session supplies it. The simulator models a logged-in account.

VERIFIED: the Forever 1.60.1.70707 `Locale` export has `ClientDisplayExpansion` 0 in both enUS rows. INFERRED: the other clients show the expansion that they run.

## Client records

VERIFIED (clean-room request 141): an omitted release type is 1; the lookup needs an exact expansion level and release type, returns nil without a record, and substitutes no other level.

VERIFIED: the Forever 1.60.1.70707 `UIExpansionDisplayInfo` export has one row (level 0); `UIExpansionDisplayInfoIcon` has its three features.

INFERRED:
- `Field_12_0_0_63854_004` (1 in that row) is the release type.
- `banner` is the `UiTextureAtlasElement` name of `ExpansionBanner`. No loaded Forever Lua reads it.
- `UiTextureKitID` 0 is an empty kit name; features follow ascending row ID.

## What it must do
- [ ] On Forever without a supplied catalog, the query answers from `data/db2/wowforever-1.60.1.70707/expansion-display-records.json` (`tools/gen_expansion_display.py`): the level 0 record with release type 1, else nil.
- [ ] Forever display and account expansion levels are 0; Retail and PTR account level is the current expansion unless supplied.
- [ ] INFERRED: `A_Admin.SetGlobalObservations` accepts `expansionDisplayRecords`, each with `expansionLevel`, optional `releaseType`, and `info` matching the documented structure.
- [ ] INFERRED: the original upgrade panel displays the supplied expansion's feature rows and texture kit. A supplied catalog replaces the client's records; a row without `releaseType` has release type 1. A client without a pinned export (Retail, PTR) keeps the empty display while unsupplied.
- UNKNOWN: Retail and PTR records, storefront updates.
- Not drawn: the login background is an M2 model (no 3D rendering); glue music and ambience are recorded requests (no Glue audio backend).

## Implementation inventory
- `src/lua_api/globals/real/global_observations.rs`: client records, supplied catalog and query.
- `src/lua_api/globals/real/client_info.rs`: account and display levels.

## Tests asserting this spec
- `tests/forever_startup_services.rs::forever_expansion_display_follows_the_pinned_record`.
- `tests/glue_login.rs::forever_login_screen_uses_the_display_record_assets`.
- `tests/api_gaps_76.rs::retail_unsupplied_expansion_display_stays_empty`.
- `tests/glue_character_select.rs::original_upgrade_banner_projects_supplied_expansion_display`.
