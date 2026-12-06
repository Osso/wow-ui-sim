//! Supplied, independent House Editor presentation observations.
use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table, table_set_static};
use crate::lua_api::state::HousingState;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default)]
pub struct EditorObservations {
    pub disabled_preview_modes: BTreeSet<i32>,
    pub dye_removal_count: u32,
    pub basic_exterior_selected: bool,
    pub preview_dyes: Vec<PreviewDye>,
    pub recent_dyes: Vec<u32>,
    pub door_has_attached_decor: bool,
    pub exterior_hovered: bool,
    pub fixture_hovered: bool,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewDye {
    #[serde(rename = "dyeSlotID")]
    pub slot_id: u32,
    #[serde(rename = "dyeColorID")]
    pub color_id: u32,
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetHousingPreviewModeDisabled", supply_preview_mode)?
        .set_function("SetHousingDyeRemovalCount", supply_dye_removal_count)?
        .set_function("SetHousingBasicExteriorSelected", supply_exterior_selection)?
        .set_function("SetHousingPreviewDyes", supply_preview_dyes)?
        .set_function("SetHousingRecentDyes", supply_recent_dyes)?
        .set_function("SetHousingDoorHasAttachedDecor", supply_door_attachment)?
        .set_function("SetHousingExteriorHovered", supply_exterior_hover)?
        .set_function("SetHousingFixtureHovered", supply_fixture_hover)?
        .set_function("SetHousingDecorPlacementBudgets", supply_placement_budgets)
}

fn supply_preview_mode(state: &mut LuaState) -> LuaResult<u32> {
    let mode = super::editor::read_mode(state)?;
    let disabled = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let modes = &mut sim.housing.editor_observations.disabled_preview_modes;
    if disabled {
        modes.insert(mode);
    } else {
        modes.remove(&mode);
    }
    Ok(0)
}

fn supply_dye_removal_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .housing
        .editor_observations
        .dye_removal_count = count;
    Ok(0)
}

fn supply_exterior_selection(state: &mut LuaState) -> LuaResult<u32> {
    let selected = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .housing
        .editor_observations
        .basic_exterior_selected = selected;
    Ok(0)
}

// VERIFIED: Retail HousingDecorUIDocumentation.lua:311–323,
// HousingCustomizeModeUIDocumentation.lua:124–131,
// HousingBasicModeUIDocumentation.lua:98–105.
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    for (namespace, name, function) in [
        (
            "C_HousingDecor",
            "IsModeDisabledForPreviewState",
            preview_mode_disabled as rilua::RustFn,
        ),
        (
            "C_HousingCustomizeMode",
            "GetNumDyesToRemoveOnSelectedDecor",
            dye_removal_count,
        ),
        (
            "C_HousingBasicMode",
            "IsHouseExteriorSelected",
            exterior_selected,
        ),
    ] {
        let table = ensure_namespace(state, namespace)?;
        table_set_rust_fn_static(state, table, name, function)?;
    }
    register_dye_and_door_queries(state)?;
    register_hover_and_budget_queries(state)
}

fn preview_mode_disabled(state: &mut LuaState) -> LuaResult<u32> {
    let mode = super::editor::read_mode(state)?;
    let disabled = borrow_state(state)?
        .housing
        .editor_observations
        .disabled_preview_modes
        .contains(&mode);
    state.push(Val::Bool(disabled));
    Ok(1)
}

fn dye_removal_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?
        .housing
        .editor_observations
        .dye_removal_count;
    state.push(Val::Num(f64::from(count)));
    Ok(1)
}

fn exterior_selected(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?
        .housing
        .editor_observations
        .basic_exterior_selected;
    state.push(Val::Bool(selected));
    Ok(1)
}

fn supply_preview_dyes(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let rows = serde_json::from_str(&json)
        .map_err(|err| rilua::runtime_error(format!("SetHousingPreviewDyes: {err}")))?;
    borrow_state_mut(state)?
        .housing
        .editor_observations
        .preview_dyes = rows;
    Ok(0)
}

fn supply_recent_dyes(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let ids = serde_json::from_str(&json)
        .map_err(|err| rilua::runtime_error(format!("SetHousingRecentDyes: {err}")))?;
    borrow_state_mut(state)?
        .housing
        .editor_observations
        .recent_dyes = ids;
    Ok(0)
}

fn supply_door_attachment(state: &mut LuaState) -> LuaResult<u32> {
    let attached = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .housing
        .editor_observations
        .door_has_attached_decor = attached;
    Ok(0)
}

// VERIFIED: HousingCustomizeModeUIDocumentation.lua:144–161, 463–470;
// HouseExteriorUIDocumentation.lua:111–118 (Retail).
fn register_dye_and_door_queries(state: &mut LuaState) -> LuaResult<()> {
    let customize = ensure_namespace(state, "C_HousingCustomizeMode")?;
    table_set_rust_fn_static(
        state,
        customize,
        "GetPreviewDyesOnSelectedDecor",
        preview_dyes,
    )?;
    table_set_rust_fn_static(state, customize, "GetRecentlyUsedDyes", recent_dyes)?;
    let exterior = ensure_namespace(state, "C_HouseExterior")?;
    table_set_rust_fn_static(
        state,
        exterior,
        "IsAnyDecorAttachedToDoor",
        door_has_attachment,
    )
}

