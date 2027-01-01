//! Which skill lines have crafting orders: `C_CraftingOrders.SkillLineHasOrders` and
//! `ShouldShowCraftingOrderTab`. See `docs/specs/crafting-order-tab.md`.

use crate::lua_api::globals::profession_data::skill_lines::{
    find_line, has_crafting_orders, learned_line_ids,
};
use crate::lua_api::globals::real::stdlib_arguments::usage_integer;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn skill_line_has_orders(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_CraftingOrders.SkillLineHasOrders(skillLineID)";
    let has_orders = has_crafting_orders(usage_integer(state, usage)?);
    state.push(Val::Bool(has_orders));
    Ok(1)
}

/// The open profession has a learned line with orders.
pub(crate) fn should_show_tab(state: &mut LuaState) -> LuaResult<u32> {
    let shows = {
        let crafting = &borrow_state(state)?.crafting;
        let open = crafting.listed_profession_id().and_then(find_line);
        open.is_some_and(|line| {
            let lines = learned_line_ids(crafting, line.base);
            lines.into_iter().any(has_crafting_orders)
        })
    };
    state.push(Val::Bool(shows));
    Ok(1)
}
