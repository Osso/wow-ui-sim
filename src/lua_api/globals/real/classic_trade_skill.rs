//! Trade skill globals of the `TradeSkillFrame` of the Classic clients.

use super::classic_crafting;
use super::classic_profession_values::Global;
use super::classic_profession_values::int_arg;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_items::lua_api::globals::real::classic_trade_skill::DETAILS;
#[cfg(feature = "client-mists")]
use sim_items::lua_api::globals::real::classic_trade_skill::FILTER_MENU;
#[cfg(not(feature = "client-mists"))]
use sim_items::lua_api::globals::real::classic_trade_skill::FILTER_MENU;
#[cfg(any(feature = "client-wrath", feature = "client-mists"))]
use sim_items::lua_api::globals::real::classic_trade_skill::LINKS;
#[cfg(not(any(feature = "client-wrath", feature = "client-mists")))]
use sim_items::lua_api::globals::real::classic_trade_skill::LINKS;
use sim_items::lua_api::globals::real::classic_trade_skill::QUERIES;
use sim_items::lua_api::globals::real::classic_trade_skill::close_trade_skill;
use sim_items::lua_api::globals::real::classic_trade_skill::collapse_header;
use sim_items::lua_api::globals::real::classic_trade_skill::expand_header;
use sim_items::lua_api::globals::real::classic_trade_skill::recipe_argument;
use sim_items::lua_api::globals::real::classic_trade_skill::select_trade_skill;

const ACTIONS: &[Global] = &[
    ("SelectTradeSkill", select_trade_skill),
    ("DoTradeSkill", do_trade_skill),
    ("CloseTradeSkill", close_trade_skill),
    ("CollapseTradeSkillSubClass", collapse_header),
    ("ExpandTradeSkillSubClass", expand_header),
];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let groups = [
        QUERIES,
        ACTIONS,
        super::classic_trade_skill_filters::GLOBALS,
        DETAILS,
        LINKS,
        FILTER_MENU,
    ];
    for (name, function) in groups.into_iter().flatten() {
        table_set_rust_fn_static(state, state.global, name, *function)?;
    }
    Ok(())
}

fn do_trade_skill(state: &mut LuaState) -> LuaResult<u32> {
    let count = match int_arg(state, 2) {
        0 => 1,
        count => count.max(0) as u32,
    };
    if let Some(recipe) = recipe_argument(state)? {
        classic_crafting::craft_trade_skill(state, recipe, count)?;
    }
    Ok(0)
}