fn preview_dyes(state: &mut LuaState) -> LuaResult<u32> {
    let dyes = borrow_state(state)?
        .housing
        .editor_observations
        .preview_dyes
        .clone();
    let result = create_table(state);
    state.push(result);
    for (index, dye) in dyes.iter().enumerate() {
        let row = create_table(state);
        state.push(row);
        table_set_static(state, row, "dyeSlotID", Val::Num(f64::from(dye.slot_id)));
        table_set_static(state, row, "dyeColorID", Val::Num(f64::from(dye.color_id)));
        set_table_array(state, result, (index + 1) as i64, row);
        state.top -= 1;
    }
    Ok(1)
}

fn recent_dyes(state: &mut LuaState) -> LuaResult<u32> {
    let dyes = borrow_state(state)?
        .housing
        .editor_observations
        .recent_dyes
        .clone();
    let result = create_table(state);
    state.push(result);
    for (index, id) in dyes.iter().enumerate() {
        set_table_array(state, result, (index + 1) as i64, Val::Num(f64::from(*id)));
    }
    Ok(1)
}

fn door_has_attachment(state: &mut LuaState) -> LuaResult<u32> {
    let attached = {
        let sim = borrow_state(state)?;
        let housing = &sim.housing;
        housing.inside_owned_plot
            && housing.active_house_editor_mode == super::exterior::EXTERIOR_CUSTOMIZATION_MODE
            && housing.editor_observations.door_has_attached_decor
    };
    state.push(Val::Bool(attached));
    Ok(1)
}

fn supply_exterior_hover(state: &mut LuaState) -> LuaResult<u32> {
    let hovered = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .housing
        .editor_observations
        .exterior_hovered = hovered;
    Ok(0)
}

fn supply_fixture_hover(state: &mut LuaState) -> LuaResult<u32> {
    let hovered = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .housing
        .editor_observations
        .fixture_hovered = hovered;
    Ok(0)
}

// VERIFIED: Retail HousingDecorUIDocumentation.lua:193–200,242–261,291–298;
// HouseExteriorUIDocumentation.lua:77–83.
fn register_hover_and_budget_queries(state: &mut LuaState) -> LuaResult<()> {
    let decor = ensure_namespace(state, "C_HousingDecor")?;
    for (name, function) in [
        ("IsHouseExteriorHovered", exterior_hovered as rilua::RustFn),
        ("GetMaxPlacementBudget", max_placement_budget),
        ("GetSpentPlacementBudget", spent_placement_budget),
        ("HasMaxPlacementBudget", has_max_budget),
    ] {
        table_set_rust_fn_static(state, decor, name, function)?;
    }
    let exterior = ensure_namespace(state, "C_HouseExterior")?;
    table_set_rust_fn_static(state, exterior, "HasHoveredFixture", fixture_hovered)
}

fn exterior_hovered(state: &mut LuaState) -> LuaResult<u32> {
    let hovered = borrow_state(state)?
        .housing
        .editor_observations
        .exterior_hovered;
    state.push(Val::Bool(hovered));
    Ok(1)
}

fn fixture_hovered(state: &mut LuaState) -> LuaResult<u32> {
    let hovered = borrow_state(state)?
        .housing
        .editor_observations
        .fixture_hovered;
    state.push(Val::Bool(hovered));
    Ok(1)
}

fn supply_placement_budgets(state: &mut LuaState) -> LuaResult<u32> {
    let indoor_max = Option::<i32>::from_stack(state, 1)?;
    let indoor_spent = Option::<i32>::from_stack(state, 2)?;
    let outdoor_max = Option::<i32>::from_stack(state, 3)?;
    let outdoor_spent = Option::<i32>::from_stack(state, 4)?;
    if [indoor_max, indoor_spent, outdoor_max, outdoor_spent]
        .into_iter()
        .flatten()
        .any(|value| value < 0)
    {
        return Err(rilua::runtime_error(
            "placement budgets must be nonnegative",
        ));
    }
    let mut sim = borrow_state_mut(state)?;
    sim.housing.max_indoor_placement_budget = indoor_max;
    sim.housing.spent_indoor_placement_budget = indoor_spent;
    sim.housing.max_outdoor_placement_budget = outdoor_max;
    sim.housing.spent_outdoor_placement_budget = outdoor_spent;
    Ok(0)
}

// INFERRED: the interior takes precedence when both ownership observations are set.
fn current_budget(
    housing: &HousingState,
    indoor: Option<i32>,
    outdoor: Option<i32>,
) -> Option<i32> {
    if housing.inside_owned_house {
        indoor
    } else if housing.inside_owned_plot {
        outdoor
    } else {
        None
    }
}

fn current_max_budget(housing: &HousingState) -> Option<i32> {
    current_budget(
        housing,
        housing.max_indoor_placement_budget,
        housing.max_outdoor_placement_budget,
    )
}

fn max_placement_budget(state: &mut LuaState) -> LuaResult<u32> {
    let budget = current_max_budget(&borrow_state(state)?.housing);
    super::push_optional_i32(state, budget);
    Ok(1)
}

fn spent_placement_budget(state: &mut LuaState) -> LuaResult<u32> {
    let budget = {
        let sim = borrow_state(state)?;
        let housing = &sim.housing;
        current_budget(
            housing,
            housing.spent_indoor_placement_budget,
            housing.spent_outdoor_placement_budget,
        )
    };
    super::push_optional_i32(state, budget);
    Ok(1)
}

fn has_max_budget(state: &mut LuaState) -> LuaResult<u32> {
    let has_budget = current_max_budget(&borrow_state(state)?.housing).is_some();
    state.push(Val::Bool(has_budget));
    Ok(1)
}
