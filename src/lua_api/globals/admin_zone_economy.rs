use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::frame_id_from_stack;
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_quests::lua_api::globals::admin_zone_economy::frame_center;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_alt_key_down;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_bind_location;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_control_key_down;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_game_time;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_guild_emblem;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_guild_ranks;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_guild_roster;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_in_instance;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_instance_info;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_item_level;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_meta_key_down;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_money;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_mouse_position;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_net_stats;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_player_map;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_shift_key_down;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_store_frame_shown;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_sub_zone;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_timerunning_season_id;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_zone;
pub(super) use sim_quests::lua_api::globals::admin_zone_economy::set_zone_pvp;

/// `A_Admin.SetMouseOverFrame(frame)` moves the simulated cursor to the
/// frame's resolved screen-space center and marks that frame as hovered.
/// Passing nil clears both mouse-over fields.
pub(super) fn set_mouse_over_frame(state: &mut LuaState) -> LuaResult<u32> {
    let target = if matches!(stack_val(state, 1), Val::Nil) {
        None
    } else {
        Some(frame_id_from_stack(state, 1)?)
    };
    let (old_hovered, new_hovered) = {
        let mut st = borrow_state_mut(state)?;
        let old_hovered = st.hovered_frame;
        let position = target.and_then(|id| frame_center(&mut st, id));
        st.hovered_frame = target.filter(|_| position.is_some());
        st.set_mouse_position(position);
        (old_hovered, st.hovered_frame)
    };
    if old_hovered != new_hovered {
        for id in [old_hovered, new_hovered].into_iter().flatten() {
            crate::lua_api::frame::methods::button_anchor_hierarchy::refresh_button_font(
                state, id,
            )?;
        }
    }
    crate::lua_api::mouseover::scan(state)?;
    Ok(0)
}
