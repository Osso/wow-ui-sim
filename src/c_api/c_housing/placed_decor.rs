//! INFERRED placed-decor list transitions; native server timing is unknown.
use super::decor_instance::{PlacedDecorState, push_info};
use super::editor::MODE_EXPERT;
use crate::c_api::helpers::{allocate_lua_value_from_json, ensure_namespace, push_nil};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::HousingState;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::{LuaResult, Val, runtime_error, vm::state::LuaState};
use serde_json::{Value, json};

// HousingExpertModeUIDocumentation.lua:246–257.
const TARGET_NONE: f64 = 0.0;
pub(super) const TARGET_DECOR: f64 = 1.0;

// Retail and Forever HousingDecorUIDocumentation.lua:56–65,141–155,
// 203–230,262–271,301–310,362–386.
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_HousingDecor")?;
    for (name, function) in [
        ("GetAllPlacedDecor", placed_list as rilua::RustFn),
        ("GetDecorInstanceInfoForGUID", instance_info),
        // No debug data (clean-room answer 651l: nil on Retail and Forever).
        ("GetDecorDebugInfoForGUID", push_nil::<String>),
        ("GetSelectedDecorDebugInfo", push_nil::<()>),
        ("GetNumDecorPlaced", placed_count),
        ("GetSelectedDecorInfo", selected_info),
        ("IsDecorSelected", is_selected),
        ("IsHoveringDecor", is_hovered),
        ("SetPlacedDecorEntrySelected", select_entry),
        ("SetPlacedDecorEntryHovered", hover_entry),
        ("RemovePlacedDecorEntry", remove_entry),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    super::preview::register(state)?;
    register_selection_queries(state)
}

/// Documentation of the three functions: the unsaved changes go away and the target is deselected.
fn cancel_active_editing(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.housing.placed_decor.selected.clone();
    if let Some(guid) = selected {
        change_target(state, Target::Selected, guid, false)?;
    }
    Ok(0)
}

/// INFERRED: the editor modes read one selection, as they read one hovered decor.
fn register_selection_queries(state: &mut LuaState) -> LuaResult<()> {
    for namespace in [
        "C_HousingBasicMode",
        "C_HousingCustomizeMode",
        "C_HousingExpertMode",
    ] {
        let ns = ensure_namespace(state, namespace)?;
        table_set_rust_fn_static(state, ns, "GetSelectedDecorInfo", selected_info)?;
        table_set_rust_fn_static(state, ns, "IsDecorSelected", is_selected)?;
    }
    for namespace in [
        "C_HousingCustomizeMode",
        "C_HousingDecor",
        "C_HousingExpertMode",
    ] {
        let ns = ensure_namespace(state, namespace)?;
        table_set_rust_fn_static(state, ns, "CancelActiveEditing", cancel_active_editing)?;
    }
    Ok(())
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetHousingPlacedDecor", supply_placed_decor)
}

fn supply_placed_decor(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let placed = PlacedDecorState::from_json(&json)
        .map_err(|error| runtime_error(format!("SetHousingPlacedDecor: {error}")))?;
    let mut sim = borrow_state_mut(state)?;
    sim.housing.placed_decor = placed;
    sim.housing.drop_decor_changes();
    Ok(0)
}

fn placed_list(state: &mut LuaState) -> LuaResult<u32> {
    let rows: Vec<Value> = borrow_state(state)?
        .housing
        .placed_decor
        .owned()
        .map(|record| json!({"decorGUID":record.guid, "name":record.name}))
        .collect();
    let value = allocate_lua_value_from_json(state, &Value::Array(rows));
    state.push(value);
    Ok(1)
}

fn placed_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.housing.placed_decor.owned().count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn instance_info(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    push_info(state, Some(guid))
}

fn selected_info(state: &mut LuaState) -> LuaResult<u32> {
    let guid = borrow_state(state)?.housing.placed_decor.selected.clone();
    push_info(state, guid)
}

fn is_selected(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.housing.placed_decor.selected.is_some();
    state.push(Val::Bool(selected));
    Ok(1)
}

fn is_hovered(state: &mut LuaState) -> LuaResult<u32> {
    let hovered = borrow_state(state)?.housing.placed_decor.hovered.is_some();
    state.push(Val::Bool(hovered));
    Ok(1)
}

