pub mod item_text;
pub mod petition;
pub mod session_timers;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::create_string;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub use item_text::ItemText;
pub use petition::Petition;
pub use session_timers::SessionTimers;

/// Open server dialogs. `None` means the server has no dialog open.
#[derive(Clone, Debug, Default)]
pub struct DialogState {
    pub item_text: Option<ItemText>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub copied_letters: std::collections::HashMap<u64, ItemText>,
    pub petition: Option<Petition>,
    /// Last admitted name-and-GUID query; not proof of server acceptance.
    pub last_petition_rename_request: Option<(String, String)>,
    pub timers: SessionTimers,
    pub outgoing_duel_guids: Vec<String>,
}

/// One event payload value; strings are interned and rooted at dispatch.
pub enum Arg {
    Str(String),
}

/// Dispatch synchronously, keeping interned string payloads rooted on the stack.
pub fn fire(state: &mut LuaState, event: &str, args: Vec<Arg>) -> LuaResult<()> {
    let saved_top = state.top;
    let values: Vec<Val> = args
        .into_iter()
        .map(|arg| match arg {
            Arg::Str(text) => {
                let value = create_string(state, &text);
                state.push(value);
                value
            }
        })
        .collect();
    let result = dispatch_event_now(state, event, &values);
    state.top = saved_top;
    result
}

pub fn push_optional_string(state: &mut LuaState, text: Option<&str>) {
    let value = text.map_or(Val::Nil, |text| create_string(state, text));
    state.push(value);
}

/// Client 3.3.5a has no `ItemTextIsFullPage`.
pub const HAS_FULL_PAGE: bool = !matches!(ACTIVE, ClientProfile::Wrath);
