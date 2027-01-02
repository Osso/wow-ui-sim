//! The upgrade level, crafting quality, creator, lock, applied transmog, profession gear and refund rows of an
//! item tooltip. See `docs/specs/tooltip-item-state-rows.md`.

use super::builders::{client_color_or_fallback, format_text, item_row, tooltip_detail_color};
use super::cooldown_text::cooldown_text;
use super::item_detail_lines::required_text;
use super::item_set_lines::append_wrapped;
use super::use_requirement_lines::has_skill;
use super::{append_line, format_global_pair, format_global_text};
use crate::c_api::item_descriptor::ParsedItemLink;
use crate::c_api::item_spell::helpers::item_subclass_name;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::ItemKind;
use crate::lua_api::methods::{borrow_state, create_string, table_set};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::c_api::c_transmog_collection::illusion_catalog::ILLUSIONS;
use sim_base::item_states::{
    LockEntry, crafting_quality_atlas, item_crafting_quality, lock_of, upgrade_level,
};
use sim_base::use_requirements::SkillRequirement;
use sim_inventory::AppliedTransmog;

const LINE_TYPE_NONE: f64 = 0.0;
const LINE_TYPE_CRAFTING_QUALITY: f64 = 12.0;
const LINE_TYPE_UPGRADE_LEVEL: f64 = 32.0;
const LINE_TYPE_ERROR: f64 = 41.0;
const MODIFIER_CRAFTING_QUALITY: u8 = 38;
const LOCK_TYPE_ENCRYPTED: u32 = 20;
const ITEM_CLASS_PROFESSION: u8 = 19;
const INVENTORY_TYPE_PROFESSION_TOOL: u8 = 29;
/// The skill lines of the item subclasses of class 19, from subclass 0 on.
const PROFESSION_SKILL_LINES: [u32; 14] = [
    164, 165, 171, 182, 185, 186, 197, 202, 333, 356, 393, 755, 773, 794,
];

/// "Upgrade Level: Hero 3/6".
pub fn append_upgrade_level(
    state: &mut LuaState,
    tooltip: Val,
    bonus_lists: &[u32],
) -> LuaResult<()> {
    let Some(level) = upgrade_level(bonus_lists) else {
        return Ok(());
    };
    let (current, highest) = (f64::from(level.current), f64::from(level.highest));
    let text = if let Some((_, track)) = level.track {
        let format = required_text(state, "ITEM_UPGRADE_TOOLTIP_FORMAT_STRING")?;
        let track = create_string(state, track);
        format_text(
            state,
            &format,
            &[track, Val::Num(current), Val::Num(highest)],
        )?
    } else {
        format_global_pair(state, "ITEM_UPGRADE_TOOLTIP_FORMAT", current, highest)?
    };
    let gold = gold(state);
    let line = append_line(state, tooltip, LINE_TYPE_UPGRADE_LEVEL, &text, Some(gold));
    table_set(state, line, "currentLevel", Val::Num(current));
    table_set(state, line, "maxLevel", Val::Num(highest));
    if let Some((track, _)) = level.track {
        table_set(state, line, "trackStringID", Val::Num(f64::from(track)));
    }
    Ok(())
}

/// The quality of a crafted copy wins over that of the item.
pub fn append_crafting_quality(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    link: Option<&ParsedItemLink>,
) -> LuaResult<()> {
    let modifiers = link.map_or(&[][..], |link| &link.descriptor.modifiers);
    let crafted = modifiers
        .iter()
        .find(|modifier| modifier.key == MODIFIER_CRAFTING_QUALITY && modifier.value != 0);
    let quality = crafted
        .map(|modifier| modifier.value)
        .or_else(|| item_crafting_quality(item_id));
    let Some(atlas) = quality.and_then(crafting_quality_atlas) else {
        return Ok(());
    };
    // INFERRED: the markup of `Professions.GetChatIconMarkupForQuality`.
    let icon = format!("|A:{atlas}:17:15::1|a");
    let text = format_global_text(state, "PROFESSIONS_CRAFTING_QUALITY", &icon)?;
    let color = tooltip_detail_color(state);
    append_wrapped(state, tooltip, LINE_TYPE_CRAFTING_QUALITY, &text, color);
    Ok(())
}

/// "<Made by NAME>". Only the character of the player has a name.
pub fn append_creator(
    state: &mut LuaState,
    tooltip: Val,
    link: Option<&ParsedItemLink>,
) -> LuaResult<()> {
    let Some(link) = link else {
        return Ok(());
    };
    let creator = {
        let sim = borrow_state(state)?;
        (link.crafter_guid == sim.player.guid).then(|| sim.player.name.clone())
    };
    let Some(creator) = creator.filter(|name| !name.is_empty()) else {
        return Ok(());
    };
    let text = format_global_text(state, "ITEM_CREATED_BY", &creator)?;
    let color = tooltip_detail_color(state);
    append_line(state, tooltip, LINE_TYPE_NONE, &text, Some(color));
    Ok(())
}

/// "Locked", or "Encrypted" for a lock that needs decryption.
pub fn append_lock(state: &mut LuaState, tooltip: Val, item_id: u32) -> LuaResult<()> {
    let lock = lock_of(item_id);
    if lock.is_empty() {
        return Ok(());
    }
    let is_encrypted = lock.iter().any(|entry| {
        matches!(entry, LockEntry::Skill { lock_type, .. } if *lock_type == LOCK_TYPE_ENCRYPTED)
    });
    let key = if is_encrypted { "ENCRYPTED" } else { "LOCKED" };
    let text = required_text(state, key)?;
    let gold = gold(state);
    append_line(state, tooltip, LINE_TYPE_NONE, &text, Some(gold));
    Ok(())
}

