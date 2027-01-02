//! `C_Login` connection state and selected-superdistrict helpers.

use crate::c_api::c_character_creation::classic_glue::LIST_EVENT;
use crate::c_api::ensure_namespace;
use crate::c_api::permanent_shims;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::WowLuaEnv;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::table_set_rust_fn_static;
use crate::screen::ScreenKind;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
pub use sim_base::c_api::c_login::ConnectionInfo;
use sim_base::c_api::c_login::LIST_STEP;
pub use sim_base::c_api::c_login::LoginState;
pub use sim_base::c_api::c_login::LogonQueue;
use sim_base::c_api::c_login::get_login_state_values;
use sim_social::c_api::c_login::advance_login_connected;
use sim_social::c_api::c_login::advance_login_connecting;
use sim_social::c_api::c_login::c_login_is_login_ready;
use sim_social::c_api::c_login::process_character_list;
use sim_social::c_api::c_login::push_standard_login_state;
use sim_social::c_api::c_login::push_wow_forever_login_state;
#[cfg(feature = "client-ptr")]
use sim_social::c_api::c_login::register_ptr_glue_producers;
#[cfg(feature = "client-wowforever")]
use sim_social::c_api::c_login::register_realms_button;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_social::c_api::c_login::register_realms_button_admin;
use sim_social::c_api::c_login::update_selected_super_district_registration;

pub mod backgrounds;
pub mod character_roster;
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
mod classic_cached_credentials;
#[cfg(feature = "client-ptr")]
pub mod ptr_state;
mod realm_list;
pub(crate) mod retail_lifecycle;
#[cfg(not(feature = "client-wrath"))]
mod submission;
#[cfg(feature = "client-wowforever")]
pub(crate) mod subregions;

pub fn register_c_login(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_Login")?;
    table_set_rust_fn_static(state, ns, "IsLoginReady", c_login_is_login_ready)?;
    table_set_rust_fn_static(state, ns, "GetState", c_login_get_state)?;
    #[cfg(not(feature = "client-wrath"))]
    submission::register(state, ns)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    {
        crate::lua_api::globals::real::glue_connection::register(state)?;
        crate::lua_api::globals::real::glue_selection::register(state)?;
    }
    #[cfg(feature = "client-ptr")]
    register_ptr_glue_producers(state)?;
    #[cfg(feature = "client-wowforever")]
    subregions::register(state, ns)?;
    #[cfg(feature = "client-wowforever")]
    register_realms_button(state)?;
    permanent_shims::c_login::register_c_login_defaults(state, ns)?;
    Ok(())
}

/// Globals the Classic character-select screen calls, with the Retail-shared
/// disconnect and list retrieval.
fn register_classic_character_select(env: &WowLuaEnv, is_glue: bool) {
    if !ACTIVE.has_classic_glue() {
        return;
    }
    let mut lua = env.lua.borrow_mut();
    let state = lua.state_mut();
    retail_lifecycle::update_screen_registration(state, is_glue)
        .and_then(|()| {
            use crate::lua_api::globals::real::classic_character_select as classic;
            classic::update_registration(state, is_glue)
        })
        .and_then(|()| realm_list::update_registration(state, is_glue))
        .expect("register Classic Glue character-select and realm-list APIs");
}

