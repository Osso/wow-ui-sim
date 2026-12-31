//! The socket lines of an item (clean room answers 388 and 550): VERIFIED for Retail, Forever and Mists, INFERRED for
//! the older clients, which follow Mists.
use super::builders::push_tooltip_line;
use crate::c_api::socket_types::{matches_gem, picture_type};
use crate::client_profile::ACTIVE;
use crate::items;
use crate::lua_api::methods::{borrow_state, create_string, table_get, table_set};
use crate::lua_api::state::SimState;
use crate::socket_texts::{Condition, bonus, conditions, enchantment_text, gem};
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_inventory::ItemSocketProjectionRow;

const LINE_TYPE_GEM_SOCKET: f64 = 3.0;

/// What the texts read from the player.
struct Wearer {
    /// INFERRED: the level of the amounts. Answer 550 names only a level from the item context.
    level: u32,
    /// The worn gems with a meta, red, yellow and blue part.
    gems: [usize; 4],
}

impl Wearer {
    fn new(sim: &SimState) -> Self {
        let worn = sim.player.equipped_items.values();
        let colors: Vec<u32> = worn
            .flat_map(|item| item.gem_ids())
            .filter_map(|item| Some(gem(item)?.colors))
            .collect();
        let count = |place| {
            colors
                .iter()
                .filter(|mask| *mask & (1 << place) != 0)
                .count()
        };
        Self {
            level: u32::try_from(sim.player.level).unwrap_or(0),
            gems: std::array::from_fn(count),
        }
    }
}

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
    push_bonus_line(state, lines, item_id, sockets, wearer.level);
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

/// Active when each socket has a gem with a color of the socket; a condition of a meta gem does not count.
fn push_bonus_line(
    state: &mut LuaState,
    lines: Val,
    item_id: u32,
    sockets: &[ItemSocketProjectionRow],
    level: u32,
) {
    let bonus = bonus(item_id).and_then(|bonus| enchantment_text(bonus, level));
    let format = super::global_text(state, "ITEM_SOCKET_BONUS");
    let (Some(format), Some(bonus)) = (format, bonus) else {
        return;
    };
    let is_active = sockets.iter().all(has_matching_gem);
    let color = if is_active {
        "FRIENDLY_STATUS_COLOR"
    } else {
        "DISABLED_FONT_COLOR"
    };
    let color = super::named_color(state, color);
    let index = super::spell::tooltip_line_count(state, lines) + 1;
    let text = format.replacen("%s", &bonus, 1);
    push_tooltip_line(state, lines, index, 0.0, &text, color, false);
}

fn has_matching_gem(socket: &ItemSocketProjectionRow) -> bool {
    let colors = socket.gem_item_id.and_then(gem).map(|gem| gem.colors);
    socket
        .socket_type
        .as_deref()
        .zip(colors)
        .is_some_and(|(name, colors)| matches_gem(name, colors))
}

/// The enchantment of the gem, then a row for each condition.
fn gem_line_text(
    state: &mut LuaState,
    socket: &ItemSocketProjectionRow,
    wearer: &Wearer,
) -> Option<String> {
    let enchantment = gem(socket.gem_item_id?)?.enchantment;
    let text = enchantment_text(enchantment, wearer.level)?;
    let conditions = conditions(enchantment);
    let is_active = conditions.iter().all(|found| found.is_met(&wearer.gems));
    let mut shown = colored(state, &text, is_active)?;
    for condition in &conditions {
        let text = condition_text(state, condition)?;
        shown.push_str("\n  ");
        shown.push_str(&colored(state, &text, condition.is_met(&wearer.gems))?);
    }
    Some(shown)
}

fn colored(state: &mut LuaState, text: &str, is_active: bool) -> Option<String> {
    let name = if is_active {
        "HIGHLIGHT_FONT_COLOR"
    } else {
        "DISABLED_FONT_COLOR"
    };
    let (red, green, blue) = super::named_color(state, name)?;
    let [red, green, blue] = [red, green, blue].map(|part| (part * 255.0).round() as u8);
    Some(format!("|cff{red:02x}{green:02x}{blue:02x}{text}|r"))
}

fn condition_text(state: &mut LuaState, condition: &Condition) -> Option<String> {
    let requires = super::global_text(state, "ENCHANT_CONDITION_REQUIRES")?;
    let comparison = match *condition {
        Condition::AtLeast { color, count } => {
            super::global_text(state, "ENCHANT_CONDITION_MORE_VALUE")?
                .replacen("%d", &count.to_string(), 1)
                .replacen("%s", &gem_color_name(state, color)?, 1)
        }
        Condition::MoreThan { color, other } => {
            super::global_text(state, "ENCHANT_CONDITION_MORE_COMPARE")?
                .replacen("%s", &gem_color_name(state, color)?, 1)
                .replacen("%s", &gem_color_name(state, other)?, 1)
        }
    };
    Some(requires + &comparison)
}

fn gem_color_name(state: &mut LuaState, color: usize) -> Option<String> {
    let key = ["META_GEM", "RED_GEM", "YELLOW_GEM", "BLUE_GEM"][color];
    super::global_text(state, key)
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
