//! The duration, specialization, level, profession, disenchant, PvP level, socket, random enchantment
//! and legacy rows of an item tooltip. VERIFIED texts, colors and conditions (clean-room answer 708). See
//! `docs/specs/tooltip-item-condition-rows.md`.

use super::builders::{
    ItemSource, client_color_or_fallback, format_text, friendly_green, push_plain_line,
    tooltip_detail_color,
};
use super::item_detail_lines::{append_requirement, condition_color, required_text};
use super::item_set_lines::append_wrapped;
use super::spell::tooltip_line_count;
use super::use_requirement_lines::{named_text, skill_rank};
use super::{append_line, format_global_numeric};
use crate::artifacts::{is_disabled_artifact, required_specialization};
use crate::c_api::item_descriptor::ParsedItemLink;
use crate::c_api::item_spell::item_spec::other_specializations;
use crate::client_profile::ACTIVE;
use crate::items::ItemInfo;
use crate::lua_api::globals::combat_verbs::targeting_cursor::waiting_spell;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, table_get, table_set,
};
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_base::c_api::item_descriptor::scaling::spell_level_range;
use sim_base::c_api::item_descriptor::tables::item_content_tuning;
use sim_base::c_api::item_descriptor::{TooltipTraits, tooltip_traits};
use sim_base::item_states::{DisenchantKey, duration_of, has_disenchant_loot, is_disenchant_spell};
use sim_base::specializations::spec_by_id;
use sim_base::spell_description_resolver::conditions::active_specialization;
use sim_base::use_requirements::SkillRequirement;
use sim_data_profile::item_detail_table::{ItemDetails, item_details};

const LINE_TYPE_NONE: f64 = 0.0;
const REQUIREMENT_LEVEL: f64 = 5.0;
const REQUIREMENT_SPECIALIZATION: f64 = 13.0;
const QUALITY_HEIRLOOM: u8 = 7;
const BINDS_WHEN_EQUIPPED: u8 = 2;
const BINDS_TO_QUEST: u8 = 4;
/// The modifier of an item link for the level of the character that the item scales to.
const MODIFIER_LEVEL: u8 = 9;

/// INFERRED: an owned item has its full duration; the simulator has no time when it ends.
pub fn append_duration(state: &mut LuaState, tooltip: Val, item_id: u32) -> LuaResult<()> {
    const MINUTE: u32 = 60;
    const HOUR: u32 = 60 * MINUTE;
    const DAY: u32 = 24 * HOUR;
    let Some(seconds) = duration_of(item_id) else {
        return Ok(());
    };
    let (key, unit) = match seconds {
        0..=90 => ("ITEM_DURATION_SEC", 1),
        91..=5_400 => ("ITEM_DURATION_MIN", MINUTE),
        5_401..=129_600 => ("ITEM_DURATION_HOURS", HOUR),
        _ => ("ITEM_DURATION_DAYS", DAY),
    };
    let text = format_global_numeric(state, key, f64::from(seconds.div_ceil(unit)))?;
    let color = tooltip_detail_color(state);
    append_line(state, tooltip, LINE_TYPE_NONE, &text, Some(color));
    Ok(())
}

/// The specialization of an artifact, when the player has another one.
pub fn append_artifact_specialization(
    state: &mut LuaState,
    tooltip: Val,
    item: &ItemInfo,
) -> LuaResult<()> {
    let Some(needed) = required_specialization(item.artifact_id).and_then(spec_by_id) else {
        return Ok(());
    };
    let active = active_specialization(&*borrow_state(state)?).map(|spec| spec.id);
    if active == Some(needed.id) {
        return Ok(());
    }
    let text = named_text(state, "ITEM_REQ_SPECIALIZATION", needed.name, None)?;
    let line = append_requirement(state, tooltip, &text, false);
    let kind = Val::Num(REQUIREMENT_SPECIALIZATION);
    table_set(state, line, "requirementType", kind);
    table_set(state, line, "usable", Val::Bool(false));
    table_set(state, line, "specID", Val::Num(f64::from(needed.id)));
    Ok(())
}

/// The level that the item needs, or the levels that an heirloom scales with.
pub fn append_level_requirement(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &ItemInfo,
    link: Option<&ParsedItemLink>,
) -> LuaResult<()> {
    let (range, player_level) = {
        let sim = borrow_state(state)?;
        (scaling_range(&sim, item_id, item), sim.player.level)
    };
    if let Some(range) = range {
        return append_level_range(
            state,
            tooltip,
            range,
            scaling_level(link, range, player_level),
        );
    }
    let level = i32::from(item.required_level);
    let is_met = player_level >= level;
    let hides_met = ACTIVE.uses_retail_model()
        && item.quality != QUALITY_HEIRLOOM
        && item.bonding != BINDS_WHEN_EQUIPPED;
    // VERIFIED (clean room answer 587): level 1 is no requirement.
    if level <= 1 || (is_met && hides_met) {
        return Ok(());
    }
    let text = format_global_numeric(state, "ITEM_MIN_LEVEL", f64::from(level))?;
    let line = append_requirement(state, tooltip, &text, is_met);
    if ACTIVE.shares_retail_12_api() {
        set_level_fields(state, line, level);
    }
    Ok(())
}

