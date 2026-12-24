# Client item tables

Each client reads the `Item` and `ItemSparse` rows of its own build. Era and Anniversary are the same product and build (1.15.9), so they read one table.

## Data

- `tools/gen_item_catalog.py` writes `crates/sim-data-profile/data/items_<client>.bin` from wago.tools exports. Provenance is beside the tables.
- The format is in `crates/sim-data-profile/src/item_table.rs`. The program contains only the table of the active client.
- A full row has both DB2 rows: name, quality, levels, price, stack size, binding, expansion, icon, inventory type, class and subclass. An `Item`-only row has class, subclass, inventory type and icon.
- The table decides which items exist and wins for each field that it has, on every client. Example: item 25 has level 1 on Retail and level 2 on Era.
- The detailed rows (`crates/sim-data/data/items.rs`, `src/items.rs`) give only flags, stats, artifact, sockets and gem properties. A detailed row without a table row does not exist on that client. Example: 211993 on Era.
- An item that the host supplied (`SimState.item_overrides`) wins over both. `ItemOverrides::item_info` is the one lookup; `SimState::item_info` and all readers use it (item queries, tooltips, auctions, mail, merchants, sockets, character stats). Without a class of its own, the item keeps the listed class. A supplied row stays in memory.
- `items::get_item` gives the listed row only. The default data and `missing_required_item_id` use it.
- `items::get_item` returns `'static` rows. It makes one allocation per item ID that was read and keeps it, so the number of items limits the memory.

## Behavior

- Class and subclass come from the `Item` row, not from the inventory type. Item 159 is a Consumable.
- VERIFIED on Retail and Mists (clean room answer 129), INFERRED elsewhere:
  - An `Item`-only ID gives no values from `GetItemInfo` and seven values from `GetItemInfoInstant`.
  - An ID without rows gives no values from both.
  - `DoesItemExistByID` is true for each ID above 0.
  - A name finds an item that the player has, then a toy. ASCII case is ignored and the first match wins.
- INFERRED: the search order is bags, equipment, bank, and only collected toys count. Retail `#showtooltip <item name>` uses this search.
- INFERRED: `IsItemDataCached` and `IsItemDataCachedByID` are true only for an ID with an `ItemSparse` row.
- INFERRED: `RequestLoadItemDataByID` reports false for an `Item`-only ID.
- A required quest item has a name but no ID in the supplied quest data. `missing_required_item_id` finds its ID in the detailed rows.

## Default data

- `src/lua_api/state_defaults/client_items.rs` holds one list per client: worn equipment, bags, toys, heirlooms, auction rows and the mail gift. Each ID must have a row on its client. The lists are:
  - Retail and PTR: the Retail items.
  - Era, Anniversary, Wrath, Mists: the Judgement set with items of the same raids. Forever: the level-20 outfit of its scenario.
  - Era, Anniversary, Wrath and Forever have no toys. Mists has the seven Retail toys that have a row. Mists has seven heirlooms, the originals of Retail rows. Era, Anniversary, Wrath and Forever have none.
- Blacksmithing recipes of `C_TradeSkillUI`: each listed recipe has reagents, and its items have a row on the client.
  - Forever, Era, Anniversary, Wrath and Mists list the recipes that the character knows in `data/professions/<client>.tsv` ([classic-professions.md](classic-professions.md)).
  - Retail and PTR have their own list. The ten recipes 100001 to 100010 are invented: their IDs are not recipes in `SpellName` of 12.1.5.70783. Three of them (100006, 100009, 100010) have no output item.
- `CLIENT_ITEMS` alone is checked at the start. An ID from a saved state or from the host can have no row: the item then has no values.

Tests: `src/lua_api/state_defaults/client_items_tests.rs`, `tests/professions_api.rs`, `tests/test_crafting.rs`, `tests/client_item_tables.rs`, `tests/c_item_probes.rs`, `tests/c_item_api/c_item.rs`, `tests/item_info_names.rs`.

## Known gaps

- The item effects of Era and Anniversary are of build 1.15.9.70003; their item table is of 1.15.9.70576.
- The tables have no flags, stats or sockets.
- Set names come from Retail data; set IDs come from the table.
- `C_TradeSkillUI` does not list trainer recipes, puts all recipes of Forever and Classic in one category and gives each recipe the difficulty 1.
- Forever has no recipe with crafting order data, so the customer order list is empty.
- Some class and subclass names of Wrath and Forever are Retail names, for example "Tradeskill".
