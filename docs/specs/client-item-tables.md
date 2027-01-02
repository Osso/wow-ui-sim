# Client item tables

Each client reads the `Item` and `ItemSparse` rows of its own build. Era and Anniversary are the same product and build (1.15.9), so they read one table.

## Data

- `tools/gen_item_catalog.py` writes `crates/sim-data-profile/data/blizzard/items_<client>.bin` from wago.tools exports. Provenance is beside the tables.
- The format is in `crates/sim-data-profile/src/item_table.rs`. The program contains only the table of the active client.
- A full row has both DB2 rows: name, quality, levels, price, stack size, binding, expansion, icon, inventory type, class and subclass. An `Item`-only row has class, subclass, inventory type and icon.
- The table decides which items exist and wins for each field that it has, on every client. Example: item 25 has level 1 on Retail and level 2 on Era.
- The detailed rows (`crates/sim-data/data/blizzard/items.rs`, `src/items.rs`) give only flags, stats, artifact and gem properties. The sockets come from a list of their own ([item-num-sockets](item-num-sockets.md)). A detailed row without a table row does not exist on that client. Example: 211993 on Era.
- An item that the host supplied (`SimState.item_overrides`) wins over both. `ItemOverrides::item_info` is the one lookup; `SimState::item_info` and all readers use it (item queries, tooltips, auctions, mail, merchants, sockets, character stats). Without a class of its own, the item keeps the listed class. A supplied row stays in memory.
- `items::get_item` gives the listed row only. The default data and `missing_required_item_id` use it.
- `items::get_item` returns `'static` rows. It makes one allocation per item ID that was read and keeps it, so the number of items limits the memory.

## Behavior

- Class and subclass come from the `Item` row, not from the inventory type. Item 159 is a Consumable.
- The equip location is the `Enum.InventoryType` token of the item, the same list as `GetItemInventorySlotKey`. Type 0 gives `INVTYPE_NON_EQUIP_IGNORE` (clean room answer 228: VERIFIED on Retail, PTR, Forever and Mists; INFERRED on Era and Anniversary). On Wrath it gives an empty text (INFERRED). A type outside 0 to 34 gives an empty text; the native result is UNKNOWN. Code that asks whether an item can be equipped tests the type, not the text.
- VERIFIED on Retail and Mists (clean room answer 129), INFERRED elsewhere:
  - An `Item`-only ID gives no values from `GetItemInfo` and seven values from `GetItemInfoInstant`.
  - An ID without rows gives no values from both.
- The icon is a value of the `Item` row. `SimState::item_icon` is the one lookup, so `GetItemIconByID`, `GetItemIcon`, `GetItemInfoInstant`, bags and recipes agree also for an `Item`-only ID. Without a row or with icon 0, `shown_item_icon` gives the question mark 134400. Rows with icon 0 (`ItemSparse` rows / `Item`-only rows): Retail and PTR 47 / 609, Forever 9 / 24, Mists 26 / 2, Wrath 3 / 0, Era and Anniversary 3 / 6.
  - `DoesItemExistByID` is true for each ID above 0.
- INFERRED (answer 129: a name index of runtime item objects, then a toy index; not strictly the
  current possessions): a name finds an item that the player has, then a toy. ASCII case is ignored
  and the first match wins.
- INFERRED: the search order is bags, equipment, bank, and only collected toys count. Retail `#showtooltip <item name>` uses this search.
- INFERRED: `IsItemDataCached` and `IsItemDataCachedByID` are true only for an ID with an `ItemSparse` row.
- INFERRED: `RequestLoadItemDataByID` reports false for an `Item`-only ID.
- A required quest item has a name but no ID in the supplied quest data. `missing_required_item_id` finds its ID in the detailed rows.

## Default data

