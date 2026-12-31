//! The tooltip of an aura. INFERRED from public tooltips of Retail, Mists and Era: the name with the
//! dispel type on its right, the aura text, then the time that is left. See
//! `docs/specs/tooltip-aura-lines.md`.

use super::super::{LINE_TYPE_SPELL_DESCRIPTION, LINE_TYPE_SPELL_NAME, TOOLTIP_TYPE_UNIT_AURA};
use super::builders::{empty_tooltip, stamp_data_instance, tooltip_detail_color};
use super::cooldown_text::time_left_text;
use super::{append_line, append_line_with_right};
use crate::lua_api::game_data::AuraInfo;
use crate::lua_api::globals::group_queries::unit_name_for;
use crate::lua_api::methods::{borrow_state, table_set};
use crate::lua_api::script_helpers::collect_lua_error;
use crate::lua_api::state::SimState;
use crate::spell_description_resolver::{ShownAura, resolve_aura_description};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn tooltip_for_unit_aura(state: &mut LuaState, aura: Option<AuraInfo>) -> Val {
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_UNIT_AURA);
    let Some(aura) = aura else {
        return tooltip;
    };
    let saved_top = state.top;
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let dispel_type = aura.dispel_type.as_deref();
    append_line_with_right(
        state,
        tooltip,
        LINE_TYPE_SPELL_NAME,
        &aura.name,
        None,
        dispel_type,
        None,
    );
    append_description(state, tooltip, &aura);
    if let Err(error) = append_time_left(state, tooltip, &aura) {
        collect_lua_error(state, &format!("aura tooltip: {error}"));
    }
    state.top = saved_top;
    tooltip
}

fn append_description(state: &mut LuaState, tooltip: Val, aura: &AuraInfo) {
    let caster_name = unit_name_for(state, &aura.source_unit)
        .ok()
        .flatten()
        .unwrap_or_default();
    let description = borrow_state(state)
        .map(|sim| shown_aura_description(&sim, aura, &caster_name))
        .unwrap_or_default();
    if description.is_empty() {
        return;
    }
    let color = Some(tooltip_detail_color(state));
    let line = append_line(
        state,
        tooltip,
        LINE_TYPE_SPELL_DESCRIPTION,
        &description,
        color,
    );
    table_set(state, line, "wrapText", Val::Bool(true));
}

fn shown_aura_description(sim: &SimState, aura: &AuraInfo, caster_name: &str) -> String {
    let input = sim.aura_tooltip_inputs.get(&aura.aura_instance_id);
    let shown = ShownAura {
        spell_id: aura.spell_id as u32,
        caster: &aura.source_unit,
        caster_name,
        points: input.and_then(|input| input.points.as_deref()),
    };
    resolve_aura_description(sim, shown)
}

/// An aura without an end has no such row. UNKNOWN: the line type (asked in clean room request 582).
fn append_time_left(state: &mut LuaState, tooltip: Val, aura: &AuraInfo) -> LuaResult<()> {
    let now = borrow_state(state)?.clock_elapsed().as_secs_f64();
    let seconds = aura.expiration_time - now;
    if aura.duration <= 0.0 || seconds <= 0.0 {
        return Ok(());
    }
    let text = time_left_text(state, "SPELL_TIME_REMAINING", seconds)?;
    append_line(state, tooltip, LINE_TYPE_SPELL_NAME, &text, None);
    Ok(())
}
