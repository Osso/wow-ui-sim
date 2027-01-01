//! INFERRED from original Retail CharacterSelect and ClassTrial consumers.
use super::display_model::{DisplayData, VasDistribution};
use crate::c_api::helpers::set_table_array;
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::real::protected_globals::protected_call_refused;
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::{LuaResult, Val, vm::gc::arena::GcRef, vm::state::LuaState, vm::table::Table};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for (name, query) in [
        (
            "GetCharacterServiceDisplayData",
            query_boost_display as rilua::RustFn,
        ),
        ("GetCharacterServiceDisplayDataByVASType", query_vas_display),
        ("GetCharacterServiceDisplayInfo", query_catalog),
        ("GetVASDistributions", query_vas_distributions),
        ("HasRequiredBoostForClassTrial", query_trial_has_boost),
    ] {
        table_set_rust_fn_static(state, namespace, name, query)?;
    }
    // The lists of Forever and the Classic clients do not have this global.
    if !ACTIVE.uses_retail_model() {
        return Ok(());
    }
    table_set_rust_fn_static(
        state,
        state.global,
        "IsVASEnabledOnRealm",
        query_vas_realm_enabled,
    )
}

fn query_trial_has_boost(state: &mut LuaState) -> LuaResult<u32> {
    if protected_call_refused(state, false)? {
        return Ok(0);
    }
    let supplied = borrow_state(state)?
        .character_services
        .display_inputs
        .class_trial_has_boost;
    state.push(Val::Bool(supplied));
    Ok(1)
}

fn query_boost_display(state: &mut LuaState) -> LuaResult<u32> {
    if protected_call_refused(state, false)? {
        return Ok(0);
    }
    let id = Option::<i32>::from_stack(state, 1)?;
    let display = {
        let sim = borrow_state(state)?;
        id.and_then(|id| {
            sim.character_services
                .display_inputs
                .boost_display
                .get(&id)
                .cloned()
        })
    };
    let value = match display {
        Some(display) => build_display_table(state, &display),
        None => empty_boost_display(state),
    };
    state.push(value);
    Ok(1)
}

fn query_vas_display(state: &mut LuaState) -> LuaResult<u32> {
    if protected_call_refused(state, false)? {
        return Ok(0);
    }
    let id = i32::from_stack(state, 1)?;
    let display = borrow_state(state)?
        .character_services
        .display_inputs
        .vas_display
        .get(&id)
        .cloned();
    let value = if let Some(display) = display {
        let table = build_display_table(state, &display);
        table_set(state, table, "vasType", Val::Num(id.into()));
        table
    } else {
        Val::Nil
    };
    state.push(value);
    Ok(1)
}

fn build_display_table(state: &mut LuaState, display: &DisplayData) -> Val {
    let table = create_table(state);
    let title = create_string(state, &display.flow_title);
    table_set(state, table, "flowTitle", title);
    if let Some(level) = display.level {
        table_set(state, table, "level", Val::Num(level.into()));
    }
    if let Some(icon) = display.icon {
        table_set(state, table, "icon", Val::Num(icon.into()));
    }
    if let Some(kit) = &display.icon_texture_kit {
        let value = create_string(state, kit);
        table_set(state, table, "iconTextureKit", value);
    }
    if let Some(kit) = &display.popup_texture_kit {
        set_popup_kit(state, table, kit);
    }
    table
}

fn set_popup_kit(state: &mut LuaState, table: Val, kit: &str) {
    let popup = create_table(state);
    let kit = create_string(state, kit);
    table_set(state, popup, "textureKit", kit);
    table_set(state, table, "popupInfo", popup);
}

fn query_catalog(state: &mut LuaState) -> LuaResult<u32> {
    if protected_call_refused(state, false)? {
        return Ok(0);
    }
    let rows = borrow_state(state)?
        .character_services
        .display_inputs
        .catalog
        .clone();
    let result = create_table(state);
    for (index, row) in (1..).zip(&rows) {
        let entry = create_table(state);
        table_set(state, entry, "serviceID", Val::Num(row.service_id.into()));
        table_set(state, entry, "isVAS", Val::Bool(row.is_vas));
        table_set(state, entry, "priority", Val::Num(row.priority.into()));
        set_table_array(state, result, index, entry);
    }
    state.push(result);
    Ok(1)
}

// Preserve the prior empty offline presentation used by ExpansionTrialDialog.OnLoad.
// Native missing-key semantics are UNKNOWN (R88h182 B).
fn empty_boost_display(state: &mut LuaState) -> Val {
    let table = create_table(state);
    let title = create_string(state, "Character Upgrade");
    table_set(state, table, "flowTitle", title);
    table_set(state, table, "boostLevel", Val::Num(80.0));
    set_popup_kit(state, table, "characterupdate");
    table
}

fn query_vas_distributions(state: &mut LuaState) -> LuaResult<u32> {
    if protected_call_refused(state, false)? {
        return Ok(0);
    }
    let rows = borrow_state(state)?
        .character_services
        .display_inputs
        .vas_distributions
        .clone();
    let result = create_table(state);
    for (index, row) in rows.iter().enumerate() {
        let entry = build_vas_distribution(state, row);
        set_table_array(state, result, index as i64 + 1, entry);
    }
    state.push(result);
    Ok(1)
}

fn build_vas_distribution(state: &mut LuaState, row: &VasDistribution) -> Val {
    let value = create_table(state);
    table_set(
        state,
        value,
        "serviceType",
        Val::Num(row.service_type.into()),
    );
    table_set(state, value, "amount", Val::Num(row.amount.into()));
    table_set(state, value, "inReview", Val::Bool(row.in_review));
    value
}

fn query_vas_realm_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let service = i32::from_stack(state, 1)?;
    let enabled = borrow_state(state)?
        .character_services
        .display_inputs
        .vas_distributions
        .iter()
        .any(|row| row.service_type == service && row.enabled_on_realm);
    state.push(Val::Bool(enabled));
    Ok(1)
}
