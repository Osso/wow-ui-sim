//! `C_Login` connection state and selected-superdistrict helpers.

use crate::c_api::c_character_creation::classic_glue::LIST_EVENT;
use crate::c_api::{c_district_utils, ensure_namespace, permanent_shims};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::WowLuaEnv;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_table, table_set, table_set_static,
};
use crate::lua_api::state::SimState;
use crate::lua_bridge::table_set_rust_fn_static;
use crate::screen::ScreenKind;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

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

/// The setting with the character of the last world entry on the Classic clients.
pub(crate) const LAST_CHARACTER_GUID: &str = "lastCharacterGuid";

/// R42: supplied Battle.net queue record, separate from the WoW connection state.
#[derive(Clone, Copy, Debug)]
pub struct LogonQueue {
    pub server_position: i32,
    pub estimated_seconds: i32,
}

/// R43 connection-info input. Zero is an empty simulator input, not a realm limit.
#[derive(Clone, Copy, Debug, Default)]
pub struct ConnectionInfo {
    pub ready: bool,
    pub character_limit: i32,
}

/// Host inputs and the offline login policy (lt-a667, ANSWER 30 / R40).
/// No credentials are retained. Existing direct-screen boot remains separate.
#[derive(Debug)]
pub struct LoginState {
    pub character_list_flags:
        crate::lua_api::globals::real::character_list_flags::CharacterListFlags,
    pub characters: Vec<character_roster::CharacterSlot>,
    /// Host dispatch queue, not a native cadence/debounce contract (R74).
    world_entry_requests: std::collections::VecDeque<character_roster::CharacterRecord>,
    /// Latest accepted R76 order, separate from the live roster.
    pub(crate) saved_character_order: Vec<i32>,
    /// Explicit host DB2 projections; empty until a data provider supplies rows.
    pub backgrounds: backgrounds::BackgroundRows,
    /// Host saved candidate input, zero-based. Native initial value/storage UNKNOWN.
    pub saved_character_index: Option<i64>,
    /// Clamp/search output, not a selected index or a native setting write.
    pub resolved_saved_character_index: Option<usize>,
    pub(crate) selected_character_index: i64,
    /// Availability is independent of the number of realm records (R40).
    /// False is the empty offline scenario; realm discovery is not emulated.
    pub realm_list_available: bool,
    /// Host-provided cheat realms button presentation flag.
    pub realms_cheat_button_visible: bool,
    pub logon_queue: Option<LogonQueue>,
    pub connection_info: ConnectionInfo,
    #[cfg(feature = "client-ptr")]
    pub ptr_connection: ptr_state::PtrConnectionState,
    pub(crate) received_connection_info: ConnectionInfo,
    pub(crate) submitted: bool,
    /// `characters` holds the roster after a creation or deletion.
    pub(crate) roster_edited: bool,
    aurora_state: i32,
    connected_to_wow: bool,
    pending_step: u8,
    retail_glue: retail_lifecycle::RetailGlueState,
}

impl Default for LoginState {
    fn default() -> Self {
        Self {
            characters: Vec::new(),
            world_entry_requests: Default::default(),
            saved_character_order: Vec::new(),
            backgrounds: Default::default(),
            saved_character_index: None,
            resolved_saved_character_index: None,
            selected_character_index: -1,
            realm_list_available: false,
            character_list_flags: Default::default(),
            realms_cheat_button_visible: false,
            logon_queue: None,
            connection_info: Default::default(),
            #[cfg(feature = "client-ptr")]
            ptr_connection: ptr_state::PtrConnectionState::for_screen(
                crate::screen::ScreenKind::Game,
            ),
            received_connection_info: Default::default(),
            submitted: false,
            roster_edited: false,
            aurora_state: 1,
            connected_to_wow: false,
            pending_step: 0,
            retail_glue: Default::default(),
        }
    }
}

impl LoginState {
    pub(crate) fn queue_world_entry_request(&mut self, record: character_roster::CharacterRecord) {
        self.world_entry_requests.push_back(record);
    }

    pub(crate) fn take_world_entry_request(&mut self) -> Option<character_roster::CharacterRecord> {
        self.world_entry_requests.pop_front()
    }

