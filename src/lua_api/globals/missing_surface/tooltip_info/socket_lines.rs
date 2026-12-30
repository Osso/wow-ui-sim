//! The socket lines of an item (clean room answer 388): VERIFIED for Retail, Forever and Mists, INFERRED for
//! the older clients, which follow Mists.
use super::builders::push_tooltip_line;
use crate::c_api::socket_types::picture_type;
use crate::client_profile::ACTIVE;
use crate::items;
use crate::lua_api::methods::{create_string, table_get, table_set};
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_inventory::ItemSocketProjectionRow;

const LINE_TYPE_GEM_SOCKET: f64 = 3.0;

pub(super) fn append_socket_lines(
    state: &mut LuaState,
    tooltip: Val,
    sockets: &[ItemSocketProjectionRow],
) {
    let saved_top = state.top;
    state.push(tooltip);
    let lines = table_get(state, tooltip, "lines");
    for socket in sockets {
        let index = super::spell::tooltip_line_count(state, lines) + 1;
        if holds_gem(socket) {
            push_gem_line(state, lines, index, socket);
        } else if let Some(name) = &socket.socket_type {
            push_empty_socket_line(state, lines, index, name);
        }
    }
    state.top = saved_top;
}

fn holds_gem(socket: &ItemSocketProjectionRow) -> bool {
    socket.gem_icon.is_some() || socket.gem_item_id.is_some_and(|gem| gem != 0)
}

fn push_empty_socket_line(state: &mut LuaState, lines: Val, index: i64, name: &str) {
    let key = format!("EMPTY_SOCKET_{}", name.to_ascii_uppercase());
    let text = super::global_text(state, &key);
    // Without the string, Retail and Forever keep the line and the older clients do not.
    if text.is_none() && !ACTIVE.shares_retail_12_api() {
        return;
    }
    let color = super::named_color(state, "DISABLED_FONT_COLOR");
    let text = text.unwrap_or_default();
    let line = push_tooltip_line(
        state,
        lines,
        index,
        LINE_TYPE_GEM_SOCKET,
        &text,
        color,
        false,
    );
    let picture = create_string(state, picture_type(name));
    table_set(state, line, "socketType", picture);
}

/// The client shows the enchantment text of the gem. The simulator does not have it yet, so the text is empty.
fn push_gem_line(state: &mut LuaState, lines: Val, index: i64, socket: &ItemSocketProjectionRow) {
    let color = super::named_color(state, "NORMAL_FONT_COLOR");
    let line = push_tooltip_line(state, lines, index, LINE_TYPE_GEM_SOCKET, "", color, true);
    let own_icon = socket.gem_icon.as_deref();
    let icon = match own_icon {
        Some(icon) => create_string(state, icon),
        None => socket
            .gem_item_id
            .and_then(items::get_item)
            .map_or(Val::Nil, |gem| Val::Num(f64::from(gem.icon_file_data_id))),
    };
    table_set(state, line, "gemIcon", icon);
    if let Some(gem) = socket.gem_item_id {
        table_set(state, line, "gemItemID", Val::Num(f64::from(gem)));
    }
}
