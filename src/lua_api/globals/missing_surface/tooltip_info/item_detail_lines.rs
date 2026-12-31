//! The binding, unique, durability, class, level and description rows of an item tooltip.
//! See `docs/specs/tooltip-item-detail-rows.md`.

use super::super::LINE_TYPE_ITEM_BINDING;
use super::builders::{
    OwnedPresentation, client_color_or_fallback, format_text, friendly_green, push_tooltip_line,
    tooltip_detail_color,
};
use super::item_effect_lines::effect_line_has_description;
use super::spell::tooltip_line_count;
use super::use_requirement_lines::{
    append_ability_line, append_races_line, append_skill_line, append_standing_line,
};
use super::{append_line, global_text};
use crate::c_api::class_catalog;
use crate::c_api::item_spell::item_bound::{bind, is_quest_binding};
use crate::c_api::item_spell::item_limits::uniqueness;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::ItemInfo;
use crate::lua_api::methods::{borrow_state, create_string, table_get};
use crate::use_requirements;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_data_profile::item_detail_table::{ItemDetails, item_details};

const LINE_TYPE_NONE: f64 = 0.0;
const LINE_TYPE_FLAVOR_TEXT: f64 = 37.0;
const LINE_TYPE_USAGE_REQUIREMENT: f64 = 43.0;
/// The client skips the unique rule of these two items.
const WOW_TOKENS: [u32; 2] = [122_270, 122_284];

/// The rows about how a player has the item: conjured, binding, unique, begins a quest. VERIFIED
/// order (clean room answer 586).
pub(super) fn append_possession_lines(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &ItemInfo,
    owned: Option<&OwnedPresentation>,
) -> LuaResult<()> {
    let details = item_details(item_id);
    if details.is_conjured() {
        append_named_line(state, tooltip, LINE_TYPE_NONE, "ITEM_CONJURED")?;
    }
    if let Some(key) = binding_key(item.bonding, &details, owned.map(|owned| owned.is_bound)) {
        append_named_line(state, tooltip, LINE_TYPE_ITEM_BINDING, key)?;
    }
    append_unique_lines(state, tooltip, item_id)?;
    if details.starts_quest() {
        append_named_line(state, tooltip, LINE_TYPE_NONE, "ITEM_STARTS_QUEST")?;
    }
    Ok(())
}

fn append_named_line(
    state: &mut LuaState,
    tooltip: Val,
    line_type: f64,
    key: &str,
) -> LuaResult<()> {
    let text = required_text(state, key)?;
    let color = Some(tooltip_detail_color(state));
    append_line(state, tooltip, line_type, &text, color);
    Ok(())
}

/// `bound` is `None` for an item that nobody owns, for example a link: it tells how it will bind.
fn binding_key(bonding: u8, details: &ItemDetails, bound: Option<bool>) -> Option<&'static str> {
    if bonding == bind::NONE {
        return None;
    }
    let to_account = details.binds_to_account();
    let until_equip = to_account && bonding == bind::ON_EQUIP;
    let to_bnet_account = ACTIVE == ClientProfile::Mists && details.binds_to_bnet_account();
    Some(match bound {
        Some(true) if is_quest_binding(bonding) => "ITEM_BIND_QUEST",
        Some(true) if until_equip || !to_account => "ITEM_SOULBOUND",
        Some(true) if to_bnet_account => "ITEM_BNETACCOUNTBOUND",
        Some(true) => "ITEM_ACCOUNTBOUND",
        Some(false) if until_equip => "ITEM_ACCOUNTBOUND_UNTIL_EQUIP",
        _ if until_equip => "ITEM_BIND_TO_ACCOUNT_UNTIL_EQUIP",
        _ if to_bnet_account => "ITEM_BIND_TO_BNETACCOUNT",
        _ if to_account => "ITEM_BIND_TO_ACCOUNT",
        _ => return template_binding_key(bonding),
    })
}