- `crates/sim-base/src/lua_api/state_defaults/client_items.rs` holds one list per client: worn equipment, bags, toys, heirlooms, auction rows and the mail gift. Each ID must have a row on its client. The lists are:
  - Retail and PTR: the Retail items.
  - Era, Anniversary, Wrath, Mists: the Judgement set with items of the same raids. Forever: the level-20 outfit of its scenario.
  - Retail, PTR and Forever: each class has its own items (`class_outfits.rs`), and on Retail and PTR each specialization its own weapons. They have the item level of the Paladin's items. They follow a change of the class or specialization, from the command line, the options or `A_Admin`, with `PLAYER_EQUIPMENT_CHANGED` for each slot (INFERRED). An item that the user changed stays; with one changed weapon, all weapons stay. The other clients keep the items of the Paladin for each class.
  - Era, Anniversary, Wrath and Forever have no toys. Mists has the seven Retail toys that have a row. Mists has seven heirlooms, the originals of Retail rows. Era, Anniversary, Wrath and Forever have none.
- Blacksmithing recipes of `C_TradeSkillUI`: each listed recipe has reagents, and its items have a row on the client.
  - Forever, Era, Anniversary, Wrath and Mists list the recipes that the character knows in `data/blizzard/professions/<client>.tsv` ([classic-professions.md](classic-professions.md)).
  - Retail and PTR list 34 recipes in `data/blizzard/professions/{retail,ptr}.tsv`. `tools/gen_mainline_recipes.py` selects the spells; name, category, ranks, output item, quantity and reagents come from the DB2 tables of the client. Provenance is beside the tables. The item level of a recipe is that of its output item.
  - VERIFIED: categories (`GetCategories`, `GetCategoryInfo`) are the `TradeSkillCategory` rows of the listed Blacksmithing recipes and their parents. `GetCategories` returns one value for each primary category, by `uiOrder`, then by name. A root has no `parentCategoryID`; in a supplied table an old value stays. Era, Anniversary and Wrath have no such table: their recipes have category 0 and `GetCategories` returns nothing.
  - `relativeDifficulty` uses the rank in the line of the recipe and `TrivialSkillLineRankLow`/`High`. VERIFIED on Retail (clean-room answer 150), INFERRED on the other clients: yellow from the low rank, green from half way (rounded down), grey from the high rank; a low rank of 0 counts as the high rank minus 25, at least 0; `maxTrivialLevel` is the high rank.
  - VERIFIED on Retail, INFERRED on Forever: `numSkillUps` is the table value for Optimal, and at most 1 for the other difficulties; `canSkillUp` is true if the rank in the line of the recipe is above 0 and below its maximum. Neither depends on whether the recipe is learned.
  - The line of a recipe: `SkillupSkillLineID` if it is not zero, else the line of the ability, else the active line. VERIFIED on Retail (clean-room answer 150, item 4). Each listed recipe has one of the first two.
  - VERIFIED (clean-room answers 150 and 159): a category with bit 1 of `TradeSkillCategory.Flags` has `hasProgressBar` and the rank of its `SkillLineID` in `GetCategoryInfo`. A category without the bit has `hasProgressBar` false and no rank values. `skillLineStartingRank` is not part of the other values; its value 0 is simulator state.
  - VERIFIED: Mists 5.5.4 registers only four functions in `C_TradeSkillUI` (`GetItemReagentQualityInfo`, `GetTradeSkillDisplayName`, `GetTradeSkillTexture`, `IsGuildTradeSkillsEnabled`). The recipe and category functions of the simulator on Mists are not native; the registration gate removes them later.
  - The reagents are those of `SpellReagents`, then the basic slots of `ModifiedCraftingSpellSlot`. INFERRED: this order. A slot or output with quality tiers gives the lowest tier.
