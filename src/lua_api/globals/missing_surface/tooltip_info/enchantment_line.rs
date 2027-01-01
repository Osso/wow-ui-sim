//! The rows of the enchantments of an item. See `docs/specs/tooltip-item-enchantment.md`.

use super::builders::friendly_green;
use super::cooldown_text::enchant_time_text;
use super::item_detail_lines::condition_color;
use super::item_effect_lines::charges_text;
use crate::c_api::weapon_enchants::WeaponEnchant;
use crate::lua_api::methods::borrow_state;
use crate::socket_texts::enchantment_text;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_items::lua_api::globals::missing_surface::tooltip_info::enchantment_line::LINE_TYPE_ITEM_ENCHANTMENT_PERMANENT;
use sim_items::lua_api::globals::missing_surface::tooltip_info::enchantment_line::LINE_TYPE_NONE;
use sim_items::lua_api::globals::missing_surface::tooltip_info::enchantment_line::MILLISECONDS;
use sim_items::lua_api::globals::missing_surface::tooltip_info::enchantment_line::append_with_missing;
use sim_items::lua_api::globals::missing_surface::tooltip_info::enchantment_line::prefix_format;

/// The permanent enchantment, and what the player lacks for it. 0 is no enchantment. One without a
/// text has no row.
pub(super) fn append_enchantment_lines(
    state: &mut LuaState,
    tooltip: Val,
    enchantment: u32,
) -> LuaResult<()> {
    if enchantment == 0 {
        return Ok(());
    }
    let text = enchantment_text(&*borrow_state(state)?, enchantment);
    let Some(text) = text else {
        return Ok(());
    };
    let text = match prefix_format(state) {
        Some(format) => format.replacen("%s", &text, 1),
        None => text,
    };
    let color = friendly_green(state);
    let line_type = LINE_TYPE_ITEM_ENCHANTMENT_PERMANENT;
    append_with_missing(
        state,
        tooltip,
        enchantment,
        (line_type, text.as_str(), color),
    )
}

/// For example an oil or a poison on a weapon. VERIFIED (clean room answer 627): the time and the
/// charges are in the row of the name, which is white. INFERRED: the charges stand in brackets.
pub(super) fn append_temporary_enchant_line(
    state: &mut LuaState,
    tooltip: Val,
    enchant: &WeaponEnchant,
) -> LuaResult<()> {
    let text = enchantment_text(&*borrow_state(state)?, enchant.enchant_id);
    let Some(mut text) = text else {
        return Ok(());
    };
    if enchant.time_left > 0.0 {
        text = enchant_time_text(state, &text, enchant.time_left / MILLISECONDS)?;
    }
    if enchant.charges > 0 {
        let charges = charges_text(state, enchant.charges);
        text = format!("{text} ({charges})");
    }
    let color = condition_color(state, true);
    let row = (LINE_TYPE_NONE, text.as_str(), color);
    append_with_missing(state, tooltip, enchant.enchant_id, row)
}
