# Warband character group cap

VERIFIED: Retail `Blizzard_GlueXML_Mainline.toc:28` selects `Mainline/CharacterSelect/CharacterSelectList.xml`, whose `OnLoad` binds the original list mixin. `CharacterSelectList.lua:10` formats the disabled Add Group tooltip from `GetMaxWarbandGroupCount`; `CharacterSelect.lua:1407–1408` compares the group count with the same cap. Forever `CharacterSelectList.lua:12` and `CharacterSelect.lua:1441` use the same getter. UNKNOWN: no declaration was found in the pinned generated documentation for either profile.

## What it must do
- [ ] INFERRED: `A_Admin.SetGlobalObservations` accepts `maxWarbandGroupCount`. The original character list displays that count in the Add Group disabled tooltip.
- [ ] INFERRED: the unsupplied scenario retains the former simulator cap (4), not verified native policy.
- UNKNOWN: native cap sources, account restrictions and update timing.

## Implementation inventory
- `src/lua_api/globals/real/global_observations.rs`: supplied group cap query.

## Tests asserting this spec
- `tests/glue_character_select.rs::original_character_list_tooltip_uses_supplied_warband_group_cap`.
