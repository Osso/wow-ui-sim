//! Resolve a PlayerLocation against the supplied player and unit roster.
use crate::lua_api::globals::{
    unit_misc::{existing_guid_for_unit, unit_token_for_guid},
    unit_probes::resolve_unit_is_player,
};
use crate::lua_api::methods::{borrow_state, table_get, val_to_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn player_location_guid(state: &mut LuaState) -> LuaResult<Option<String>> {
    Ok(resolve_player_location(state)?.1)
}

pub(super) fn resolve_player_location(
    state: &mut LuaState,
) -> LuaResult<(Option<String>, Option<String>)> {
    let location = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    if matches!(location, Val::Nil) {
        return Ok((None, None));
    }
    if !matches!(location, Val::Table(_)) {
        return Err(runtime_error("expected PlayerLocation table"));
    }
    let unit = read_location_field(state, location, "unit")?;
    let guid = read_location_field(state, location, "guid")?;
    let sim = borrow_state(state)?;
    Ok(resolve_location(&sim, unit, guid))
}

fn read_location_field(
    state: &mut LuaState,
    location: Val,
    key: &str,
) -> LuaResult<Option<String>> {
    let value = table_get(state, location, key);
    let value = rilua::table_security::unwrap_secret(state, value)?;
    Ok(val_to_string(state, value))
}

fn resolve_location(
    sim: &SimState,
    unit: Option<String>,
    guid: Option<String>,
) -> (Option<String>, Option<String>) {
    let token = unit.or_else(|| guid.as_deref().and_then(|id| unit_token_for_guid(sim, id)));
    let token = token.filter(|unit| {
        resolve_unit_is_player(sim, unit) && (unit != "player" || sim.player.present)
    });
    let guid = token
        .as_ref()
        .and_then(|unit| existing_guid_for_unit(sim, unit))
        .or(guid);
    (token, guid)
}
