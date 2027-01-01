use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_input::TargetInfo;
use sim_social::lua_api::globals::admin_party_target_helpers::SelectedOwner;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::clear_focus;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::kill_party_member;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::res_party_member;
use sim_social::lua_api::globals::admin_party_target_helpers::selected_owner;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::set_focus;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::set_focus_health;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::set_focus_type;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::set_party_leader;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::set_party_member;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::set_party_member_connected;
#[cfg(feature = "retail-12-1-5")]
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::set_party_member_faction;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::set_party_member_health;
#[cfg(feature = "retail-12-1-5")]
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::set_party_member_pvp;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::set_party_size;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::set_rot_damage;
use sim_social::lua_api::globals::admin_party_target_helpers::set_selected_unit;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::set_target_health;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::set_target_interactable;
pub(super) use sim_social::lua_api::globals::admin_party_target_helpers::set_target_type;
use sim_social::lua_api::globals::admin_party_target_helpers::update_member_power;
use sim_social::lua_api::globals::admin_party_target_helpers::update_selected_unit_power;

// ── Targeting ────────────────────────────────────────────────────────────────

pub(super) fn set_target(state: &mut LuaState) -> LuaResult<u32> {
    set_selected_unit(state, "target", |st, unit| {
        super::targeting_verbs::replace_target(st, Some(unit));
    })?;
    super::state_backed_queries::dispatch_event_now(state, "PLAYER_TARGET_CHANGED", &[])?;
    Ok(0)
}

pub(super) fn clear_target(state: &mut LuaState) -> LuaResult<u32> {
    super::targeting_verbs::replace_target(&mut *borrow_state_mut(state)?, None);
    super::state_backed_queries::dispatch_event_now(state, "PLAYER_TARGET_CHANGED", &[])?;
    Ok(0)
}

pub(super) fn set_target_power(state: &mut LuaState) -> LuaResult<u32> {
    set_selected_unit_power(state, "target", |st| st.current_target.as_mut())
}

pub(super) fn set_focus_power(state: &mut LuaState) -> LuaResult<u32> {
    set_selected_unit_power(state, "focus", |st| st.current_focus.as_mut())
}

fn set_selected_unit_power(
    state: &mut LuaState,
    token: &str,
    select_unit: impl for<'a> FnOnce(&'a mut SimState) -> Option<&'a mut TargetInfo>,
) -> LuaResult<u32> {
    let change = match selected_owner(state, token)? {
        SelectedOwner::Player => return super::admin::set_player_power(state),
        SelectedOwner::Member(index) => Some(update_member_power(state, index)?),
        SelectedOwner::Other => update_selected_unit_power(state, select_unit)?,
    };
    if let Some((power_type, max_changed)) = change {
        super::admin::dispatch_power_events(state, token, power_type, max_changed)?;
    }
    Ok(0)
}
