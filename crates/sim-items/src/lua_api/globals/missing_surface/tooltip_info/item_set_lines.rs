//! The set block of an item tooltip. See `docs/specs/tooltip-item-set-block.md`.

use super::append_line;
use super::builders::{client_color_or_fallback, format_text, push_tooltip_line};
use super::item_detail_lines::{append_requirement, required_text};
use super::spell::tooltip_line_count;
use super::use_requirement_lines::skill_text;
use crate::items;
use crate::lua_api::SimState;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::table_get;
use crate::use_requirements::SkillRequirement;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const LINE_TYPE_NONE: f64 = 0.0;
const LINE_TYPE_BLANK: f64 = 1.0;
const CHEST: u8 = 5;
const ROBE: u8 = 20;

type Color = (f64, f64, f64);

pub struct ShownSet {
    pub name: &'static str,
    pub is_legacy: bool,
    /// The needed skill, and whether the player has it.
    pub skill: Option<(SkillRequirement, bool)>,
    /// Name, and whether the player wears the piece.
    pub pieces: Vec<(&'static str, bool)>,
    /// Text and number of pieces.
    pub bonuses: Vec<(String, u16)>,
    /// All bonuses belong to other specializations.
    pub lacks_specialization: bool,
}

/// INFERRED: a worn item of the set counts as the listed piece of its slot, so each variant of a
/// piece counts. Each worn item counts one time.
pub fn shown_pieces(sim: &SimState, set_id: u32, pieces: &[u32]) -> Vec<(&'static str, bool)> {
    let equipped = sim.player.equipped_items.values();
    let worn: Vec<_> = equipped.map(|item| item.item_id).collect();
    let is_variant = |id: &&u32| items::item_set(**id) == set_id && !pieces.contains(id);
    let mut variant_slots: Vec<_> = worn
        .iter()
        .filter(is_variant)
        .filter_map(|&id| slot_type(sim, id))
        .collect();
    let mut takes_variant = |id| {
        let slot = slot_type(sim, id);
        let place = variant_slots.iter().position(|&worn| Some(worn) == slot);
        place
            .map(|place| variant_slots.swap_remove(place))
            .is_some()
    };
    let listed = pieces
        .iter()
        .filter_map(|&id| Some((id, sim.item_info(id)?)));
    listed
        .map(|(id, info)| (info.name, worn.contains(&id) || takes_variant(id)))
        .collect()
}

fn slot_type(sim: &SimState, item_id: u32) -> Option<u8> {
    let slot = sim.item_info(item_id)?.inventory_type;
    Some(if slot == ROBE { CHEST } else { slot })
}

/// The name of the set, and the skill that it needs.
pub fn append_title(
    state: &mut LuaState,
    tooltip: Val,
    set: &ShownSet,
    worn: usize,
) -> LuaResult<()> {
    let gold = client_color_or_fallback(state, b"NORMAL_FONT_COLOR", (1.0, 0.82, 0.0));
    let format = required_text(state, "ITEM_SET_NAME")?;
    let name = create_string(state, set.name);
    let counts = [worn, set.pieces.len()].map(|count| Val::Num(count as f64));
    let title = format_text(state, &format, &[name, counts[0], counts[1]])?;
    append_line(state, tooltip, LINE_TYPE_BLANK, " ", None);
    append_line(state, tooltip, LINE_TYPE_NONE, &title, Some(gold));
    if let Some((skill, is_met)) = &set.skill {
        let text = skill_text(state, skill, ["ITEM_REQ_SKILL", "ITEM_MIN_SKILL"])?;
        append_requirement(state, tooltip, &text, *is_met);
    }
    Ok(())
}

pub fn append_pieces(state: &mut LuaState, tooltip: Val, set: &ShownSet) {
    let yellow = client_color_or_fallback(state, b"SET_ITEM_COLOR", (1.0, 1.0, 0.59));
    let gray = disabled_color(state);
    for (name, is_worn) in &set.pieces {
        let color = if *is_worn { yellow } else { gray };
        append_line(
            state,
            tooltip,
            LINE_TYPE_NONE,
            &format!("  {name}"),
            Some(color),
        );
    }
}

pub fn append_bonuses(
    state: &mut LuaState,
    tooltip: Val,
    set: &ShownSet,
    worn: usize,
) -> LuaResult<()> {
    if set.bonuses.is_empty() && !set.lacks_specialization {
        return Ok(());
    }
    append_line(state, tooltip, LINE_TYPE_BLANK, " ", None);
    let gray = disabled_color(state);
    if set.is_legacy {
        let text = required_text(state, "ITEM_SET_LEGACY_INACTIVE_BONUS")?;
        append_wrapped(state, tooltip, LINE_TYPE_NONE, &text, gray);
    }
    if set.lacks_specialization {
        let text = required_text(state, "ITEM_SET_BONUS_NO_VALID_SPEC")?;
        append_wrapped(state, tooltip, LINE_TYPE_NONE, &text, gray);
    }
    for (text, pieces) in &set.bonuses {
        let is_active = !set.is_legacy && worn >= usize::from(*pieces);
        append_bonus(state, tooltip, (text, *pieces), is_active)?;
    }
    Ok(())
}

/// VERIFIED (clean room answer 591): the strings, and the green on Retail. INFERRED: the gray.
fn append_bonus(
    state: &mut LuaState,
    tooltip: Val,
    (text, pieces): (&str, u16),
    is_active: bool,
) -> LuaResult<()> {
    let (key, color) = if is_active {
        let green = client_color_or_fallback(state, b"FRIENDLY_STATUS_COLOR", (0.0, 1.0, 0.0));
        ("ITEM_SET_BONUS", green)
    } else {
        ("ITEM_SET_BONUS_GRAY", disabled_color(state))
    };
    let format = required_text(state, key)?;
    let text = create_string(state, text);
    let arguments = [Val::Num(f64::from(pieces)), text];
    let line = format_text(state, &format, &arguments[usize::from(is_active)..])?;
    append_wrapped(state, tooltip, LINE_TYPE_NONE, &line, color);
    Ok(())
}

pub(super) fn append_wrapped(
    state: &mut LuaState,
    tooltip: Val,
    line_type: f64,
    text: &str,
    color: Color,
) {
    let lines = table_get(state, tooltip, "lines");
    let index = tooltip_line_count(state, lines) + 1;
    push_tooltip_line(state, lines, index, line_type, text, Some(color), true);
}

fn disabled_color(state: &mut LuaState) -> Color {
    client_color_or_fallback(state, b"DISABLED_FONT_COLOR", (0.5, 0.5, 0.5))
}
