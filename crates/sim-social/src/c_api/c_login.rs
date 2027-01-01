use crate::c_api::c_district_utils;
use crate::c_api::ensure_namespace;
#[cfg(feature = "client-ptr")]
use crate::client_profile::ACTIVE;
#[cfg(feature = "client-ptr")]
use crate::client_profile::ClientProfile;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_table, table_set, table_set_static,
};
use crate::lua_api::state::SimState;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
pub(crate) use sim_base::c_api::c_login::LAST_CHARACTER_GUID;
use sim_base::c_api::c_login::LIST_STEP;
pub use sim_base::c_api::c_login::LoginState;
pub(crate) use sim_base::c_api::c_login::is_connected_to_wow;
pub mod character_roster;
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod classic_cached_credentials;
pub mod realm_list;
pub mod retail_lifecycle;
#[cfg(not(feature = "client-wrath"))]
pub mod submission;
#[cfg(feature = "client-wowforever")]
pub mod subregions;

#[cfg(feature = "client-wowforever")]
pub fn register_realms_button(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_RealmList")?;
    table_set_rust_fn_static(
        state,
        ns,
        "ShouldShowRealmsAsCheatButton",
        query_realms_button,
    )
}

#[cfg(feature = "client-wowforever")]
fn query_realms_button(state: &mut LuaState) -> LuaResult<u32> {
    let visible = borrow_state(state)?.glue_login.realms_cheat_button_visible;
    state.push(Val::Bool(visible));
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
pub fn register_realms_button_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetRealmsCheatButtonVisible", supply_realms_button)
}

#[cfg(feature = "client-wowforever")]
fn supply_realms_button(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let visible = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .glue_login
        .realms_cheat_button_visible = visible;
    Ok(0)
}

// Narrow, individually approved inferred producers. Preserve the existing order.
#[cfg(feature = "client-ptr")]
pub fn register_ptr_glue_producers(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE != ClientProfile::Ptr {
        return Ok(());
    }
    crate::lua_api::globals::real::glue_connection::register(state)?;
    crate::lua_api::globals::real::glue_character_season::register(state)?;
    crate::lua_api::globals::real::glue_select_character::register(state)?;
    crate::lua_api::globals::real::glue_background::register_background_only(state)?;
    crate::lua_api::globals::real::glue_background::register_model_ffx_only(state)
}

pub fn update_selected_super_district_registration(
    state: &mut LuaState,
    is_glue: bool,
) -> LuaResult<()> {
    let namespace = match LuaApiMut::get_global_val(state, "C_Login") {
        Val::Table(namespace) => namespace,
        _ if is_glue => ensure_namespace(state, "C_Login")?,
        _ => return Ok(()),
    };

    if is_glue {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetSelectedSuperDistrictID",
            get_selected_super_district_id,
        )?;
        LuaApiMut::register_function(state, "SelectSuperDistrict", select_super_district)
    } else {
        table_set_static(
            state,
            Val::Table(namespace),
            "GetSelectedSuperDistrictID",
            Val::Nil,
        );
        LuaApiMut::set_global_val(state, "SelectSuperDistrict", Val::Nil)
    }
}

fn get_selected_super_district_id(state: &mut LuaState) -> LuaResult<u32> {
    let selected_id = borrow_state(state)?.selected_super_district_id;
    state.push(Val::Num(f64::from(selected_id)));
    Ok(1)
}

fn select_super_district(state: &mut LuaState) -> LuaResult<u32> {
    let super_district_id = c_district_utils::read_super_district_id(
        state,
        "SelectSuperDistrict",
        "Usage: SelectSuperDistrict(superDistrictID)",
    )?;
    let is_available = borrow_state(state)?
        .super_district_info_by_id
        .contains_key(&super_district_id);
    if is_available {
        borrow_state_mut(state)?.selected_super_district_id = super_district_id;
    }
    Ok(0)
}

pub fn c_login_is_login_ready(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

pub fn push_wow_forever_login_state(
    state: &mut LuaState,
    (aurora, connected, connection, realms): (i32, bool, i32, bool),
) -> LuaResult<u32> {
    let has_selected_preset = {
        let sim = borrow_state(state)?;
        crate::c_api::experience_preset::has_selected(&sim.cvars)?
    };
    let result = create_table(state);
    for (key, value) in [
        ("auroraState", Val::Num(f64::from(aurora))),
        ("connectedToWoW", Val::Bool(connected)),
        ("wowConnectionState", Val::Num(f64::from(connection))),
        ("hasRealmList", Val::Bool(realms)),
        // User-approved, not native evidence; native login policy is not modeled.
        ("waitingForRealmList", Val::Bool(false)),
        ("superDistrictChoicePending", Val::Bool(false)),
        ("keepingCharacterListOnRealmJoin", Val::Bool(false)),
        ("waitingForRuleSets", Val::Bool(false)),
        (
            "hasSelectedExperiencePreset",
            Val::Bool(has_selected_preset),
        ),
    ] {
        table_set(state, result, key, value);
    }
    state.push(result);
    Ok(1)
}

pub fn push_standard_login_state(
    state: &mut LuaState,
    (aurora, connected, connection, realms): (i32, bool, i32, bool),
) -> LuaResult<u32> {
    state.push(Val::Num(f64::from(aurora)));
    state.push(Val::Bool(connected));
    state.push(Val::Num(f64::from(connection)));
    state.push(Val::Bool(realms));
    state.push(Val::Bool(false));
    Ok(5)
}

pub fn advance_login_connecting(login: &mut LoginState) {
    login.aurora_state = 4;
    login.pending_step = 2;
}

pub fn advance_login_connected(login: &mut LoginState) {
    login.aurora_state = 1;
    login.connected_to_wow = true;
    login.await_character_list();
}

pub fn process_character_list(sim: &mut SimState) {
    let characters = character_roster::slots_for_sim(sim);
    let login = &mut sim.glue_login;
    login.received_connection_info = login.connection_info;
    login.selected_character_index = -1;
    login.resolved_saved_character_index =
        character_roster::resolve_saved_candidate(&characters, login.saved_character_index);
    login.pending_step = 0;
}
