//! The upgrade level, crafting quality, creator, lock, applied transmog, profession gear and refund rows of an
//! item tooltip. See `docs/specs/tooltip-item-state-rows.md`.

use super::builders::{client_color_or_fallback, format_text, item_row, tooltip_detail_color};
use super::cooldown_text::time_left_text;
use super::item_detail_lines::required_text;
use super::item_set_lines::append_wrapped;
use super::use_requirement_lines::{has_skill, named_text};
use super::{append_line, format_global_numeric, format_global_pair, format_global_text};
use crate::c_api::item_descriptor::ParsedItemLink;
use crate::c_api::item_spell::helpers::item_subclass_name;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::ItemKind;
use crate::lua_api::methods::{borrow_state, create_string, table_set};
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::atlas::ATLAS_DB;
use sim_base::item_states::{
    LockEntry, crafting_quality_atlas, item_crafting_quality, lock_of, upgrade_level,
};
use sim_base::lua_api::globals::real::merchant_purchases::bag_item_count;
use sim_base::lua_api::globals::spellbook_data::player_knows_spell;
use sim_base::use_requirements::SkillRequirement;
use sim_inventory::AppliedTransmog;

const LINE_TYPE_NONE: f64 = 0.0;
const LINE_TYPE_CRAFTING_QUALITY: f64 = 12.0;
const LINE_TYPE_UPGRADE_LEVEL: f64 = 32.0;
const LINE_TYPE_ERROR: f64 = 41.0;
const MODIFIER_CRAFTING_QUALITY: u8 = 38;
const LOCK_TYPE_ENCRYPTED: u32 = 20;
/// The skill lines of the lock types that items have: lockpicking, inscription and enchanting.
const LOCK_SKILL_LINES: [(u32, u32); 3] = [(1, 633), (20, 773), (169, 333)];
const PICK_LOCK: u32 = 1804;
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
    let key = atlas.to_ascii_lowercase();
    let size = ATLAS_DB.get(key.as_str());
    let (width, height) = size.map_or((0, 0), |info| (info.width as u32, info.height as u32));
    let icon = format!("|A:{atlas}:{height}:{width}:0:-1|a");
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

/// "Locked" or "Encrypted", and what opens the lock.
pub fn append_lock(state: &mut LuaState, tooltip: Val, item_id: u32) -> LuaResult<()> {
    let lock = lock_of(item_id);
    if lock.is_empty() {
        return Ok(());
    }
    let is_encrypted = lock.iter().any(|entry| {
        matches!(entry, LockEntry::Skill { lock_type, .. } if *lock_type == LOCK_TYPE_ENCRYPTED)
    });
    // INFERRED: a slot without a rank, for example "Open", names no requirement.
    let needed = lock
        .iter()
        .find(|entry| !matches!(entry, LockEntry::Skill { rank: 0, .. }));
    let can_open = match needed {
        Some(entry) => can_open(&*borrow_state(state)?, entry),
        None => false,
    };
    let key = if is_encrypted { "ENCRYPTED" } else { "LOCKED" };
    let heading = required_text(state, key)?;
    append_difficulty(state, tooltip, &heading, can_open);
    match needed {
        Some(LockEntry::Item { name, .. }) => {
            let text = format_global_text(state, "LOCKED_WITH_ITEM", name)?;
            let color = tooltip_detail_color(state);
            append_line(state, tooltip, LINE_TYPE_NONE, &text, Some(color));
        }
        Some(LockEntry::Skill { rank, name, .. }) => {
            let text = named_text(state, "ITEM_MIN_SKILL", name, Some(*rank))?;
            append_difficulty(state, tooltip, &text, can_open);
        }
        None => {}
    }
    Ok(())
}

fn can_open(sim: &SimState, entry: &LockEntry) -> bool {
    let (line, rank, name) = match *entry {
        LockEntry::Item { id, .. } => return bag_item_count(sim, id) > 0,
        // Retail has no lockpicking rank. INFERRED: a player who has the spell opens each lock.
        LockEntry::Skill { lock_type: 1, .. } if ACTIVE.uses_retail_model() => {
            return player_knows_spell(sim, PICK_LOCK);
        }
        LockEntry::Skill {
            lock_type,
            rank,
            name,
        } => {
            let lines = LOCK_SKILL_LINES.iter();
            let line = lines.copied().find(|(kind, _)| *kind == lock_type);
            (line.map_or(0, |(_, line)| line), rank, name)
        }
    };
    let skill = SkillRequirement {
        line,
        rank,
        name,
        is_riding: false,
    };
    has_skill(sim, &skill)
}

/// INFERRED: the color of a lock that the player can open is that of an easy one.
fn append_difficulty(state: &mut LuaState, tooltip: Val, text: &str, can_open: bool) {
    let (line_type, color) = if can_open {
        let green = client_color_or_fallback(state, b"EASY_DIFFICULTY_COLOR", (0.25, 0.75, 0.25));
        (LINE_TYPE_NONE, green)
    } else {
        let red =
            client_color_or_fallback(state, b"IMPOSSIBLE_DIFFICULTY_COLOR", (1.0, 0.13, 0.13));
        (LINE_TYPE_ERROR, red)
    };
    append_line(state, tooltip, line_type, text, Some(color));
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
    if let Some(name) = illusion_name(applied.illusion_id) {
        let text = format_global_text(state, "TRANSMOGRIFIED_ENCHANT", name)?;
        append_line(state, tooltip, LINE_TYPE_NONE, &text, Some(color));
    }
    Ok(())
}

#[cfg(feature = "retail-12-0-5")]
fn illusion_name(id: i32) -> Option<&'static str> {
    use sim_base::c_api::c_transmog_collection::illusion_catalog::ILLUSIONS;
    let mut illusions = ILLUSIONS.iter();
    let illusion = illusions.find(|illusion| i32::try_from(illusion.id) == Ok(id))?;
    Some(illusion.name)
}

/// Only Retail and PTR have a catalog of illusions.
#[cfg(not(feature = "retail-12-0-5"))]
fn illusion_name(_id: i32) -> Option<&'static str> {
    None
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

/// How long the player can still give the item back.
pub fn append_refund_time(state: &mut LuaState, tooltip: Val, seconds: i64) -> LuaResult<()> {
    let time = timer_text(state, seconds)?;
    let text = format_global_text(state, "REFUND_TIME_REMAINING", &time)?;
    let blue = client_color_or_fallback(state, b"REFUND_TOOLTIP_COLOR", (0.0, 0.8, 1.0));
    append_wrapped(state, tooltip, LINE_TYPE_NONE, &text, blue);
    Ok(())
}

/// Hours and minutes from 3660 seconds on, else one unit. INFERRED: the global strings of the two units.
fn timer_text(state: &mut LuaState, seconds: i64) -> LuaResult<String> {
    const HOUR_AND_MINUTE: i64 = 3660;
    if seconds < HOUR_AND_MINUTE {
        return time_left_text(state, "INT_SPELL_DURATION", seconds as f64);
    }
    let (hours, minutes) = (seconds / 3600, seconds % 3600 / 60);
    let hours = format_global_numeric(state, "INT_SPELL_DURATION_HOURS", hours as f64)?;
    let minutes = format_global_numeric(state, "INT_SPELL_DURATION_MIN", minutes as f64)?;
    let delimiter = required_text(state, "TIME_UNIT_DELIMITER")?;
    Ok(format!("{hours}{delimiter}{minutes}"))
}

fn gold(state: &mut LuaState) -> (f64, f64, f64) {
    client_color_or_fallback(state, b"NORMAL_FONT_COLOR", (1.0, 0.82, 0.0))
}
