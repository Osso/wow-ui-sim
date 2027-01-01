//! Offline admin input boundary for character-service presentation.
use super::display_model::{DisplayData, ServiceDisplayRow, VasDistribution};
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::{LuaResult, runtime_error, vm::state::LuaState};

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetClassTrialHasRequiredBoost", supply_trial_boost)?
        .set_function("SetCharacterBoostDisplayData", supply_boost_display)?
        .set_function("SetCharacterVASDisplayData", supply_vas_display)?
        .set_function("SetCharacterVASDistributions", supply_vas_distributions)?
        .set_function("SetCharacterServiceDisplayCatalog", supply_catalog)
}

fn supply_catalog(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let rows: Vec<ServiceDisplayRow> =
        serde_json::from_str(&json).map_err(|error| runtime_error(error.to_string()))?;
    let mut seen = std::collections::BTreeSet::new();
    if rows
        .iter()
        .any(|row| !seen.insert((row.is_vas, row.service_id)))
    {
        return Err(runtime_error(
            "duplicate character service display selector",
        ));
    }
    borrow_state_mut(state)?
        .character_services
        .display_inputs
        .catalog = rows;
    Ok(0)
}

fn supply_trial_boost(state: &mut LuaState) -> LuaResult<u32> {
    let available = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .character_services
        .display_inputs
        .class_trial_has_boost = available;
    Ok(0)
}

fn read_display(state: &mut LuaState) -> LuaResult<(i32, DisplayData)> {
    let id = i32::from_stack(state, 1)?;
    let json = String::from_stack(state, 2)?;
    let display = serde_json::from_str(&json).map_err(|error| runtime_error(error.to_string()))?;
    Ok((id, display))
}

fn supply_boost_display(state: &mut LuaState) -> LuaResult<u32> {
    let (id, display) = read_display(state)?;
    borrow_state_mut(state)?
        .character_services
        .display_inputs
        .boost_display
        .insert(id, display);
    Ok(0)
}

fn supply_vas_display(state: &mut LuaState) -> LuaResult<u32> {
    let (id, display) = read_display(state)?;
    borrow_state_mut(state)?
        .character_services
        .display_inputs
        .vas_display
        .insert(id, display);
    Ok(0)
}

fn supply_vas_distributions(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let rows: Vec<VasDistribution> =
        serde_json::from_str(&json).map_err(|error| runtime_error(error.to_string()))?;
    let mut seen = std::collections::BTreeSet::new();
    if rows.iter().any(|row| !seen.insert(row.service_type)) {
        return Err(runtime_error("duplicate VAS service type"));
    }
    borrow_state_mut(state)?
        .character_services
        .display_inputs
        .vas_distributions = rows;
    Ok(0)
}
