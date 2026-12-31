//! The binding, unique, durability, class, level and description rows of an item tooltip.
//! See `docs/specs/tooltip-item-detail-rows.md`.

use super::super::LINE_TYPE_ITEM_BINDING;
use super::builders::{
    OwnedPresentation, client_color_or_fallback, format_text, push_tooltip_line,
    tooltip_detail_color,
};
use super::spell::tooltip_line_count;
use super::{append_line, global_text};
use crate::c_api::class_catalog;
use crate::c_api::item_spell::item_limits::uniqueness;
use crate::items::ItemInfo;
use crate::lua_api::methods::{borrow_state, create_string, table_get};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_data_profile::item_detail_table::{ItemDetails, item_details};

const LINE_TYPE_NONE: f64 = 0.0;
const LINE_TYPE_FLAVOR_TEXT: f64 = 37.0;
const LINE_TYPE_USAGE_REQUIREMENT: f64 = 43.0;
/// `MaxCount` of a few items that nobody can have too many of.
const NO_REAL_LIMIT: u32 = i32::MAX as u32;

/// `Enum.ItemBind`.
mod bind {
    pub const ON_ACQUIRE: u8 = 1;
    pub const ON_EQUIP: u8 = 2;
    pub const ON_USE: u8 = 3;
    pub const QUEST: u8 = 4;
    pub const TO_ACCOUNT: u8 = 7;
    pub const TO_BNET_ACCOUNT: u8 = 8;
    pub const TO_BNET_ACCOUNT_UNTIL_EQUIPPED: u8 = 9;
}

/// The binding and the unique row.
pub(super) fn append_possession_lines(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &ItemInfo,
    owned: Option<&OwnedPresentation>,
) -> LuaResult<()> {
    let color = Some(tooltip_detail_color(state));
    if let Some(key) = binding_key(item.bonding, owned.map(|owned| owned.is_equipped)) {
        let text = required_text(state, key)?;
        append_line(state, tooltip, LINE_TYPE_ITEM_BINDING, &text, color);
    }
    if let Some(text) = unique_text(state, item_id)? {
        append_line(state, tooltip, LINE_TYPE_NONE, &text, color);
    }
    Ok(())
}

/// `equipped` is `None` for an item that nobody owns, for example a link. INFERRED: an owned item
/// is bound when its rule says so, because no bound state is modeled.
fn binding_key(bonding: u8, equipped: Option<bool>) -> Option<&'static str> {
    let is_owned = equipped.is_some();
    let is_equipped = equipped == Some(true);
    Some(match bonding {
        bind::ON_ACQUIRE if is_owned => "ITEM_SOULBOUND",
        bind::ON_EQUIP | bind::TO_BNET_ACCOUNT_UNTIL_EQUIPPED if is_equipped => "ITEM_SOULBOUND",
        bind::ON_ACQUIRE => "ITEM_BIND_ON_PICKUP",
        bind::ON_EQUIP => "ITEM_BIND_ON_EQUIP",
        bind::ON_USE => "ITEM_BIND_ON_USE",
        bind::QUEST => "ITEM_BIND_QUEST",
        bind::TO_ACCOUNT if is_owned => "ITEM_ACCOUNTBOUND",
        bind::TO_ACCOUNT => "ITEM_BIND_TO_ACCOUNT",
        bind::TO_BNET_ACCOUNT if is_owned => "ITEM_BNETACCOUNTBOUND",
        bind::TO_BNET_ACCOUNT => "ITEM_BIND_TO_BNETACCOUNT",
        bind::TO_BNET_ACCOUNT_UNTIL_EQUIPPED if is_owned => "ITEM_ACCOUNTBOUND_UNTIL_EQUIP",
        bind::TO_BNET_ACCOUNT_UNTIL_EQUIPPED => "ITEM_BIND_TO_ACCOUNT_UNTIL_EQUIP",
        _ => return None,
    })
}

/// INFERRED: one row, the strictest rule first.
fn unique_text(state: &mut LuaState, item_id: u32) -> LuaResult<Option<String>> {
    let max_count = item_details(item_id).max_count;
    let (is_unique_equipped, category) = uniqueness(item_id);
    let text = if max_count == 1 {
        required_text(state, "ITEM_UNIQUE")?
    } else if max_count > 1 && max_count != NO_REAL_LIMIT {
        super::format_global_numeric(state, "ITEM_UNIQUE_MULTIPLE", f64::from(max_count))?
    } else if let Some(&(_, quantity, name, only_equipped)) = category {
        // The names of the strings do not say it: the second one is the text for equipped items.
        let key = if only_equipped {
            "ITEM_LIMIT_CATEGORY_MULTIPLE"
        } else {
            "ITEM_LIMIT_CATEGORY"
        };
        let format = required_text(state, key)?;
        let name = create_string(state, name);
        format_text(state, &format, &[name, Val::Num(f64::from(quantity))])?
    } else if is_unique_equipped {
        required_text(state, "ITEM_UNIQUE_EQUIPPABLE")?
    } else {
        return Ok(None);
    };
    Ok(Some(text))
}

/// The durability, the classes and the level.
pub(super) fn append_requirement_lines(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &ItemInfo,
    owned: Option<&OwnedPresentation>,
) -> LuaResult<()> {
    let details = item_details(item_id);
    append_durability_line(state, tooltip, &details, owned)?;
    append_classes_line(state, tooltip, details.class_mask)?;
    append_level_line(state, tooltip, u32::from(item.required_level))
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
    let format = required_text(state, "DURABILITY_TEMPLATE")?;
    let values = [current, maximum].map(|value| Val::Num(f64::from(value)));
    let text = format_text(state, &format, &values)?;
    let color = Some(tooltip_detail_color(state));
    append_line(state, tooltip, LINE_TYPE_NONE, &text, color);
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

/// INFERRED: level 1 is no requirement.
fn append_level_line(state: &mut LuaState, tooltip: Val, level: u32) -> LuaResult<()> {
    if level <= 1 {
        return Ok(());
    }
    let is_met = i64::from(borrow_state(state)?.player.level) >= i64::from(level);
    let text = super::format_global_numeric(state, "ITEM_MIN_LEVEL", f64::from(level))?;
    append_requirement(state, tooltip, &text, is_met);
    Ok(())
}

fn append_requirement(state: &mut LuaState, tooltip: Val, text: &str, is_met: bool) {
    let color = if is_met {
        tooltip_detail_color(state)
    } else {
        client_color_or_fallback(state, b"RED_FONT_COLOR", (1.0, 0.1, 0.1))
    };
    append_line(
        state,
        tooltip,
        LINE_TYPE_USAGE_REQUIREMENT,
        text,
        Some(color),
    );
}

/// The description in quotes and in gold.
pub(super) fn append_description_line(state: &mut LuaState, tooltip: Val, item_id: u32) {
    let description = item_details(item_id).description;
    if description.is_empty() {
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

fn required_text(state: &mut LuaState, key: &str) -> LuaResult<String> {
    global_text(state, key).ok_or_else(|| runtime_error(format!("missing global string {key}")))
}
