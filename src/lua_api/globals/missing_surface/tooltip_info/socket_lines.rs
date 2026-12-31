//! The socket lines of an item (clean room answer 388): VERIFIED for Retail, Forever and Mists, INFERRED for
//! the older clients, which follow Mists.
use super::builders::push_tooltip_line;
use crate::c_api::socket_types::{matches_gem, picture_type};
use crate::client_profile::ACTIVE;
use crate::items;
use crate::lua_api::methods::{create_string, table_get, table_set};
use crate::socket_texts::{bonus_text, gem, gem_text};
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_inventory::ItemSocketProjectionRow;

const LINE_TYPE_GEM_SOCKET: f64 = 3.0;

pub(super) fn append_socket_lines(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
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
    if !sockets.is_empty() {
        push_bonus_line(state, lines, item_id, sockets);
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

/// INFERRED: the line is after the sockets, green when each socket has a matching gem, else gray.
fn push_bonus_line(
    state: &mut LuaState,
    lines: Val,
    item_id: u32,
    sockets: &[ItemSocketProjectionRow],
) {
    let format = super::global_text(state, "ITEM_SOCKET_BONUS");
    let (Some(format), Some(bonus)) = (format, bonus_text(item_id)) else {
        return;
    };
    let is_active = sockets.iter().all(has_matching_gem);
    let color = if is_active {
        "GREEN_FONT_COLOR"
    } else {
        "DISABLED_FONT_COLOR"
    };
    let color = super::named_color(state, color);
    let index = super::spell::tooltip_line_count(state, lines) + 1;
    let text = format.replacen("%s", bonus, 1);
    push_tooltip_line(state, lines, index, 0.0, &text, color, true);
}

fn has_matching_gem(socket: &ItemSocketProjectionRow) -> bool {
    let colors = socket.gem_item_id.and_then(gem).map(|gem| gem.colors);
    socket
        .socket_type
        .as_deref()
        .zip(colors)
        .is_some_and(|(name, colors)| matches_gem(name, colors))
}

/// The enchantment text of the gem in the color of an active gem.
fn gem_line_text(state: &mut LuaState, socket: &ItemSocketProjectionRow) -> String {
    let text = socket.gem_item_id.and_then(gem_text);
    let color = super::named_color(state, "HIGHLIGHT_FONT_COLOR");
    let Some((text, (red, green, blue))) = text.zip(color) else {
        return String::new();
    };
    let [red, green, blue] = [red, green, blue].map(|part| (part * 255.0).round() as u8);
    format!("|cff{red:02x}{green:02x}{blue:02x}{text}|r")
}

fn push_gem_line(state: &mut LuaState, lines: Val, index: i64, socket: &ItemSocketProjectionRow) {
    let color = super::named_color(state, "NORMAL_FONT_COLOR");
    let text = gem_line_text(state, socket);
    let line = push_tooltip_line(
        state,
        lines,
        index,
        LINE_TYPE_GEM_SOCKET,
        &text,
        color,
        true,
    );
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
