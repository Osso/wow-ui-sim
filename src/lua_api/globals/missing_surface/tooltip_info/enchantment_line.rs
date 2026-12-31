//! The rows of the enchantments of an item. See `docs/specs/tooltip-item-enchantment.md`.

use super::builders::client_color_or_fallback;
use super::cooldown_text::enchant_time_text;
use super::item_detail_lines::condition_color;
use super::item_effect_lines::charges_text;
use super::use_requirement_lines::{has_skill, skill_text};
use super::{append_line, format_global_numeric, global_text};
use crate::c_api::weapon_enchants::WeaponEnchant;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::socket_texts::enchantment_text;
use crate::use_requirements;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const LINE_TYPE_NONE: f64 = 0.0;
const LINE_TYPE_ITEM_ENCHANTMENT_PERMANENT: f64 = 15.0;
const MILLISECONDS: f64 = 1000.0;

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
    let level = player_level(state)?;
    let Some(text) = enchantment_text(enchantment, level) else {
        return Ok(());
    };
    let text = match prefix_format(state) {
        Some(format) => format.replacen("%s", &text, 1),
        None => text,
    };
    let color = green(state);
    let line_type = LINE_TYPE_ITEM_ENCHANTMENT_PERMANENT;
    append_with_missing(
        state,
        tooltip,
        enchantment,
        (line_type, text.as_str(), color),
    )
}

/// The row of an enchantment, red when the player lacks something for it, and a red row for each
/// thing that is missing.
fn append_with_missing(
    state: &mut LuaState,
    tooltip: Val,
    enchantment: u32,
    (line_type, text, met_color): (f64, &str, (f64, f64, f64)),
) -> LuaResult<()> {
    let level = player_level(state)?;
    let missing = missing_requirements(state, enchantment, level)?;
    let color = if missing.is_empty() {
        met_color
    } else {
        condition_color(state, false)
    };
    append_line(state, tooltip, line_type, text, Some(color));
    for text in missing {
        append_line(state, tooltip, LINE_TYPE_NONE, &text, Some(color));
    }
    Ok(())
}

/// The texts of the skill and of the level that the player does not have. VERIFIED (clean
/// room answer 627): a met requirement has no row.
fn missing_requirements(
    state: &mut LuaState,
    enchantment: u32,
    player_level: u32,
) -> LuaResult<Vec<String>> {
    let (skill, level) = use_requirements::of_enchantment(enchantment);
    let missing_skill = {
        let sim = borrow_state(state)?;
        skill.filter(|skill| !has_skill(&sim, skill))
    };
    let mut missing = Vec::new();
    if let Some(skill) = missing_skill {
        let keys = ["ENCHANT_ITEM_REQ_SKILL", "ENCHANT_ITEM_MIN_SKILL"];
        missing.push(skill_text(state, &skill, keys)?);
    }
    if player_level < level {
        let level = f64::from(level);
        missing.push(format_global_numeric(
            state,
            "ENCHANT_ITEM_REQ_LEVEL",
            level,
        )?);
    }
    Ok(missing)
}

/// For example an oil or a poison on a weapon. VERIFIED (clean room answer 627): the time and the
/// charges are in the row of the name, which is white. INFERRED: the charges stand in brackets.
pub(super) fn append_temporary_enchant_line(
    state: &mut LuaState,
    tooltip: Val,
    enchant: &WeaponEnchant,
) -> LuaResult<()> {
    let level = player_level(state)?;
    let Some(mut text) = enchantment_text(enchant.enchant_id, level) else {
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

fn player_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = borrow_state(state)?.player.level;
    Ok(u32::try_from(level).unwrap_or(1))
}

fn green(state: &mut LuaState) -> (f64, f64, f64) {
    client_color_or_fallback(state, b"FRIENDLY_STATUS_COLOR", (0.0, 1.0, 0.0))
}

/// VERIFIED on Retail, PTR and Forever (clean room answer 592). INFERRED: Mists has the prefix too, and
/// Wrath, Era and Anniversary show only the text.
fn prefix_format(state: &mut LuaState) -> Option<String> {
    let has_prefix = ACTIVE.shares_retail_12_api() || ACTIVE == ClientProfile::Mists;
    has_prefix
        .then(|| global_text(state, "ENCHANTED_TOOLTIP_LINE"))
        .flatten()
}
