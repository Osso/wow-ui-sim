//! `C_RecruitAFriend` probe surface with disabled-by-default RAF data.

use super::ensure_namespace;
use crate::c_api::c_recruit_a_friend::{get_raf_info, get_summon_friend_cooldown};
use crate::lua_api::methods::{create_table, table_set};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register_recruit_a_friend_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_RecruitAFriend")?;
    table_set_rust_fn_static(state, ns, "GetRAFInfo", get_raf_info)?;
    table_set_rust_fn_static(state, ns, "GetRAFSystemInfo", get_raf_system_info)?;
    table_set_rust_fn_static(state, ns, "GetRecruitInfo", get_recruit_info)?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetSummonFriendCooldown",
        get_summon_friend_cooldown,
    )?;
    register_profile_queries(state, ns)?;
    crate::c_api::c_recruit_a_friend::register_activity_service(state, ns)?;
    table_set_rust_fn_static(state, ns, "IsRecruitingEnabled", is_recruiting_enabled)?;
    table_set_rust_fn_static(state, ns, "CanSummonFriend", can_summon_friend)?;
    table_set_rust_fn_static(state, ns, "SummonFriend", summon_friend)?;
    Ok(())
}

fn register_profile_queries(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    #[cfg(not(feature = "retail-12-1-0"))]
    table_set_rust_fn_static(state, ns, "IsEnabled", is_enabled)?;
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        ns,
        "IsSystemEnabled",
        crate::c_api::c_recruit_a_friend::is_system_enabled,
    )?;
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        ns,
        "IsSystemSupported",
        crate::c_api::c_recruit_a_friend::is_system_supported,
    )?;
    register_linked_query(state, ns)?;
    Ok(())
}

fn register_linked_query(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(
            state,
            ns,
            "IsRecruitAFriendLinked",
            crate::c_api::c_recruit_a_friend::is_recruit_a_friend_linked,
        )?;
    }
    Ok(())
}

fn get_raf_system_info(state: &mut LuaState) -> LuaResult<u32> {
    let info = create_table(state);
    table_set(state, info, "maxRecruits", Val::Num(0.0));
    table_set(state, info, "maxRecruitMonths", Val::Num(0.0));
    table_set(state, info, "maxRecruitmentUses", Val::Num(0.0));
    table_set(state, info, "daysInCycle", Val::Num(0.0));
    state.push(info);
    Ok(1)
}

#[cfg(not(feature = "retail-12-1-0"))]
fn is_enabled(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn is_recruiting_enabled(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn get_recruit_info(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    state.push(Val::Nil);
    Ok(2)
}

fn can_summon_friend(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    state.push(Val::Nil);
    Ok(2)
}

fn summon_friend(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}