/// Update screen-scoped C_Login members.
pub(crate) fn update_screen_registration(env: &WowLuaEnv, screen: ScreenKind) {
    if ACTIVE != ClientProfile::Wrath {
        crate::lua_api::globals::real::glue_vas_lock::update_registration(
            env.lua.borrow_mut().state_mut(),
            screen.is_glue(),
        )
        .expect("register Glue-only IsCharacterVASLocked");
    }
    register_classic_character_select(env, screen.is_glue());
    #[cfg(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    if matches!(
        ACTIVE,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
    ) {
        let mut lua = env.lua.borrow_mut();
        classic_cached_credentials::update_registration(lua.state_mut(), screen.is_glue())
            .expect("register Classic Glue C_Login.GetCachedCredentials");
        return;
    }
    if ACTIVE.uses_retail_model() {
        let mut lua = env.lua.borrow_mut();
        retail_lifecycle::update_screen_registration(lua.state_mut(), screen.is_glue())
            .expect("register Retail Glue login lifecycle APIs");
        return;
    }
    if !matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        return;
    }

    let mut lua = env.lua.borrow_mut();
    let state = lua.state_mut();
    update_selected_super_district_registration(state, screen.is_glue())
        .expect("register Glue-only C_Login.GetSelectedSuperDistrictID and SelectSuperDistrict");
    retail_lifecycle::update_list_query_registration(state, screen.is_glue())
        .expect("register the Glue-only list queries");

    if screen == ScreenKind::Login {
        borrow_state_mut(state)
            .expect("borrow login state when starting the login screen")
            .selected_super_district_id = 0;
    }
}

fn c_login_get_state(state: &mut LuaState) -> LuaResult<u32> {
    if ACTIVE == ClientProfile::Ptr {
        #[cfg(feature = "client-ptr")]
        return ptr_state::get_state(state);
    }
    let values = get_login_state_values(state)?;
    if ACTIVE == ClientProfile::WowForever {
        return push_wow_forever_login_state(state, values);
    }
    push_standard_login_state(state, values)
}

/// Advance the explicit offline policy once per update, not native frame timing.
pub(crate) fn advance(env: &crate::lua_api::WowLuaEnv) -> crate::Result<()> {
    let Some(step) = advance_login_state(env) else {
        return Ok(());
    };
    publish_login_step(env, step)
}

fn advance_login_state(env: &crate::lua_api::WowLuaEnv) -> Option<u8> {
    let mut sim = env.state().borrow_mut();
    let step = sim.glue_login.pending_step;
    match step {
        1 => advance_login_connecting(&mut sim.glue_login),
        2 => advance_login_connected(&mut sim.glue_login),
        LIST_STEP => process_character_list(&mut sim),
        _ => return None,
    }
    Some(step)
}

fn publish_login_step(env: &crate::lua_api::WowLuaEnv, step: u8) -> crate::Result<()> {
    if step == LIST_STEP {
        // INFERRED: the retrieval of the login has the events of each retrieval (answer 167).
        let selected = env.state().borrow().glue_login.selected_character_index + 1;
        env.fire_event_with_args("UPDATE_SELECTED_CHARACTER", &[Val::Num(selected as f64)])?;
        let count = character_roster::slots_for_sim(&env.state().borrow()).len();
        publish_list_event(env, LIST_EVENT, Val::Num(count as f64))?;
        return publish_list_event(env, retail_lifecycle::LIST_RESULT_EVENT, Val::Bool(true));
    }
    if step == 2 && (ACTIVE.uses_retail_model() || ACTIVE == ClientProfile::WowForever) {
        env.fire_event("CHARACTER_LIST_RETRIEVING")?;
    }
    env.fire_event("LOGIN_STATE_CHANGED")
}

fn publish_list_event(
    env: &crate::lua_api::WowLuaEnv,
    event: &'static str,
    argument: Val,
) -> crate::Result<()> {
    retail_lifecycle::apply_list_event(&mut env.state().borrow_mut().glue_login, event);
    env.fire_event_with_args(event, &[argument])
}

/// Publish a host queue snapshot. R42 requires an event for each active update,
/// even unchanged ones. Clearing the host record emits no inferred native event.
pub fn update_logon_queue(
    env: &crate::lua_api::WowLuaEnv,
    queue: Option<LogonQueue>,
) -> crate::Result<()> {
    let queue = queue.filter(|snapshot| snapshot.server_position > 1);
    env.state().borrow_mut().glue_login.logon_queue = queue;
    if queue.is_some() {
        env.fire_event("LOGIN_STATE_CHANGED")?;
    }
    Ok(())
}
