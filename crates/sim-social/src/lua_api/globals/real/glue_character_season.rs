//! Existing R49 requested-GUID season producer; narrow shared registration only.
//! PTR applicability is INFERRED (lt-941b #1299); native producer semantics unchanged.
use super::glue_state::groups::set_collapsed;
use crate::c_api::c_login::character_roster::{CharacterRecord, CharacterSlot, slots_for_sim};
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, table_set, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use crate::server_time::server_time_seconds;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

/// VERIFIED (Retail, PTR and Forever, answer 285): the Glue registration route has the names.
/// INFERRED: the client removes them in the game.
pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let glue = borrow_state(state)?.screen_kind.is_glue();
    let functions: [(&'static str, rilua::RustFn); 3] = [
        ("GetCharacterTimerunningSeasonID", character_season),
        (
            "IsCharacterTimerunningConversionAllowed",
            is_conversion_allowed,
        ),
        ("SetWarbandGroupCollapsedState", set_collapsed),
    ];
    for (name, function) in functions {
        if glue {
            table_set_rust_fn_static(state, state.global, name, function)?;
        } else {
            table_set(state, Val::Table(state.global), name, Val::Nil);
        }
    }
    Ok(())
}

/// `IsCharacterTimerunningConversionAllowed(guid)` (VERIFIED, answer 285 part 3).
fn is_conversion_allowed(state: &mut LuaState) -> LuaResult<u32> {
    let guid = required_guid(
        state,
        "Usage: local characterTimerunningConversionAllowed = IsCharacterTimerunningConversionAllowed(guid)",
    )?;
    let allowed = season_for_guid(state, &guid)?.is_some()
        && conversion_allowed(&*borrow_state(state)?, &guid);
    state.push(Val::Bool(allowed));
    Ok(1)
}

/// The server settings against the season and the timestamp of the character.
fn conversion_allowed(sim: &SimState, guid: &str) -> bool {
    let settings = &sim.glue_state.timerunning_conversion;
    let slots = slots_for_sim(sim);
    let Some(record) = record_for_guid(&slots, guid) else {
        return false;
    };
    let season_id = i64::from(record.timerunning_season_id.unwrap_or(0));
    let ready_at = record.timerunning_timestamp + settings.delay_seconds;
    settings.enabled
        && ready_at as f64 <= server_time_seconds()
        && (settings.max_season_id < 0 || season_id <= settings.max_season_id)
}

fn character_season(state: &mut LuaState) -> LuaResult<u32> {
    let guid = required_guid(
        state,
        "Usage: local timerunningSeasonID = GetCharacterTimerunningSeasonID(guid)",
    )?;
    let season = season_for_guid(state, &guid)?;
    state.push(
        season
            .map(|season| Val::Num(f64::from(season)))
            .unwrap_or(Val::Nil),
    );
    Ok(1)
}

fn required_guid(state: &LuaState, usage: &str) -> LuaResult<String> {
    let value = stack_val(state, 1);
    match value {
        Val::Str(_) => Ok(val_to_string(state, value).unwrap_or_default()),
        Val::Num(number) => Ok(number.to_string()),
        _ => Err(plain_usage_error(state, usage)),
    }
}

fn record_for_guid<'a>(slots: &'a [CharacterSlot], guid: &str) -> Option<&'a CharacterRecord> {
    slots
        .iter()
        .find(|slot| slot.character_id == guid)
        .and_then(CharacterSlot::resolved_record)
}

fn season_for_guid(state: &mut LuaState, guid: &str) -> LuaResult<Option<u32>> {
    let sim = borrow_state(state)?;
    Ok(record_for_guid(&slots_for_sim(&sim), guid)
        .and_then(|record| record.timerunning_season_id)
        .filter(|season| *season != 0))
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn is_character_timerunning(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let guid = match value {
        Val::Str(_) => val_to_string(state, value).unwrap_or_default(),
        Val::Num(number) => number.to_string(),
        _ => String::new(),
    };
    let timerunning = season_for_guid(state, &guid)?.is_some();
    state.push(Val::Bool(timerunning));
    Ok(1)
}
