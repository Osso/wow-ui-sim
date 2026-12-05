# Glue expansion upgrade banner

VERIFIED: Retail `ExpansionDocumentation.lua:232` and Forever `ExpansionDocumentation.lua:241` declare `ShouldShowExpansionUpgradeBanner()` returning a Boolean. Retail `Blizzard_GlueXML_Mainline.toc:33` selects `Mainline/CharacterSelect.lua:1116–1164`, where the paid account banner depends on this query.

INFERRED: The supplied `A_Admin.SetGlobalObservations` field `showExpansionUpgradeBanner` represents the account offer decision independently of trial account status. False is the empty offline scenario. The original consumer selects the banner text and catalog features. UNKNOWN: native eligibility, account offer lifetime, and storefront rules.

## What it must do

- [x] INFERRED: The original paid-account banner follows the supplied offer decision while preserving trial account handling.

## Implementation inventory

- `src/lua_api/globals/real/global_observations.rs` — supplied account offer state.

## Tests asserting this spec

- tests/glue_character_select.rs — `original_upgrade_banner_follows_supplied_account_offer`.

## Known gaps

- [ ] UNKNOWN: Native account offer generation.
