# Classic professions

The trade skill window of Era, Anniversary and Wrath, and the craft window of Era and Anniversary, list the known recipes and create items.

## What it must do

- [ ] Give the character Blacksmithing and Enchanting at rank 80 of 150, with the recipes that need rank 80 or less, turn grey-capable at 100 or less and are not taught by an item.
- [ ] Open the window when the profession spell is cast or `C_TradeSkillUI.OpenTradeSkill` is called. Blacksmithing uses the trade skill window; enchanting uses the craft window on Era and Anniversary and the trade skill window on Wrath.
- [ ] List trade skill recipes under item subclass headers, orange recipes first. Collapse, expand, subclass, slot, name (ignoring case), level and have-materials filters change the list. A selected recipe stays selected when the order or a filter changes.
- [ ] On Wrath, send `TRADE_SKILL_FILTER_UPDATE` when the name filter changes. Before a window was opened, keep the answers of [the 12340 filter contract](wrath-legacy-lod-apis.md).
- [ ] List craft recipes without headers. On Anniversary, filter them by enchanted slot and by have materials.
- [ ] Show difficulty from the yellow and grey ranks, the craftable count from the bags, reagents, tools, links, cooldown (none) and tooltips.
- [ ] Create at once: use the reagents, add the product, and raise the rank by one for an orange recipe. Stop when reagents or bag space end.
- [ ] Send `BAG_UPDATE`, `BAG_UPDATE_DELAYED`, `SKILL_LINES_CHANGED` when the rank changes, then `TRADE_SKILL_UPDATE` or `CRAFT_UPDATE`.
- [ ] Without a required tool, change nothing and send `UI_ERROR_MESSAGE` "Requires <tool>".

## Evidence

- VERIFIED: the window calls and return orders (`Blizzard_TradeSkillUI` and `Blizzard_CraftUI` of each client).
- VERIFIED: recipes, reagents, items and tools from the DB2 tables of Era 1.15.9.70576, Anniversary 2.5.6.70577 and Wrath 3.4.3.53788 (`tools/gen_classic_professions.py`).
- INFERRED: the difficulty boundaries between yellow and grey, the header order and the skill gain of one point for each orange craft.
- UNKNOWN: native event order of a craft, and the native error text for a missing tool.

## Implementation inventory

- `data/professions/<client>.tsv`, `tools/gen_classic_professions.py`
- `src/c_api/classic_professions/`: catalog, list rows, crafting
- `src/lua_api/globals/real/classic_trade_skill.rs`, `classic_trade_skill_filters.rs`, `classic_craft.rs`, `classic_profession_values.rs`
- `src/lua_api/frame/methods/widgets/tooltip/craft.rs`

## Tests asserting this spec

- `tests/classic_profession_panels.rs`
- `tests/test_showuipanel_toggles.rs` (`open_trade_skill_opens_blacksmithing_panel`, Wrath)

## Out of scope

- Learning recipes, skill above 150, other professions, specializations.
- Cast time and repeat: each request completes at once.
- A target item for an enchantment: it only uses its reagents.
- Spell focus objects: an anvil is always near.
- The Skills tab, the profession entries of the spellbook and `GetProfessions`.
