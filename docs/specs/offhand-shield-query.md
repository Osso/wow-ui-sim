# Offhand shield query

`C_PaperDollInfo.OffhandHasShield()` reports whether the player's offhand equipment resolves to an Armor-class, Shield-subclass item. The original character panel uses it as a separate visibility condition for the Block row.

## What it must do

- [ ] On Retail and Forever, return true for an Armor-class, Shield-subclass item in the player's offhand slot. Do not treat inventory type, item level or block chance as the classification.
- [ ] Return false when there is no player, the offhand slot is empty, the item is unknown or its class/subclass is not Armor/Shield. One `false` on negative results is **INFERRED** from the public signature and native Boolean staging.

## Evidence and applicability

- **VERIFIED declarations:** Retail `PaperDollInfoDocumentation.lua:258`; Forever `PaperDollInfoDocumentation.lua:267`.
- **VERIFIED consumers:** Retail `Blizzard_UIPanels_Game_Mainline.toc:20–21` selects `Mainline/PaperDollFrame.lua:271,1956–1964`; Forever `Blizzard_UIPanels_Game.toc:51,53,60` selects `Camelot/PaperDollFrameConstants.lua:87` and `Camelot/PaperDollFrame.lua:2472–2480`.
- **VERIFIED native scope (R88h139):** Retail 70688 and Forever 70707 check item class 4 and subclass 6. Exact 70783 machine equivalence is **INFERRED**.

## How it works

- [Equipment inputs](../admin-api/equipment.md)

## Implementation inventory

- `src/c_api/c_paper_doll_info.rs`: equipped item classification.
- `crates/sim-items/src/lua_api/globals/admin_equipment.rs`: optional scenario input for the independent block percentage consumed by the original stat row.

## Tests asserting this spec

- `tests/api_gaps_45_consumers.rs::paper_doll_displays_block_for_shield_but_not_weapon`: the selected original stat pane while equipping two distinct offhand items.

## Out of scope

- Block chance calculation and native equipment restrictions are unchanged.