fn set_level_fields(state: &mut LuaState, line: Val, level: i32) {
    let kind = Val::Num(REQUIREMENT_LEVEL);
    table_set(state, line, "requirementType", kind);
    table_set(state, line, "level", Val::Num(f64::from(level)));
}

/// The lowest and the highest level of an heirloom. The content tuning data is of Retail and PTR.
fn scaling_range(sim: &SimState, item_id: u32, item: &ItemInfo) -> Option<(i32, i32)> {
    if item.quality != QUALITY_HEIRLOOM || !ACTIVE.uses_retail_model() {
        return None;
    }
    let expansion = sim.player_expansion_level;
    let expansion = expansion.min(ACTIVE.current_expansion_level());
    let (lowest, highest) = spell_level_range(item_content_tuning(item_id), expansion)?;
    Some((lowest.max(1), highest))
}

/// The level in the link, else that of the player.
fn scaling_level(
    link: Option<&ParsedItemLink>,
    (lowest, highest): (i32, i32),
    player_level: i32,
) -> i32 {
    let Some(link) = link else {
        return player_level;
    };
    let modifier = link.descriptor.modifier(MODIFIER_LEVEL) as i32;
    let link_level = link.link_level as i32;
    match (modifier, link_level) {
        (0, 0) => player_level,
        (0, level) => level.min(highest).max(lowest),
        (level, _) => level,
    }
}

/// The highest level does not change the color.
fn append_level_range(
    state: &mut LuaState,
    tooltip: Val,
    (lowest, highest): (i32, i32),
    current: i32,
) -> LuaResult<()> {
    let is_met = borrow_state(state)?.player.level >= lowest;
    let format = required_text(state, "ITEM_LEVEL_RANGE_CURRENT")?;
    let values = [lowest, highest, current].map(|level| Val::Num(f64::from(level)));
    let text = format_text(state, &format, &values)?;
    let line = append_requirement(state, tooltip, &text, is_met);
    set_level_fields(state, line, lowest);
    table_set(state, line, "maxLevel", Val::Num(f64::from(highest)));
    Ok(())
}

/// What a jewelcrafter or a scribe makes of the item. Only a player with the profession sees it.
pub fn append_profession_use(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    skill: Option<&SkillRequirement>,
) -> LuaResult<()> {
    let details = item_details(item_id);
    let key = if details.is_prospectable() {
        "ITEM_PROSPECTABLE"
    } else if details.is_millable() {
        "ITEM_MILLABLE"
    } else {
        return Ok(());
    };
    let Some(skill) = skill else {
        return Ok(());
    };
    let rank = skill_rank(&*borrow_state(state)?, skill).unwrap_or(0);
    if rank <= 0 {
        return Ok(());
    }
    let color = condition_color(state, i64::from(rank) >= i64::from(skill.rank));
    append_text(state, tooltip, key, color)
}

/// Whether the disenchant spell that waits for an item takes this one.
///
/// Each row of the disenchant loot of the clients needs the rank 0, so that the text with a rank does not exist.
pub fn append_disenchant_hint(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &ItemInfo,
    link: Option<&ParsedItemLink>,
) -> LuaResult<()> {
    if !waiting_spell(state)?.is_some_and(is_disenchant_spell) {
        return Ok(());
    }
    let is_freed = link_traits(state, item, link)?.frees_disenchant;
    if is_disenchantable(&item_details(item_id), item, is_freed) {
        let color = client_color_or_fallback(state, b"CONTEXT_FEEDBACK_COLOR", (0.53, 0.67, 1.0));
        append_text(state, tooltip, "ITEM_DISENCHANT_ANY_SKILL", color)
    } else {
        let color = condition_color(state, false);
        append_text(state, tooltip, "ITEM_DISENCHANT_NOT_DISENCHANTABLE", color)
    }
}

/// INFERRED: the three columns that the client rejects are the instance and the zones of an item.
fn is_disenchantable(details: &ItemDetails, item: &ItemInfo, is_freed: bool) -> bool {
    if details.is_never_disenchanted() {
        return false;
    }
    let is_excluded = details.is_conjured()
        || details.belongs_to_place()
        || item.bonding == BINDS_TO_QUEST
        || item.stackable > 1;
    let has_loot = !is_excluded && (is_freed || has_disenchant_loot(&disenchant_key(item)));
    has_loot || details.is_always_disenchanted()
}