/// "Transmogrified to:", the item whose look is shown, and the illusion.
pub fn append_applied_transmog(
    state: &mut LuaState,
    tooltip: Val,
    applied: AppliedTransmog,
) -> LuaResult<()> {
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    let color = client_color_or_fallback(state, b"TRANSMOGRIFY_COLOR", (1.0, 0.5, 1.0));
    if let Some(name) = appearance_item_name(state, applied.appearance_id)? {
        let header = required_text(state, "TRANSMOGRIFIED_HEADER")?;
        append_line(state, tooltip, LINE_TYPE_NONE, &header, Some(color));
        append_line(state, tooltip, LINE_TYPE_NONE, name, Some(color));
    }
    let second = applied.secondary_appearance_id;
    if ACTIVE == ClientProfile::WowForever && second != applied.appearance_id {
        // INFERRED: the second name that Forever can show is that of the other shoulder.
        if let Some(name) = appearance_item_name(state, second)? {
            append_line(state, tooltip, LINE_TYPE_NONE, name, Some(color));
        }
    }
    let illusion = ILLUSIONS
        .iter()
        .find(|illusion| i32::try_from(illusion.id) == Ok(applied.illusion_id));
    if let Some(illusion) = illusion {
        let text = format_global_text(state, "TRANSMOGRIFIED_ENCHANT", illusion.name)?;
        append_line(state, tooltip, LINE_TYPE_NONE, &text, Some(color));
    }
    Ok(())
}

/// The name of the item with this item appearance.
fn appearance_item_name(state: &LuaState, appearance_id: i32) -> LuaResult<Option<&'static str>> {
    let item_id = {
        let sim = borrow_state(state)?;
        let mut looks = sim.world.transmog_appearances.iter();
        let look = looks.find(|look| look.source_id == appearance_id);
        look.and_then(|look| u32::try_from(look.item_id).ok())
    };
    Ok(item_id
        .and_then(|item_id| item_row(state, item_id))
        .map(|item| item.name))
}

/// "Blacksmithing Tool" or "Blacksmithing Accessory" in the place of the slot row. False for another item.
pub fn append_profession_gear_line(
    state: &mut LuaState,
    tooltip: Val,
    kind: ItemKind,
) -> LuaResult<bool> {
    if kind.class != ITEM_CLASS_PROFESSION || !ACTIVE.shares_retail_12_api() {
        return Ok(false);
    }
    let key = if kind.inventory_type == INVENTORY_TYPE_PROFESSION_TOOL {
        "PROFESSION_TOOL_TOOLTIP_LINE"
    } else {
        "PROFESSION_ACCESSORY_TOOLTIP_LINE"
    };
    let name = item_subclass_name(kind.class.into(), kind.subclass.into());
    let text = format_global_text(state, key, name)?;
    let skill_line = PROFESSION_SKILL_LINES.get(usize::from(kind.subclass));
    let is_known = match skill_line {
        Some(&line) => has_profession(state, line, name)?,
        None => false,
    };
    let (line_type, color) = if is_known {
        (LINE_TYPE_NONE, tooltip_detail_color(state))
    } else {
        let red = client_color_or_fallback(state, b"ERROR_COLOR", (1.0, 0.13, 0.13));
        (LINE_TYPE_ERROR, red)
    };
    append_line(state, tooltip, line_type, &text, Some(color));
    Ok(true)
}

fn has_profession(state: &LuaState, line: u32, name: &'static str) -> LuaResult<bool> {
    let skill = SkillRequirement {
        line,
        rank: 0,
        name,
        is_riding: false,
    };
    Ok(has_skill(&*borrow_state(state)?, &skill))
}

/// How long the player can still give the item back. INFERRED: the time has the form of an item cooldown.
pub fn append_refund_time(state: &mut LuaState, tooltip: Val, seconds: i64) -> LuaResult<()> {
    let milliseconds = u64::try_from(seconds).unwrap_or_default() * 1000;
    let Some(text) = cooldown_text(state, "REFUND_TIME_REMAINING", milliseconds) else {
        return Ok(());
    };
    let blue = client_color_or_fallback(state, b"BATTLENET_FONT_COLOR", (0.51, 0.773, 1.0));
    append_wrapped(state, tooltip, LINE_TYPE_NONE, &text, blue);
    Ok(())
}

/// The hint of an offer that the player can buy in another amount. INFERRED: each item that stacks has it.
pub fn append_vendor_stack_hint(state: &mut LuaState, tooltip: Val, item_id: u32) -> LuaResult<()> {
    let stacks = item_row(state, item_id).is_some_and(|item| item.stackable > 1);
    if !stacks || !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    let text = required_text(state, "ITEM_VENDOR_STACK_BUY")?;
    let green = client_color_or_fallback(state, b"GREEN_FONT_COLOR", (0.1, 1.0, 0.1));
    append_line(state, tooltip, LINE_TYPE_NONE, &text, Some(green));
    Ok(())
}

fn gold(state: &mut LuaState) -> (f64, f64, f64) {
    client_color_or_fallback(state, b"NORMAL_FONT_COLOR", (1.0, 0.82, 0.0))
}