#[derive(Clone, Copy)]
enum Target {
    Selected,
    Hovered,
}

impl Target {
    fn slot(self, model: &mut PlacedDecorState) -> &mut Option<String> {
        match self {
            Self::Selected => &mut model.selected,
            Self::Hovered => &mut model.hovered,
        }
    }

    fn event(self) -> &'static str {
        match self {
            Self::Selected => "HOUSING_EXPERT_MODE_SELECTED_TARGET_CHANGED",
            Self::Hovered => "HOUSING_EXPERT_MODE_HOVERED_TARGET_CHANGED",
        }
    }
}

fn select_entry(state: &mut LuaState) -> LuaResult<u32> {
    update_target(state, Target::Selected)
}

fn hover_entry(state: &mut LuaState) -> LuaResult<u32> {
    update_target(state, Target::Hovered)
}

fn update_target(state: &mut LuaState, target: Target) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let enabled = bool::from_stack(state, 2)?;
    change_target(state, target, guid, enabled)?;
    Ok(0)
}

fn change_target(
    state: &mut LuaState,
    target: Target,
    guid: String,
    enabled: bool,
) -> LuaResult<()> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let model = &mut sim.housing.placed_decor;
        if enabled && model.find(&guid).is_none() {
            return Ok(());
        }
        let changed = set_target(target.slot(model), guid, enabled);
        if changed && matches!(target, Target::Selected) {
            sim.housing.drop_decor_changes();
        }
        changed
    };
    if changed {
        publish_target(state, target, enabled)?;
    }
    Ok(())
}

fn set_target(slot: &mut Option<String>, guid: String, enabled: bool) -> bool {
    if slot.as_ref() == Some(&guid) {
        if enabled {
            return false;
        }
        *slot = None;
        return true;
    }
    if enabled {
        *slot = Some(guid);
        return true;
    }
    false
}

fn publish_target(state: &mut LuaState, target: Target, enabled: bool) -> LuaResult<()> {
    if borrow_state(state)?.housing.active_house_editor_mode != MODE_EXPERT {
        return Ok(());
    }
    let target_type = if enabled { TARGET_DECOR } else { TARGET_NONE };
    dispatch_event_now(
        state,
        target.event(),
        &[Val::Bool(enabled), Val::Num(target_type)],
    )
}

fn remove_entry(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    remove_decor(state, &guid)
}

/// `RemoveSelectedDecor` of the edit modes: the decor returns to the house chest.
pub(super) fn remove_selected(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.housing.placed_decor.selected.clone();
    match selected {
        Some(guid) => remove_decor(state, &guid),
        None => Ok(0),
    }
}

fn remove_decor(state: &mut LuaState, guid: &str) -> LuaResult<u32> {
    let Some(targets) = remove_record(state, guid)? else {
        return Ok(0);
    };
    publish_lost_targets(state, targets)?;
    let guid = create_string(state, guid);
    dispatch_event_now(state, "HOUSING_DECOR_REMOVED", &[guid])?;
    Ok(0)
}

fn remove_record(state: &mut LuaState, guid: &str) -> LuaResult<Option<LostTargets>> {
    let mut sim = borrow_state_mut(state)?;
    let removable = sim
        .housing
        .placed_decor
        .find(guid)
        .is_some_and(|record| record.can_be_removed && !record.is_locked);
    if !removable {
        return Ok(None);
    }
    Ok(Some(drop_record(&mut sim.housing, guid)))
}

/// Which targets a removed piece was.
pub(super) struct LostTargets {
    selected: bool,
    hovered: bool,
}

pub(super) fn drop_record(housing: &mut HousingState, guid: &str) -> LostTargets {
    let model = &mut housing.placed_decor;
    model.records.retain(|record| record.guid != guid);
    let targets = LostTargets {
        selected: set_target(&mut model.selected, guid.to_owned(), false),
        hovered: set_target(&mut model.hovered, guid.to_owned(), false),
    };
    if targets.selected {
        housing.drop_decor_changes();
    }
    targets
}

pub(super) fn publish_lost_targets(state: &mut LuaState, targets: LostTargets) -> LuaResult<()> {
    if targets.selected {
        publish_target(state, Target::Selected, false)?;
    }
    if targets.hovered {
        publish_target(state, Target::Hovered, false)?;
    }
    Ok(())
}
