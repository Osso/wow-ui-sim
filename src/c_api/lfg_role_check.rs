//! INFERRED R88h128: role-check description inputs are distinct from queue
//! category/slot state (`Blizzard_GroupFinder/Mainline/LFDFrame.lua:814–854`).
use super::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::{LuaResult, Val, vm::state::LuaState};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        return Ok(());
    }
    if ACTIVE == ClientProfile::Retail {
        let list = ensure_namespace(state, "C_LFGList")?;
        table_set_rust_fn_static(state, list, "GetRoleCheckInfo", role_check_info)?;
    }
    let info = ensure_namespace(state, "C_LFGInfo")?;
    // LFGInfoDocumentation.lua:185–192.
    table_set_rust_fn_static(
        state,
        info,
        "GetRoleCheckDifficultyDetails",
        difficulty_details,
    )
}

fn role_check_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?
        .lfg_role_check
        .as_ref()
        .and_then(|check| check.activity_id);
    state.push(Val::Bool(id.is_some()));
    state.push(id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(2)
}

fn difficulty_details(state: &mut LuaState) -> LuaResult<u32> {
    let (level, reduced) = borrow_state(state)?
        .lfg_role_check
        .as_ref()
        .map(|check| (check.max_level, check.is_level_reduced))
        .unwrap_or_default();
    state.push(level.map_or(Val::Nil, |level| Val::Num(f64::from(level))));
    state.push(Val::Bool(reduced));
    Ok(2)
}