- Skill lines and ranks of `C_TradeSkillUI`:
  - One state gives the rank of each skill line to the profession window, `GetProfessionInfo`, `C_TradeSkillUI`, `C_SkillInfo`, the recipe difficulty and the Classic windows.
  - VERIFIED: Blacksmithing and Mining have 12 lines for expansions on Retail and PTR, and one on Forever (2938 and 2946). The other clients have only the lines 164 and 186.
  - The start ranks and maxima are simulator state: the client tables of the simulator have no source for them. Blacksmithing on Retail and PTR: Classic 300/300, Outland to Pandaria 75/75, Draenor 60/100, Legion 45/100, Kul Tiran 100/175, Shadowlands 50/100, Dragon Isles 90/100, Khaz Algar 60/100, Midnight 80/100. Mining is the same, but Midnight is 90/100. Forever: 80/100 and 90/100. Classic clients: 80/150, Mining 90/150.
  - VERIFIED on Retail and Forever (answer 159, A.1): `GetProfessionInfo` gives the ranks and, as last value, the name of the first line with a rank above 0; the seventh value stays the profession. INFERRED: the native order of the lines is newest first (`ParentTierIndex` descending).
  - VERIFIED on Retail and Forever (answer 159, A.2): the candidates for an opened profession have a `ParentTierIndex` above 0 and satisfy [the candidate rule](tracked-recipe-open.md) (answer 233). The saved selection of the profession wins if it is a candidate, else the highest index. To open the active profession again changes nothing. Retail and PTR thus open the newest line. INFERRED (modeled data): Forever has no candidate, so its child is 0.
  - VERIFIED on Retail and Forever (answer 165), INFERRED on PTR: `GetAllProfessionTradeSkillLines` lists each `SkillLine` record of category 11: professions and lines for expansions, learned or not. VERIFIED: the Retail base table has 157 (build 12.1.5.70688 and our 12.1.5.70783), without 2938. The Forever table 1.60.1.70707 of the simulator has 20. INFERRED: the record order. The other clients list the learned professions. `GetTradeSkillDisplayName` names each listed line. Data: `data/blizzard/skill_lines/`, `tools/gen_profession_skill_lines.py`.
  - INFERRED: `GetChildProfessionInfos` lists the lines of the selected profession, newest first; Forever omits a line with rank 0 (VERIFIED, answer 233). A client without such lines lists its learned professions.
  - VERIFIED on Retail and Forever (answer 159, A.3): `GetProfessionInfoByRecipeID` and `GetTradeSkillLineForRecipe` are the line of the recipe. INFERRED: the list link has the profession ID and the rank of the selected line.
  - VERIFIED on Retail and Forever (answer 159, A.4): the selected line does not filter `GetCategories`. INFERRED: it lists the roots of the profession with a recipe. A profession contains the recipes of all its lines.
  - VERIFIED on Retail (answer 166), INFERRED on the other clients: `GetCategories` also lists flagged categories, with or without a parent. The profession and each of its lines with a rank give their first `TradeSkillCategory` row if bit 1 of its `Flags` is set. If the bit is not set, the line gives nothing. INFERRED: the first row is the one with the lowest ID. In the Retail and PTR tables each expansion line of Blacksmithing and Mining has one row, with the bit; the first rows of 164 and 186 do not have it. The native client first removes lines by their `SkillLineAbility` records; the simulator does not, so its list can have more categories than the native one.
- `CLIENT_ITEMS` alone is checked at the start. An ID from a saved state or from the host can have no row: the item then has no values.

Tests: `crates/sim-base/src/lua_api/state_defaults/client_items_tests.rs`, `tests/professions_api.rs`, `tests/test_crafting.rs`, `tests/client_item_tables.rs`, `tests/c_item_probes.rs`, `tests/c_item_api/c_item.rs`, `tests/item_info_names.rs`.

## Known gaps

- The tables have no flags or stats.
- Set names come from Retail data; set IDs come from the table.
- `C_TradeSkillUI` does not list trainer recipes. Enchanting recipes have a category ID without a category row.
- `C_TradeSkillUI.CraftRecipe` does not raise a rank. The Classic windows raise it.
- The specialization reminders take the ranks of the lines for expansions from their own supplied state.
- The names of the Kul Tiran lines do not change for a Horde character.
- UNKNOWN: which flagged categories the native `GetCategories` lists for a character (the lines that stay, the row order); the native comparison of names; the native order of `GetAllProfessionTradeSkillLines`; whether a server hotfix adds lines to it.
- `C_TradeSkillUI` has no optional reagent slots, no other quality tiers of a reagent and no recraft data.
- No Blacksmithing recipe of Retail and PTR has reagents and no output item, so the list does not show such a recipe.
- The customer order list has only the recipes of `crafting-customer-catalog.tsv`, not the Khaz Algar recipes 450216 to 450291.
- Forever has no recipe with crafting order data, so the customer order list is empty.
- Some class and subclass names of Wrath and Forever are Retail names, for example "Tradeskill".
