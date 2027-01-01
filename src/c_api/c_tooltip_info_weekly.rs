use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_item_context;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::runtime_error;
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;
use sim_items::c_api::c_tooltip_info_weekly::API_NAME;
pub(crate) use sim_items::c_api::c_tooltip_info_weekly::item_hyperlink;
use sim_items::c_api::c_tooltip_info_weekly::parse_lossless_key;
pub(crate) use sim_items::c_api::c_tooltip_info_weekly::register_admin;
use sim_items::c_api::c_tooltip_info_weekly::reward_entry;

pub(crate) fn register(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetWeeklyReward", get_weekly_reward)
}

fn get_weekly_reward(state: &mut LuaState) -> LuaResult<u32> {
    let value = unwrap_secret(state, stack_val(state, 1))?;
    let key = parse_lossless_key(state, value, API_NAME)?;
    let Some(entry) = reward_entry(state, key)? else {
        // EMULATED: WM82 leaves native miss arity UNKNOWN; matches the shared policy.
        return Ok(0);
    };
    let descriptor = entry.descriptor;
    let player_level = {
        let model = borrow_state(state)?;
        let player = &model.player;
        if player.effective_level != 0 {
            player.effective_level
        } else {
            player.level
        }
    };
    let item = descriptor
        .resolve(&*borrow_state(state)?, player_level)
        .map_err(|error| runtime_error(format!("{API_NAME}: {error}")))?;
    let tooltip = tooltip_for_item_context(state, descriptor.item_id, item.as_ref());
    state.push(tooltip);
    Ok(1)
}
