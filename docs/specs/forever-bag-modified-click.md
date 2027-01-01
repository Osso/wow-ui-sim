# Forever bag modified clicks

VERIFIED declaration: Forever `ContainerDocumentation.lua:534–547`; consumer `Mainline/ContainerFrame.lua:1781–1812`, `ItemButtonTemplate.lua:372–406`. `TradeSkillUIDocumentation.lua:858–870` declares the gear query.

## What it must do

- [ ] INFERRED: during a click callback the binding's mouse-button component must match that callback, including on release; every modifier component must match. Queries outside clicks retain the existing modifier-only state convention.
- [x] Shift-left on a stack without an active chat window opens the original split dialog; an active chat window consumes the link first.
- [x] Shift-right can query socket eligibility; a nonsocketed, non-profession stack proceeds to the split action.
- [x] INFERRED: the gear query returns the skill line from the item’s named profession subclass and the Profession catalog, or nil for other items.

## Implementation inventory

- `crates/sim-items/src/c_api/c_trade_skill_profession_info.rs`: class/subclass projection into supplied catalog.
- `crates/sim-items/src/c_api/container_socketing.rs`: existing owned-item socket selection.
- `src/lua_api/globals/real/modifier_keys.rs`: binding match and callback button-number context.
- `src/lua_api/frame/methods/button_anchor_hierarchy/buttons.rs`, `src/lua_api/env_events.rs`: scripted and host click dispatch.

## Tests asserting this spec

- `tests/forever_visible_ui_13.rs`: `original_bag_modified_click_splits_or_links_stack`.

## Out of scope

- UNKNOWN: native precedence for additional mouse-button combinations and non-click queries.
