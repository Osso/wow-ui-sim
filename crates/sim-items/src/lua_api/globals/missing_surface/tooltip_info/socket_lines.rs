//! The socket lines of an item (clean room answers 388 and 550): VERIFIED for Retail, Forever and Mists, INFERRED for
//! the older clients, which follow Mists.
use super::builders::push_tooltip_line;
use crate::c_api::socket_types::{matches_gem, picture_type};
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::table_set;
use crate::lua_api::state::SimState;
use crate::socket_texts::Condition;
use crate::socket_texts::gem;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_inventory::ItemSocketProjectionRow;

pub const LINE_TYPE_GEM_SOCKET: f64 = 3.0;

/// What the texts read from the player.
pub struct Wearer {
    /// The worn gems with a meta, red, yellow and blue part.
    pub gems: [usize; 4],
}

impl Wearer {
    pub fn new(sim: &SimState) -> Self {
        let worn = sim.player.equipped_items.values();
        let colors: Vec<u32> = worn
            .flat_map(|item| item.gem_ids())
            .filter_map(|item| Some(gem(item)?.colors))
            .collect();
        let count = |place: usize| {
            let color = 1 << place;
            colors.iter().filter(|&mask| mask & color != 0).count()
        };
        Self {
            gems: std::array::from_fn(count),
        }
    }
}

pub fn holds_gem(socket: &ItemSocketProjectionRow) -> bool {
    socket.gem_icon.is_some() || socket.gem_item_id.is_some_and(|gem| gem != 0)
}

pub fn push_empty_socket_line(state: &mut LuaState, lines: Val, index: i64, name: &str) {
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

pub fn has_matching_gem(socket: &ItemSocketProjectionRow) -> bool {
    let colors = socket.gem_item_id.and_then(gem).map(|gem| gem.colors);
    socket
        .socket_type
        .as_deref()
        .zip(colors)
        .is_some_and(|(name, colors)| matches_gem(name, colors))
}

pub fn active_text(state: &mut LuaState, text: &str, is_active: bool) -> Option<String> {
    let name = if is_active {
        "HIGHLIGHT_FONT_COLOR"
    } else {
        "DISABLED_FONT_COLOR"
    };
    super::colored_text(state, text, name)
}

pub fn condition_text(state: &mut LuaState, &(color, other, count): &Condition) -> Option<String> {
    let requires = super::global_text(state, "ENCHANT_CONDITION_REQUIRES")?;
    let comparison = match other {
        None => super::global_text(state, "ENCHANT_CONDITION_MORE_VALUE")?
            .replacen("%d", &count.to_string(), 1)
            .replacen("%s", &gem_color_name(state, color)?, 1),
        Some(other) => super::global_text(state, "ENCHANT_CONDITION_MORE_COMPARE")?
            .replacen("%s", &gem_color_name(state, color)?, 1)
            .replacen("%s", &gem_color_name(state, other)?, 1),
    };
    Some(requires + &comparison)
}

fn gem_color_name(state: &mut LuaState, color: usize) -> Option<String> {
    let key = ["META_GEM", "RED_GEM", "YELLOW_GEM", "BLUE_GEM"][color];
    super::global_text(state, key)
}