fn disenchant_key(item: &ItemInfo) -> DisenchantKey {
    DisenchantKey {
        class: item.item_class.unwrap_or_default(),
        subclass: item.item_subclass.unwrap_or_default(),
        quality: item.quality,
        item_level: item.item_level,
        expansion: item.expansion_id,
    }
}

fn link_traits(
    state: &LuaState,
    item: &ItemInfo,
    link: Option<&ParsedItemLink>,
) -> LuaResult<TooltipTraits> {
    let Some(link) = link else {
        return Ok(TooltipTraits::default());
    };
    tooltip_traits(&*borrow_state(state)?, link, item).map_err(runtime_error)
}

/// The item level in PvP, with an empty row behind it.
pub fn append_pvp_item_level(
    state: &mut LuaState,
    tooltip: Val,
    item: &ItemInfo,
    link: Option<&ParsedItemLink>,
) -> LuaResult<()> {
    let Some(level) = link_traits(state, item, link)?.pvp_item_level else {
        return Ok(());
    };
    let text = format_global_numeric(state, "PVP_ITEM_LEVEL_TOOLTIP", f64::from(level))?;
    let green = friendly_green(state);
    append_wrapped(state, tooltip, LINE_TYPE_NONE, &text, green);
    append_empty_row(state, tooltip);
    Ok(())
}

/// A click with the modifier key opens the sockets of an item that the player has.
pub fn append_socket_hint(
    state: &mut LuaState,
    tooltip: Val,
    item: &ItemInfo,
    source: ItemSource<'_>,
) -> LuaResult<()> {
    let is_offered = ACTIVE.shares_retail_12_api()
        && source.owned().is_some()
        && item.artifact_id == 0
        && !source.sockets(item).is_empty();
    if !is_offered {
        return Ok(());
    }
    let green = friendly_green(state);
    append_text(state, tooltip, "ITEM_SOCKETABLE", green)
}

/// A copy has the row only while its stats are not chosen.
pub fn append_random_enchantment(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &ItemInfo,
    source: ItemSource<'_>,
) -> LuaResult<()> {
    if !item_details(item_id).has_random_stats() {
        return Ok(());
    }
    let is_open = matches!(source, ItemSource::Catalog | ItemSource::Quest)
        || link_traits(state, item, source.link())?.has_random_stats;
    if !is_open {
        return Ok(());
    }
    let green = friendly_green(state);
    append_text(state, tooltip, "ITEM_RANDOM_ENCHANT", green)
}

/// The effects of some old items and of disabled artifacts do not work any more.
pub fn append_inactive_effects(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &ItemInfo,
) -> LuaResult<()> {
    if !item_details(item_id).has_inactive_effects() && !is_disabled_artifact(item.artifact_id) {
        return Ok(());
    }
    let text = required_text(state, "ITEM_LEGACY_INACTIVE_EFFECTS")?;
    let color = client_color_or_fallback(state, b"ITEM_WOW_TOKEN_COLOR", (0.0, 0.8, 1.0));
    append_wrapped(state, tooltip, LINE_TYPE_NONE, &text, color);
    Ok(())
}

/// For which other specializations of the player's class a quest item is. VERIFIED (clean-room answer 711):
/// no other source has the row.
pub fn append_other_specializations(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    source: ItemSource<'_>,
) -> LuaResult<()> {
    if !matches!(source, ItemSource::Quest) {
        return Ok(());
    }
    let names = other_specializations(&mut *borrow_state_mut(state)?, item_id);
    let text = match names.split_last() {
        None => return Ok(()),
        Some((only, [])) => named_text(state, "FOR_SPECIALIZATION", only, None)?,
        Some((last, leading)) => {
            let leading = leading.join(&required_text(state, "LIST_DELIMITER")?);
            let format = required_text(state, "FOR_OR_SPECIALIZATIONS")?;
            let values = [&leading, *last].map(|name| create_string(state, name));
            format_text(state, &format, &values)?
        }
    };
    append_empty_row(state, tooltip);
    let gold = client_color_or_fallback(state, b"NORMAL_FONT_COLOR", (1.0, 0.82, 0.0));
    append_wrapped(state, tooltip, LINE_TYPE_NONE, &text, gold);
    Ok(())
}

fn append_empty_row(state: &mut LuaState, tooltip: Val) {
    let lines = table_get(state, tooltip, "lines");
    let next = tooltip_line_count(state, lines) + 1;
    push_plain_line(state, lines, next, " ");
}

fn append_text(
    state: &mut LuaState,
    tooltip: Val,
    key: &str,
    color: (f64, f64, f64),
) -> LuaResult<()> {
    let text = required_text(state, key)?;
    append_line(state, tooltip, LINE_TYPE_NONE, &text, Some(color));
    Ok(())
}
