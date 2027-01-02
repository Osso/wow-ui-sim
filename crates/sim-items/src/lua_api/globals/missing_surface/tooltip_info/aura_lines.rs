use super::append_line;
use super::builders::format_text;
use super::cooldown_text::time_left_text;
use super::item_detail_lines::required_text;
use crate::client_profile::ACTIVE;
use crate::lua_api::game_data::AuraInfo;
use crate::lua_api::methods::{borrow_state, create_string, table_set};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::unit_misc::existing_guid_for_unit;

/// The name, the aura text and the time have no type of their own.
pub const LINE_TYPE_NONE: f64 = 0.0;
const LINE_TYPE_CASTER: f64 = 51.0;

/// The player switches this row on with a console variable. A caster that is gone has no row.
pub fn append_caster(
    state: &mut LuaState,
    tooltip: Val,
    aura: &AuraInfo,
    caster_name: &str,
) -> LuaResult<()> {
    let guid = {
        let sim = borrow_state(state)?;
        if !sim.cvars.get_bool("tooltipShowAuraCasterNames") {
            return Ok(());
        }
        existing_guid_for_unit(&sim, &aura.source_unit)
    };
    let Some(guid) = guid else {
        return Ok(());
    };
    let format = required_text(state, "AURA_CAST_BY")?;
    let name = create_string(state, caster_name);
    let text = format_text(state, &format, &[name])?;
    let line = append_line(state, tooltip, LINE_TYPE_CASTER, &text, None);
    let guid = create_string(state, &guid);
    table_set(state, line, "casterGUID", guid);
    Ok(())
}

/// An aura without an end has no such row; one past its end shows no time left.
pub fn append_time_left(state: &mut LuaState, tooltip: Val, aura: &AuraInfo) -> LuaResult<()> {
    let now = borrow_state(state)?.clock_elapsed().as_secs_f64();
    if aura.duration <= 0.0 {
        return Ok(());
    }
    let seconds = shown_seconds((aura.expiration_time - now).max(0.0));
    let text = time_left_text(state, "SPELL_TIME_REMAINING", seconds)?;
    append_line(state, tooltip, LINE_TYPE_NONE, &text, None);
    Ok(())
}

/// The last minute of an aura counts full seconds on Retail, PTR and Forever. Mists, and all longer
/// times, round up as the cooldown of a spell does.
fn shown_seconds(seconds: f64) -> f64 {
    let whole_milliseconds = (seconds * 1000.0).round() / 1000.0;
    if ACTIVE.shares_retail_12_api() && whole_milliseconds < 60.0 {
        whole_milliseconds.floor()
    } else {
        seconds
    }
}
