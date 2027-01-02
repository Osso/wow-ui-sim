# Classic professions

The trade skill window of Era, Anniversary, Wrath and Mists, and the craft window of Era and Anniversary, list the known recipes and create items. The profession trainer teaches more recipes.

## What it must do

- [ ] Give the character Blacksmithing and Enchanting at rank 80 of 150 and Mining at rank 90 of 150, with the recipes that need the rank or less, turn grey-capable at 100 or less and are not taught by an item.
- [ ] Open the window when the profession spell is cast; on Wrath and Mists also when `C_TradeSkillUI.OpenTradeSkill` is called. Blacksmithing and Mining use the trade skill window; enchanting uses the craft window on Era and Anniversary and the trade skill window on Wrath and Mists.
- [ ] Era and Anniversary publish only `GetItemReagentQualityInfo`, `GetTradeSkillDisplayName`, `GetTradeSkillTexture` and `IsGuildTradeSkillsEnabled` in `C_TradeSkillUI` (VERIFIED: `TradeSkillUIDocumentation.lua` and the wowless API list of 1.15.9), because addons test for the presence of a function. The globals `GetProfessionSkillLineID` and `GetTradeSkillTexture` do not exist there. INFERRED: as on the native client, a click on the recipe alert (`AlertFrameSystems.lua:945`) has no `OpenTradeSkill`; the vendor never shows that alert.
- [ ] List trade skill recipes under headers, orange recipes first. On Mists the headers are the rows of `TradeSkillCategory` by order key, then name (VERIFIED, clean room request 635); on the other clients the item subclasses by name (INFERRED). Collapse, expand, subclass, slot, name (ignoring case), level and have-materials filters change the list; on Mists also the skill-up filter, which hides grey recipes. A selected recipe stays selected when the order or a filter changes.
- [ ] On Wrath, send `TRADE_SKILL_FILTER_UPDATE` when the name filter changes. Before a window was opened, keep the answers of [the 12340 filter contract](wrath-legacy-lod-apis.md).
- [ ] Mists: the character is in the first tier: no recipe with Pandaria reagents. Rows return `numSkillUps` 1, `indentLevel` 0 and no rank bar. A profession without modeled recipes opens an empty list under its name. Mists never opens the craft window for enchanting; its CraftFrame globals are a separate legacy module. `GetCraftButtonToken` returns `USE` there, the value without an active craft (VERIFIED, answer 499).
- [ ] List craft recipes without headers. Era and Anniversary have the filters by enchanted slot and by have materials (VERIFIED: wowless API list of 1.15.9); their CraftFrame has no control for them.
- [ ] Show difficulty from the yellow and grey ranks, the craftable count from the bags, reagents, tools, links, [cooldown and spell focus](recipe-requirements.md) and tooltips.
- [ ] Smelting (2656) opens the Mining window; Mining (2575) opens none (VERIFIED: `SpellEffect` 47 and 33). Smelting is the first spell of the profession in the book, and the professions page shows only the spells that open a window (INFERRED). The same on Forever.
- [x] The default spell book of Wrath, Era and Anniversary lists Blacksmithing and Smelting in General while the character has the profession, and the stock buttons open the windows. The same list makes `IsSpellKnown` true (`PROFESSION_LINES`). Mining is not in the book (VERIFIED on Era: attribute 0x80 of `SpellMisc`; INFERRED on Wrath, whose row does not have it). Gap: Enchanting, whose window also opens, is not one of the two professions of the character. Test: `the_book_buttons_of_the_default_professions_open_their_windows`.
- [ ] Opening the trade skill window sends `TRADE_SKILL_UPDATE`, then `TRADE_SKILL_SHOW`, so that an open window changes to the other profession; another profession resets the filters (VERIFIED on Mists, request 635). A bag change while the window is open sends `TRADE_SKILL_UPDATE` in the next frame (INFERRED).
- [x] The skill list of Wrath, Era and Anniversary starts with the header "Professions" and the professions of the character with their ranks (INFERRED position). The unlearn button of the skill window calls `AbandonSkill(row)` (VERIFIED: stock dialogs); on the other clients the argument is the skill line. Unlearning sends `SKILL_LINES_CHANGED`, then `SPELLS_CHANGED`, because the spells of the profession leave the book (INFERRED). Test: `the_skill_window_unlearns_the_selected_profession`.
- [ ] Create one item with one cast of the recipe spell: the cast bar runs for its [cast time](spell-cast-times.md). When the cast is complete, use the reagents, add the product, and raise the rank by one for an orange recipe. `C_TradeSkillUI` and `GetProfessionInfo` read the same rank.
- [ ] The reagents limit the count. A count above one starts the next cast after each item. The same recipe during its cast only gets the new count. `UPDATE_TRADESKILL_RECAST` comes for an accepted request, for each next cast and for `StopTradeSkillRepeat`, not after the last item (VERIFIED on Mists, request 635), and for a cancelled cast (INFERRED). `GetTradeskillRepeatCount` gives the items that are left with the current one, else 1. A cancelled cast, no reagents or no bag space ends the request; `StopTradeSkillRepeat` ends it after the current item.
- [ ] A request for another recipe during a cast sends `UNIT_SPELLCAST_FAILED_QUIET` and changes nothing.
- [ ] Print `LOOT_ITEM_CREATED_SELF` or `LOOT_ITEM_CREATED_SELF_MULTIPLE` as `CHAT_MSG_LOOT`, and for a new rank `ERR_SKILL_UP_SI` as `CHAT_MSG_SKILL` (the events are INFERRED). An enchantment has no item line.
- [ ] The name filter searches the name and the text of the recipe and the name of its product, not the reagents. Gap: native also searches the stats and the text of the product. The bounds of the level filter are inclusive item levels of the product; zero is no bound. It takes numbers and strings with numbers: the search box of Mists passes strings (VERIFIED, `Mists/Blizzard_TradeSkillUI.lua`).
- [ ] Subclass and slot filters are masks: index zero shows all; `(i, 1, 1)` shows only entry `i`; `(i, 0, 1)` turns off only entry `i`. The getters give 1 or nil: index zero is on only while all show, and then no other entry is on, except an item subclass. A call without a change sends no event. VERIFIED on Mists (request 635), INFERRED on the others.
- [ ] Reagents and tools come from the carried bags and the keyring. An item in a bank bag (container 5 and above) does not count and is not used. A product does not stack in a bank bag ([placement](bag-placement.md)).
- [ ] For each item send `BAG_UPDATE`, `BAG_UPDATE_DELAYED`, the item line, `SKILL_LINES_CHANGED` and the skill line when the rank changes, then `TRADE_SKILL_UPDATE` or `CRAFT_UPDATE`.
- [ ] Without a required tool, change nothing and send `UI_ERROR_MESSAGE` "Requires <tool>" with the number of `LE_GAME_ERR_SPELL_FAILED_TOTEMS`; Wrath sends the text only.

