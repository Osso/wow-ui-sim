use super::item_detail_lines::condition_color;
use super::use_requirement_lines::{has_skill, skill_text};
use super::{append_line, format_global_numeric, global_text};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::use_requirements;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub const LINE_TYPE_NONE: f64 = 0.0;
pub const LINE_TYPE_ITEM_ENCHANTMENT_PERMANENT: f64 = 15.0;
pub const MILLISECONDS: f64 = 1000.0;

/// The row of an enchantment, red when the player lacks something for it, and a red row for each
/// thing that is missing.
pub fn append_with_missing(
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

fn player_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = borrow_state(state)?.player.level;
    Ok(u32::try_from(level).unwrap_or(1))
}

/// VERIFIED on Retail, PTR and Forever (clean room answer 592). INFERRED: Mists has the prefix too, and
/// Wrath, Era and Anniversary show only the text.
pub fn prefix_format(state: &mut LuaState) -> Option<String> {
    let has_prefix = ACTIVE.shares_retail_12_api() || ACTIVE == ClientProfile::Mists;
    has_prefix
        .then(|| global_text(state, "ENCHANTED_TOOLTIP_LINE"))
        .flatten()
}