fn template_binding_key(bonding: u8) -> Option<&'static str> {
    Some(match bonding {
        bind::ON_ACQUIRE => "ITEM_BIND_ON_PICKUP",
        bind::ON_EQUIP => "ITEM_BIND_ON_EQUIP",
        bind::ON_USE => "ITEM_BIND_ON_USE",
        _ if is_quest_binding(bonding) => "ITEM_BIND_QUEST",
        _ => return None,
    })
}

/// Two independent rows (clean room answer 589): the rule of the item, and its limit category.
fn append_unique_lines(state: &mut LuaState, tooltip: Val, item_id: u32) -> LuaResult<()> {
    let (is_unique_equipped, category) = uniqueness(item_id);
    if !WOW_TOKENS.contains(&item_id) {
        append_item_limit(state, tooltip, item_id, is_unique_equipped)?;
    }
    let Some(&(_, quantity, name, only_equipped)) = category else {
        return Ok(());
    };
    // The names of the strings do not say it: the second one is the text for equipped items.
    let key = if only_equipped {
        "ITEM_LIMIT_CATEGORY_MULTIPLE"
    } else {
        "ITEM_LIMIT_CATEGORY"
    };
    let format = required_text(state, key)?;
    let name = create_string(state, name);
    let text = format_text(state, &format, &[name, Val::Num(f64::from(quantity))])?;
    append_plain_line(state, tooltip, &text);
    Ok(())
}

/// The unique-equipped flag hides the count.
fn append_item_limit(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    is_unique_equipped: bool,
) -> LuaResult<()> {
    if is_unique_equipped {
        return append_named_line(state, tooltip, LINE_TYPE_NONE, "ITEM_UNIQUE_EQUIPPABLE");
    }
    match item_details(item_id).max_count {
        0 => {}
        1 => append_named_line(state, tooltip, LINE_TYPE_NONE, "ITEM_UNIQUE")?,
        count => {
            let count = f64::from(count);
            let text = super::format_global_numeric(state, "ITEM_UNIQUE_MULTIPLE", count)?;
            append_plain_line(state, tooltip, &text);
        }
    }
    Ok(())
}

fn append_plain_line(state: &mut LuaState, tooltip: Val, text: &str) {
    let color = Some(tooltip_detail_color(state));
    append_line(state, tooltip, LINE_TYPE_NONE, text, color);
}

/// The durability, and what the player must be, have and know. VERIFIED order (clean room answer 587);
/// INFERRED: the ability stands before the skill on each client, as on Mists.
pub(super) fn append_requirement_lines(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &ItemInfo,
    owned: Option<&OwnedPresentation>,
) -> LuaResult<()> {
    let details = item_details(item_id);
    append_durability_line(state, tooltip, &details, owned)?;
    let needed = use_requirements::of_item(item_id);
    if let Some(races) = &needed.races {
        append_races_line(state, tooltip, races)?;
    }
    append_classes_line(state, tooltip, details.class_mask)?;
    append_level_line(state, tooltip, u32::from(item.required_level))?;
    if let Some(skill) = &needed.skill {
        append_skill_line(state, tooltip, skill)?;
    }
    if let Some(ability) = &needed.ability {
        append_ability_line(state, tooltip, ability)?;
    }
    if let Some(standing) = &needed.standing {
        append_standing_line(state, tooltip, standing)?;
    }
    Ok(())
}

/// Retail, PTR and Forever have no maximum in their item rows; there only a supplied durability
/// gives the row.
fn append_durability_line(
    state: &mut LuaState,
    tooltip: Val,
    details: &ItemDetails,
    owned: Option<&OwnedPresentation>,
) -> LuaResult<()> {
    let full = u32::from(details.durability);
    let supplied = owned.and_then(|owned| owned.durability);
    let (current, maximum) = supplied.unwrap_or((full, full));
    if maximum == 0 {
        return Ok(());
    }
    let current = current.min(maximum);
    let format = required_text(state, "DURABILITY_TEMPLATE")?;
    let values = [current, maximum].map(|value| Val::Num(f64::from(value)));
    let text = format_text(state, &format, &values)?;
    let color = condition_color(state, current > 0);
    append_line(state, tooltip, LINE_TYPE_NONE, &text, Some(color));
    Ok(())
}

