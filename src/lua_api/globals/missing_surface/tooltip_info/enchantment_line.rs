//! The row of the permanent enchantment of an item. See `docs/specs/tooltip-item-enchantment.md`.

use super::{append_line, global_text, named_color};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::socket_texts::enchantment_text;
use rilua::Val;
use rilua::vm::state::LuaState;

const LINE_TYPE_ITEM_ENCHANTMENT_PERMANENT: f64 = 15.0;

/// 0 is no enchantment. One without a text has no row.
pub(super) fn append_enchantment_line(state: &mut LuaState, tooltip: Val, enchantment: u32) {
    if enchantment == 0 {
        return;
    }
    let level = borrow_state(state).map_or(1, |sim| sim.player.level);
    let level = u32::try_from(level).unwrap_or(1);
    let Some(text) = enchantment_text(enchantment, level) else {
        return;
    };
    let text = match prefix_format(state) {
        Some(format) => format.replacen("%s", &text, 1),
        None => text,
    };
    let color = named_color(state, "FRIENDLY_STATUS_COLOR");
    append_line(
        state,
        tooltip,
        LINE_TYPE_ITEM_ENCHANTMENT_PERMANENT,
        &text,
        color,
    );
}

/// VERIFIED on Retail, PTR and Forever (clean room answer 592). INFERRED: Mists has the prefix too, and
/// Wrath, Era and Anniversary show only the text.
fn prefix_format(state: &mut LuaState) -> Option<String> {
    let has_prefix = ACTIVE.shares_retail_12_api() || ACTIVE == ClientProfile::Mists;
    has_prefix
        .then(|| global_text(state, "ENCHANTED_TOOLTIP_LINE"))
        .flatten()
}
