use crate::lua_api::state::ChatWindow;
pub mod layout;

/// Initial persistent window records; additional windows remain lazy.
pub(crate) fn initial_windows() -> std::collections::HashMap<i32, ChatWindow> {
    layout::default_windows()
}