    /// After an offline login or a disconnect this model has the connection, not the start screen.
    fn holds_connection_state(&self) -> bool {
        let models_disconnect = ACTIVE.uses_retail_model() || ACTIVE.has_classic_glue();
        self.submitted || (models_disconnect && self.retail_glue.disconnect_state_is_authoritative)
    }

    pub(crate) fn has_world_entry_request(&self) -> bool {
        !self.world_entry_requests.is_empty()
    }

    /// A new character selection asks for its list again.
    pub(crate) fn forget_character_list_request(&mut self) {
        self.retail_glue = Default::default();
    }

    /// The next update delivers the character list, as at the end of a login.
    pub(crate) fn await_character_list(&mut self) {
        self.pending_step = LIST_STEP;
        retail_lifecycle::mark_character_list_pending(self);
        retail_lifecycle::send_character_list_request(self);
    }

    pub(crate) fn reset_connection(&mut self) {
        // Keep copied world-entry requests: the host transition resets connection
        // state before consuming subsequent queued requests. This is host policy.
        self.submitted = false;
        self.pending_step = 0;
        self.aurora_state = 1;
        self.connected_to_wow = false;
        self.received_connection_info = Default::default();
        self.selected_character_index = -1;
        self.resolved_saved_character_index = None;
    }

    /// Seed the host-model cancellation condition; native initialization remains unknown.
    #[cfg(feature = "retail-12-1-5")]
    pub fn seed_login_cancellation_recorded_for_host(&mut self, recorded: bool) {
        self.retail_glue.login_cancellation_recorded = recorded;
    }

    /// Seed a completion value for host-state coverage, not a native writer claim.
    #[cfg(feature = "retail-12-1-5")]
    pub fn seed_character_list_completion_state_for_host(&mut self, state: i32) {
        self.retail_glue.character_list_completion_state = state;
    }
}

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

#[cfg(feature = "client-wowforever")]
fn register_realms_button(state: &mut LuaState) -> LuaResult<()> {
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
pub(crate) fn register_realms_button_admin(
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
fn register_ptr_glue_producers(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE != ClientProfile::Ptr {
        return Ok(());
    }
    crate::lua_api::globals::real::glue_connection::register(state)?;
    crate::lua_api::globals::real::glue_character_season::register(state)?;
    crate::lua_api::globals::real::glue_select_character::register(state)?;
    crate::lua_api::globals::real::glue_background::register_background_only(state)?;
    crate::lua_api::globals::real::glue_background::register_model_ffx_only(state)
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

fn update_selected_super_district_registration(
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

fn c_login_is_login_ready(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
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

/// Whether the client holds a server connection, as `C_Login.GetState` reports it.
pub(crate) fn is_connected_to_wow(state: &mut LuaState) -> LuaResult<bool> {
    get_login_state_values(state).map(|values| values.1)
}

fn get_login_state_values(state: &mut LuaState) -> LuaResult<(i32, bool, i32, bool)> {
    let sim = borrow_state(state)?;
    let login = &sim.glue_login;
    if login.holds_connection_state() {
        return Ok((
            login.aurora_state,
            login.connected_to_wow,
            1,
            login.realm_list_available,
        ));
    }
    let (aurora, connected, connection, _) = sim.screen_kind.login_state();
    Ok((aurora, connected, connection, login.realm_list_available))
}

fn push_wow_forever_login_state(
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

fn push_standard_login_state(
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

/// Login step that delivers the character list.
const LIST_STEP: u8 = 3;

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

fn advance_login_connecting(login: &mut LoginState) {
    login.aurora_state = 4;
    login.pending_step = 2;
}

fn advance_login_connected(login: &mut LoginState) {
    login.aurora_state = 1;
    login.connected_to_wow = true;
    login.await_character_list();
}

fn process_character_list(sim: &mut SimState) {
    let characters = character_roster::slots_for_sim(sim);
    let login = &mut sim.glue_login;
    login.received_connection_info = login.connection_info;
    login.selected_character_index = -1;
    login.resolved_saved_character_index =
        character_roster::resolve_saved_candidate(&characters, login.saved_character_index);
    login.pending_step = 0;
}

fn publish_login_step(env: &crate::lua_api::WowLuaEnv, step: u8) -> crate::Result<()> {
    if step == LIST_STEP {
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