fn append_classes_line(state: &mut LuaState, tooltip: Val, mask: u16) -> LuaResult<()> {
    let Some(names) = allowed_class_names(mask) else {
        return Ok(());
    };
    let class = borrow_state(state)?.player.class_index;
    let format = required_text(state, "ITEM_CLASSES_ALLOWED")?;
    let names = create_string(state, &names);
    let text = format_text(state, &format, &[names])?;
    append_requirement(state, tooltip, &text, allows_class(mask, class));
    Ok(())
}

/// The names of the classes of this client in the mask; `None` when it does not exclude any class.
fn allowed_class_names(mask: u16) -> Option<String> {
    let classes = class_catalog::selected_ids();
    let allowed = classes.iter().filter(|&&id| allows_class(mask, id));
    let names: Vec<_> = allowed
        .filter_map(|&id| class_catalog::by_id(id).map(|class| class.0))
        .collect();
    let is_limit = mask != 0 && !names.is_empty() && names.len() < classes.len();
    is_limit.then(|| names.join(", "))
}

fn allows_class(mask: u16, class: i32) -> bool {
    (1..=16).contains(&class) && mask & (1 << (class - 1)) != 0
}

/// VERIFIED (clean room answer 587): level 1 is no requirement.
fn append_level_line(state: &mut LuaState, tooltip: Val, level: u32) -> LuaResult<()> {
    if level <= 1 {
        return Ok(());
    }
    let is_met = i64::from(borrow_state(state)?.player.level) >= i64::from(level);
    let text = super::format_global_numeric(state, "ITEM_MIN_LEVEL", f64::from(level))?;
    append_requirement(state, tooltip, &text, is_met);
    Ok(())
}

pub(super) fn append_requirement(state: &mut LuaState, tooltip: Val, text: &str, is_met: bool) {
    let color = condition_color(state, is_met);
    append_line(
        state,
        tooltip,
        LINE_TYPE_USAGE_REQUIREMENT,
        text,
        Some(color),
    );
}

pub(super) fn condition_color(state: &mut LuaState, is_met: bool) -> (f64, f64, f64) {
    if is_met {
        tooltip_detail_color(state)
    } else {
        client_color_or_fallback(state, b"RED_FONT_COLOR", (1.0, 0.1, 0.1))
    }
}

/// INFERRED: the position, the green, and that a container with a lock has no row; the simulator does
/// not know whether a lock was opened.
pub(super) fn append_open_hint(state: &mut LuaState, tooltip: Val, item_id: u32) -> LuaResult<()> {
    if !item_details(item_id).opens() {
        return Ok(());
    }
    let text = required_text(state, "ITEM_OPENABLE")?;
    let green = friendly_green(state);
    append_line(state, tooltip, LINE_TYPE_NONE, &text, Some(green));
    Ok(())
}

/// The description in quotes and in gold. INFERRED (clean room answer 310, A): not a second time behind the line of an
/// effect that shows it.
pub(super) fn append_description_line(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &ItemInfo,
) {
    let description = item_details(item_id).description;
    if description.is_empty() || effect_line_has_description(item_id, item) {
        return;
    }
    let lines = table_get(state, tooltip, "lines");
    let index = tooltip_line_count(state, lines) + 1;
    let gold = client_color_or_fallback(state, b"NORMAL_FONT_COLOR", (1.0, 0.82, 0.0));
    let text = format!("\"{description}\"");
    push_tooltip_line(
        state,
        lines,
        index,
        LINE_TYPE_FLAVOR_TEXT,
        &text,
        Some(gold),
        true,
    );
}

pub(super) fn required_text(state: &mut LuaState, key: &str) -> LuaResult<String> {
    global_text(state, key).ok_or_else(|| runtime_error(format!("missing global string {key}")))
}
