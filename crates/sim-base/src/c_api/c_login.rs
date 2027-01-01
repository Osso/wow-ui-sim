use crate::client_profile::ACTIVE;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub mod backgrounds;
pub mod character_roster;
#[cfg(feature = "client-ptr")]
pub mod ptr_state;
pub mod retail_lifecycle;
#[cfg(feature = "client-wowforever")]
pub mod subregions;

/// The setting with the character of the last world entry on the Classic clients.
pub const LAST_CHARACTER_GUID: &str = "lastCharacterGuid";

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
    pub saved_character_order: Vec<i32>,
    /// Explicit host DB2 projections; empty until a data provider supplies rows.
    pub backgrounds: backgrounds::BackgroundRows,
    /// Host saved candidate input, zero-based. Native initial value/storage UNKNOWN.
    pub saved_character_index: Option<i64>,
    /// Clamp/search output, not a selected index or a native setting write.
    pub resolved_saved_character_index: Option<usize>,
    pub selected_character_index: i64,
    /// Availability is independent of the number of realm records (R40).
    /// False is the empty offline scenario; realm discovery is not emulated.
    pub realm_list_available: bool,
    /// Host-provided cheat realms button presentation flag.
    pub realms_cheat_button_visible: bool,
    pub logon_queue: Option<LogonQueue>,
    pub connection_info: ConnectionInfo,
    #[cfg(feature = "client-ptr")]
    pub ptr_connection: ptr_state::PtrConnectionState,
    pub received_connection_info: ConnectionInfo,
    pub submitted: bool,
    /// `characters` holds the roster after a creation or deletion.
    pub(crate) roster_edited: bool,
    pub aurora_state: i32,
    pub connected_to_wow: bool,
    pub pending_step: u8,
    pub retail_glue: retail_lifecycle::RetailGlueState,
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
    pub fn queue_world_entry_request(&mut self, record: character_roster::CharacterRecord) {
        self.world_entry_requests.push_back(record);
    }

    pub fn take_world_entry_request(&mut self) -> Option<character_roster::CharacterRecord> {
        self.world_entry_requests.pop_front()
    }

    /// After an offline login or a disconnect this model has the connection, not the start screen.
    pub fn holds_connection_state(&self) -> bool {
        let models_disconnect = ACTIVE.uses_retail_model() || ACTIVE.has_classic_glue();
        self.submitted || (models_disconnect && self.retail_glue.disconnect_state_is_authoritative)
    }

    pub fn has_world_entry_request(&self) -> bool {
        !self.world_entry_requests.is_empty()
    }

    /// A new character selection asks for its list again.
    pub(crate) fn forget_character_list_request(&mut self) {
        self.retail_glue = Default::default();
    }

    /// The next update delivers the character list, as at the end of a login.
    pub fn await_character_list(&mut self) {
        self.pending_step = LIST_STEP;
        retail_lifecycle::mark_character_list_pending(self);
        retail_lifecycle::send_character_list_request(self);
    }

    pub fn reset_connection(&mut self) {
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

/// Whether the client holds a server connection, as `C_Login.GetState` reports it.
pub fn is_connected_to_wow(state: &mut LuaState) -> LuaResult<bool> {
    get_login_state_values(state).map(|values| values.1)
}

pub fn get_login_state_values(state: &mut LuaState) -> LuaResult<(i32, bool, i32, bool)> {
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

/// Login step that delivers the character list.
pub const LIST_STEP: u8 = 3;
