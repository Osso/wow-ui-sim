use crate::lua_api::state::ChatWindow;
use std::collections::HashMap;

pub mod retail_defaults;

/// First-login General and Combat Log windows; additional windows remain lazy.
pub(super) fn default_windows() -> HashMap<i32, ChatWindow> {
    (1..=2)
        .map(|index| {
            let mut window = ChatWindow::for_index(index);
            window.messages = retail_defaults::default_message_groups(index);
            (index, window)
        })
        .collect()
}
