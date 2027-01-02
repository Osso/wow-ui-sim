//! The socket lines of an item (clean room answers 388 and 550): VERIFIED for Retail, Forever and Mists, INFERRED for
//! the older clients, which follow Mists.
use super::builders::push_tooltip_line;
use super::builders::tooltip_detail_color;
use super::use_requirement_lines::has_skill;
use crate::client_profile::ACTIVE;
use crate::items;
use crate::lua_api::methods::{borrow_state, create_string, table_get, table_set};
use crate::socket_texts::bonus;
use crate::socket_texts::conditions;
use crate::socket_texts::enchantment_text;
use crate::socket_texts::gem;
use crate::socket_texts::is_met;
use crate::socket_texts::lowest_item_level;
use crate::use_requirements;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_inventory::ItemSocketProjectionRow;
use sim_items::lua_api::globals::missing_surface::tooltip_info::socket_lines::LINE_TYPE_GEM_SOCKET;
use sim_items::lua_api::globals::missing_surface::tooltip_info::socket_lines::Wearer;
use sim_items::lua_api::globals::missing_surface::tooltip_info::socket_lines::active_text;
use sim_items::lua_api::globals::missing_surface::tooltip_info::socket_lines::condition_text;
use sim_items::lua_api::globals::missing_surface::tooltip_info::socket_lines::has_matching_gem;
use sim_items::lua_api::globals::missing_surface::tooltip_info::socket_lines::holds_gem;
use sim_items::lua_api::globals::missing_surface::tooltip_info::socket_lines::push_empty_socket_line;

/// Class and subclass.
const ARTIFACT_RELIC: (Option<u8>, Option<u8>) = (Some(3), Some(11));

pub(super) fn append_socket_lines(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    sockets: &[ItemSocketProjectionRow],
) {
    if sockets.is_empty() {
        return;
    }
    let Ok(wearer) = borrow_state(state).map(|sim| Wearer::new(&sim)) else {
        return;
    };
    let saved_top = state.top;
    state.push(tooltip);
    let lines = table_get(state, tooltip, "lines");
    for socket in sockets {
        let index = super::spell::tooltip_line_count(state, lines) + 1;
        if holds_gem(socket) {
            push_gem_line(state, lines, index, socket, &wearer);
        } else if let Some(name) = &socket.socket_type {
            push_empty_socket_line(state, lines, index, name);
        }
    }
    push_bonus_line(state, lines, item_id, sockets);
    state.top = saved_top;
}

/// The rows of a gem that is not in a socket. VERIFIED on Retail and Forever (clean room answer 681-6).
/// INFERRED: the lowest level is the one of the item that takes the gem. No gem of these clients has conditions.
pub(super) fn append_own_gem_lines(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &items::ItemInfo,
) -> LuaResult<()> {
    let is_relic = (item.item_class, item.item_subclass) == ARTIFACT_RELIC;
    let shows_gem = ACTIVE.shares_retail_12_api() && !is_relic;
    let Some(gem) = gem(item_id).filter(|_| shows_gem) else {
        return Ok(());
    };
    let white = tooltip_detail_color(state);
    if let Some(level) = lowest_item_level(gem.enchantment) {
        let level = f64::from(level);
        let text = super::format_global_numeric(state, "SOCKETING_ITEM_MIN_LEVEL_I", level)?;
        super::append_line(state, tooltip, 0.0, &text, Some(white));
    }
    if let Some(text) = text_of(state, gem.enchantment) {
        let color = gem_text_color(state, gem.enchantment)?.unwrap_or(white);
        let lines = table_get(state, tooltip, "lines");
        let index = super::spell::tooltip_line_count(state, lines) + 1;
        push_tooltip_line(state, lines, index, 0.0, &text, Some(color), true);
    }
    Ok(())
}

/// The color of an enchantment that needs a skill which the player does not have.
fn gem_text_color(state: &mut LuaState, enchantment: u32) -> LuaResult<Option<(f64, f64, f64)>> {
    let (skill, _) = use_requirements::of_enchantment(enchantment);
    let lacks_skill = {
        let sim = borrow_state(state)?;
        skill.is_some_and(|skill| !has_skill(&sim, &skill))
    };
    Ok(lacks_skill
        .then(|| super::named_color(state, "ERROR_COLOR"))
        .flatten())
}

fn text_of(state: &LuaState, enchantment: u32) -> Option<String> {
    enchantment_text(&*borrow_state(state).ok()?, enchantment)
}

/// Active when each socket has a gem with a color of the socket; a condition of a meta gem does not count.
fn push_bonus_line(
    state: &mut LuaState,
    lines: Val,
    item_id: u32,
    sockets: &[ItemSocketProjectionRow],
) {
    let bonus = bonus(item_id).and_then(|bonus| text_of(state, bonus));
    let format = super::global_text(state, "ITEM_SOCKET_BONUS");
    let (Some(format), Some(bonus)) = (format, bonus) else {
        return;
    };
    let is_active = sockets.iter().all(has_matching_gem);
    let color = if is_active {
        Some(super::builders::friendly_green(state))
    } else {
        super::named_color(state, "DISABLED_FONT_COLOR")
    };
    let index = super::spell::tooltip_line_count(state, lines) + 1;
    let text = format.replacen("%s", &bonus, 1);
    push_tooltip_line(state, lines, index, 0.0, &text, color, false);
}

/// The enchantment of the gem, then a row for each condition.
fn gem_line_text(
    state: &mut LuaState,
    socket: &ItemSocketProjectionRow,
    wearer: &Wearer,
) -> Option<String> {
    let enchantment = gem(socket.gem_item_id?)?.enchantment;
    let text = text_of(state, enchantment)?;
    let conditions = conditions(enchantment);
    let is_active = conditions.iter().all(|found| is_met(found, &wearer.gems));
    let mut shown = active_text(state, &text, is_active)?;
    for condition in conditions {
        let text = condition_text(state, condition)?;
        shown.push_str("\n  ");
        shown.push_str(&active_text(state, &text, is_met(condition, &wearer.gems))?);
    }
    Some(shown)
}

fn push_gem_line(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    socket: &ItemSocketProjectionRow,
    wearer: &Wearer,
) {
    let color = super::named_color(state, "NORMAL_FONT_COLOR");
    let text = gem_line_text(state, socket, wearer).unwrap_or_default();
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
