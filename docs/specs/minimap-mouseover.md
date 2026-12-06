# Minimap area hover text

VERIFIED: Retail `Blizzard_Minimap_Mainline.toc:5–7` selects `Mainline/Minimap.lua`, whose `Minimap_OnUpdate` at 302–305 calls `GameTooltip:SetMinimapMouseover`. Forever's `Blizzard_Minimap.toc` selects the Mainline family and Camelot additions; `Mainline/Minimap.lua:279–282` uses the same setter. Both profiles declare `GetMinimapMouseover` in `TooltipInfoDocumentation.lua:619`.

## What it must do

- [ ] INFERRED: When the simulator has a supplied zone and subzone but no point-specific map hover observation, the tooltip reports those supplied names in zone/subzone order, omitting empty names. It must not report an unrelated fixed location.
- [ ] The original minimap area hover and original zone-button hover report Dalaran / Krasus Landing and Orgrimmar / Valley of Strength for the respective supplied states.

## Implementation inventory

- `src/lua_api/globals/missing_surface/tooltip_info/probes.rs`: zone-state tooltip projection.

## Tests asserting this spec

`tests/retail_visible_ui_18.rs` and `tests/forever_visible_ui_16.rs` (`original_minimap_dalaran_hover`, `original_minimap_orgrimmar_hover`).

## Out of scope

UNKNOWN: native point-specific map hover selection and visual parity. Map art, blips and cursor spatial observations are outside this contract.
