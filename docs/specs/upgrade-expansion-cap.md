# Upgrade expansion cap

VERIFIED: Retail and Forever `ExpansionDocumentation.lua:176` and `:185` declare `GetUpgradeExpansionLevel`. Retail `Blizzard_GlueXML_Mainline.toc:33` selects `Mainline/CharacterSelect.lua:1090–1114`; the original upgrade panel clamps the upgrade expansion to the returned cap.

## What it must do
- [ ] INFERRED: `A_Admin.SetGlobalObservations` accepts `upgradeExpansionLevel` and the original panel clamps to the supplied expansion level.
- [ ] INFERRED: an unsupplied scenario preserves the previous simulator value (80), not a claim about native expansion levels.
- UNKNOWN: native account/store eligibility, publication lifetime and cap updates.

## Implementation inventory
- `src/lua_api/globals/real/global_observations.rs`: supplied cap and query.

## Tests asserting this spec
- `tests/glue_character_select.rs::original_upgrade_panel_uses_supplied_upgrade_expansion_cap`.
