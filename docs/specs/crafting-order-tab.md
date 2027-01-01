# Crafting orders tab of the profession window

The stock window shows its orders tab if `C_CraftingOrders.ShouldShowCraftingOrderTab()` is true (`Blizzard_ProfessionsFrame.lua:284`).

## What it must do

- [x] `SkillLineHasOrders(skillLineID)` is true for the 96 lines for expansions of Blacksmithing, Leatherworking, Alchemy, Tailoring, Engineering, Enchanting, Jewelcrafting and Inscription, and false for other lines and for the professions themselves. It does not read the character. A bad argument raises an error. VERIFIED on Retail (answer 656, Q10), INFERRED on PTR.
- [x] `ShouldShowCraftingOrderTab()` is true if the open profession has a rank and a learned line with orders. VERIFIED, as above. Without an open profession it is false (INFERRED).
- [x] The tab is disabled away from the crafting table of the profession.
- [x] Forever has no crafting orders ([lifecycle](crafting-order-lifecycle.md)): both are false.

## Implementation inventory

- `crates/sim-items/src/c_api/crafting_order_lines.rs` — the two queries.
- `src/lua_api/globals/profession_data/skill_lines.rs` — the lines.

## Tests asserting this spec

- `tests/professions_api.rs::stock_profession_window_has_an_orders_tab_for_blacksmithing_but_not_for_mining`
