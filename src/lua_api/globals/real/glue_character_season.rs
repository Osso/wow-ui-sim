//! Existing R49 requested-GUID season producer; narrow shared registration only.
//! PTR applicability is INFERRED (lt-941b #1299); native producer semantics unchanged.
use crate::c_api::c_login::character_roster::slots_for_sim;
use crate::lua_api::methods::{borrow_state, table_set, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// Preserve the existing inferred Glue-only exposure and Game removal policy.
/// VERIFIED for Retail (R88y): the client registers both names in Glue only.
pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let glue = borrow_state(state)?.screen_kind.is_glue();
    let functions: [(&'static str, rilua::RustFn); 2] = [
        ("GetCharacterTimerunningSeasonID", character_season),
        (
            "IsCharacterTimerunningConversionAllowed",
            is_conversion_allowed,
        ),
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

/// `IsCharacterTimerunningConversionAllowed(guid)`: the host input of the record; false for
/// a GUID without a record. INFERRED from the list consumer; the native rule is UNKNOWN.
fn is_conversion_allowed(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let guid = val_to_string(state, value).unwrap_or_default();
    let allowed = {
        let sim = borrow_state(state)?;
        conversion_allowed(&sim, &guid)
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn conversion_allowed(sim: &crate::lua_api::SimState, guid: &str) -> bool {
    slots_for_sim(sim)
        .iter()
        .filter(|slot| slot.character_id == guid)
        .filter_map(|slot| slot.resolved_record())
        .any(|record| record.timerunning_conversion_allowed)
}

fn character_season(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let guid = match value {
        Val::Str(_) => val_to_string(state, value).unwrap_or_default(),
        Val::Num(number) => number.to_string(),
        _ => {
            return Err(runtime_error(
                "Usage: local timerunningSeasonID = GetCharacterTimerunningSeasonID(guid)",
            ));
        }
    };
    let season = season_for_guid(state, &guid)?;
    state.push(
        season
            .map(|season| Val::Num(f64::from(season)))
            .unwrap_or(Val::Nil),
    );
    Ok(1)
}

fn season_for_guid(state: &mut LuaState, guid: &str) -> LuaResult<Option<u32>> {
    let sim = borrow_state(state)?;
    Ok(slots_for_sim(&sim)
        .iter()
        .find(|slot| slot.character_id == guid)
        .and_then(|slot| slot.resolved_record())
        .and_then(|record| record.timerunning_season_id)
        .filter(|season| *season != 0))
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn is_character_timerunning(state: &mut LuaState) -> LuaResult<u32> {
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