### Trainer

- [ ] `A_Admin.OpenTrainer(profession)` opens the trainer frame for Blacksmithing (default) or Enchanting: `TRAINER_SHOW` on Wrath, the player interaction on Era, Anniversary and Mists.
- [ ] List the recipes with a grey rank up to 130 that the character does not know, under item subclass headers that collapse and expand. A recipe requires its yellow rank minus 30 and costs ten copper for each required point.
- [ ] Show each service as available, unavailable or used, and filter by these types. Used services start hidden.
- [ ] `BuyTrainerService` of an available, affordable service takes the money, adds the recipe to its window and sends `PLAYER_MONEY` and `TRAINER_UPDATE`. Otherwise change nothing.

- [ ] The items of the client's profession table also answer `GetItemInfo` and the other item lookups. The shared item table is of a later client and does not have them.

## Evidence

- VERIFIED: the window calls and return orders (`Blizzard_TradeSkillUI` and `Blizzard_CraftUI` of each client).
- VERIFIED: recipes, reagents, items and tools from the DB2 tables of Era 1.15.9.70003 (also Anniversary), Wrath 3.4.3.53788, Mists 5.5.4.70268 and Forever (`BUILDS` of `tools/classic_db2.py`; `tools/gen_classic_professions.py`). Forever uses only the catalog, for `C_TradeSkillUI`: Mining has Smelt Copper, Tin, Bronze and Silver there (`SkillLineAbility` line 186, child line 2946).
- INFERRED: the difficulty boundaries between yellow and grey, the recipe order in a group and the skill gain of one point for each orange craft.
- INFERRED: the trainer selection, the skill requirement (yellow rank minus 30) and the price. Trainer lists are server data. VERIFIED: `SkillLineAbility.MinSkillLineRank` is 1 for all recipes of Blacksmithing, Enchanting and Mining in the four tables, except six Blacksmithing rows (40, 75, 95), so it does not give the requirement; `TrivialSkillLineRankLow` and `High` give only the yellow and grey ranks.
- VERIFIED on Mists (clean room request 111): a missing tool item gives error 256 (`SPELL_FAILED_TOTEMS`), a missing tool category gives 51 (`SPELL_FAILED_S`). INFERRED: the text, and the item error on Era and Anniversary; its number there is UNKNOWN.
- Gap: the recipe tables have only the tool items of `SpellTotems`, not its tool categories. Only the Era recipes name tool items, so the other three clients never report a missing tool.
- UNKNOWN: native event order of a craft; the first order key of the recipes in a group (Mists). No recipe of the simulator is without reagents (`numAvailable` -1) or in a child category (`subheader`), so these two rules of request 635 have no code.

## Implementation inventory

- `data/blizzard/professions/<client>.tsv`, `tools/gen_classic_professions.py`
- `src/c_api/profession_catalog.rs`: the table of the active client (all clients except Retail and PTR)
- `src/c_api/classic_professions/`: list rows, one craft, trainer
- `src/lua_api/globals/real/classic_crafting.rs`: casts, repeat, events and chat lines
- `src/lua_api/globals/real/classic_trade_skill.rs`, `classic_trade_skill_filters.rs`, `classic_craft.rs`, `classic_trainer.rs`, `classic_profession_values.rs`
- `src/lua_api/frame/methods/widgets/tooltip/profession.rs`

## Tests asserting this spec

- `tests/classic_profession_panels.rs`
- `tests/test_showuipanel_toggles.rs` (`open_trade_skill_opens_blacksmithing_panel`)
- `tests/mists_trade_skill_api.rs`, `tests/mists_trainer_api.rs`

## Out of scope

- Class trainers ([classic-trainers.md](classic-trainers.md)), pet trainers, recipes from items, skill above 150, other professions, specializations.
- The trainer greeting and the NPC name and portrait.
- Recipes of Mining on Retail and PTR.
- A target item for an enchantment: it only uses its reagents.
- Spell focus objects: an anvil is always near.
- The Skills tab, the profession entries of the spellbook and `GetProfessions`.
