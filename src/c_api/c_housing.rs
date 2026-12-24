//! `C_Housing` and `C_HousingBlueprint` probes backed by `SimState.housing`.
//!
//! The simulator does not model the full War Within housing service yet, but it
//! already keeps house-favor display state. These 12.1 probes expose a small,
//! deterministic local contract: tests or future service glue may mark the
//! player as being inside an owned house and/or plot, `ResetHouse` clears local
//! housing/favor state, and blueprint import/export calls produce simulator
//! share codes that can be round-tripped in tests.

/// Supplied spatial housing state, independent of ownership.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HousingArea {
    HouseInterior,
    PlotExterior,
}

mod basic_mode;
pub mod catalog;
mod charter;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub mod decor_instance;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod editor;
#[cfg(feature = "client-retail")]
pub(crate) mod editor_observations;
pub mod exterior;
#[cfg(feature = "housing-inspect-mode")]
pub mod inspect_mode;
#[cfg(feature = "housing-room-queries")]
pub(crate) mod layout;
#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
mod layout_tests;
#[cfg(feature = "housing-host-state")]
pub mod location;
mod market;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub mod neighborhood;
#[cfg(feature = "housing-room-queries")]
pub(crate) mod patch_12_0_7;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
mod presence;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
mod presentation;

pub mod current_house;
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
pub(crate) mod house_finder;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub mod house_settings;
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
pub(crate) mod owned_houses;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub mod placed_decor;
#[cfg(feature = "client-retail")]
mod preview;
#[cfg(feature = "client-retail")]
pub(crate) mod room_customization;

use crate::c_api::helpers::ensure_namespace;
#[cfg(feature = "housing-blueprints")]
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
#[cfg(feature = "housing-blueprints")]
use crate::lua_api::state::HousingState;
#[cfg(feature = "housing-blueprints")]
use crate::lua_bridge::FromStack;
#[cfg(feature = "housing-room-queries")]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
#[cfg(feature = "housing-blueprints")]
use rilua::Val;
use rilua::vm::state::LuaState;

#[cfg(feature = "housing-room-queries")]
type NamespaceTable = rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>;

#[cfg(feature = "housing-blueprints")]
const BLUEPRINT_CODE_PREFIX: &str = "wow-ui-sim:blueprint:";
#[cfg(feature = "housing-blueprints")]
const ROOM_BLUEPRINT_CODE_PREFIX: &str = "wow-ui-sim:room-blueprint:";
#[cfg(feature = "housing-blueprints")]
const BLUEPRINT_TYPE_HOUSE: i32 = 1;
#[cfg(feature = "housing-blueprints")]
const BLUEPRINT_TYPE_ROOM: i32 = 2;
#[cfg(feature = "housing-blueprints")]
const BLUEPRINT_TYPE_INTERIOR: i32 = 3;
#[cfg(feature = "housing-blueprints")]
const BLUEPRINT_TYPE_EXTERIOR: i32 = 4;
#[cfg(feature = "housing-blueprints")]
const BUDGET_TYPE_DECOR: i32 = 1;
#[cfg(feature = "housing-blueprints")]
const BUDGET_TYPE_PET_DECOR: i32 = 2;

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    let builder = owned_houses::register_admin(builder)?;
    let builder = house_finder::register_admin(builder)?;
    #[cfg(feature = "client-retail")]
    let builder = register_retail_admin(builder)?;
    Ok(builder)
}

#[cfg(feature = "client-retail")]
fn register_retail_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    let builder = catalog::register_admin(builder)?;
    let builder = editor_observations::register_admin(builder)?;
    let builder = preview::register_admin(builder)?;
    room_customization::register_admin(builder)
}

pub(crate) fn register_c_housing_surface(state: &mut LuaState) -> LuaResult<()> {
    register_profile_surface(state)?;
    let housing = ensure_namespace(state, "C_Housing")?;
    if cfg!(any(
        feature = "retail-12-0-0",
        feature = "client-wowforever"
    )) {
        market::register(state, housing)?;
    }
    let blueprints = ensure_namespace(state, "C_HousingBlueprint")?;
    ensure_namespace(state, "C_HouseEditor")?;
    let customize_mode = ensure_namespace(state, "C_HousingCustomizeMode")?;
    let decor = ensure_namespace(state, "C_HousingDecor")?;
    let layout = ensure_namespace(state, "C_HousingLayout")?;
    register_patch_12_0_7_housing_surface(state, customize_mode, layout)?;
    register_patch_12_1_c_housing_surface(state, housing, blueprints, customize_mode, decor, layout)
}

fn register_profile_surface(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    {
        presentation::register(state)?;
        neighborhood::register(state)?;
    }
    catalog::register(state)?;
    #[cfg(feature = "client-retail")]
    catalog::market_inputs::register(state)?;
    catalog::register_decor_identity(state)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    catalog::register_limits(state)?;
    register_profile_service_methods(state)?;
    register_profile_widget_methods(state)
}

fn register_profile_service_methods(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    house_settings::register(state)?;
    // Forever HousingUIDocumentation.lua declares CanEditCharter and
    // GetCurrentHouseInfo byte-identically to Retail.
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        charter::register(state)?;
    }
    #[cfg(modern_retail_api)]
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        current_house::register(state)?;
    }
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    {
        owned_houses::register(state)?;
        house_finder::register(state)?;
    }
    // Forever HouseEditorUIDocumentation.lua is byte-identical to Retail's.
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    editor::register(state)?;
    #[cfg(feature = "housing-host-state")]
    location::register(state)?;
    Ok(())
}

fn register_profile_widget_methods(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(feature = "client-retail")]
    {
        room_customization::register(state)?;
        editor_observations::register(state)?;
    }
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    placed_decor::register(state)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    decor_instance::register_hover_queries(state)?;
    exterior::register(state)?;
    #[cfg(feature = "housing-room-queries")]
    layout::register(state)?;
    basic_mode::register_pending(state)?;
    // Forever HousingBasicModeUIDocumentation.lua declares the same free-place pair.
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    basic_mode::register(state)?;
    #[cfg(feature = "housing-inspect-mode")]
    inspect_mode::register(state)?;
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    presence::register(state)?;
    Ok(())
}

#[cfg(feature = "housing-room-queries")]
fn register_patch_12_0_7_housing_surface(
    state: &mut LuaState,
    customize_mode: NamespaceTable,
    layout: NamespaceTable,
) -> LuaResult<()> {
    register_catalog_methods(state)?;
    register_patch_12_0_7_customize_mode_methods(state, customize_mode)?;
    register_patch_12_0_7_layout_methods(state, layout)
}

#[cfg(not(feature = "housing-room-queries"))]
fn register_patch_12_0_7_housing_surface(
    _state: &mut LuaState,
    _customize_mode: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    _layout: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    Ok(())
}

#[cfg(feature = "housing-blueprints")]
fn register_patch_12_1_c_housing_surface(
    state: &mut LuaState,
    housing: NamespaceTable,
    blueprints: NamespaceTable,
    customize_mode: NamespaceTable,
    decor: NamespaceTable,
    layout: NamespaceTable,
) -> LuaResult<()> {
    register_housing_methods(state, housing)?;
    register_blueprint_methods(state, blueprints)?;
    register_customize_mode_methods(state, customize_mode)?;
    register_decor_methods(state, decor)?;
    register_layout_methods(state, layout)
}

#[cfg(not(feature = "housing-blueprints"))]
fn register_patch_12_1_c_housing_surface(
    _state: &mut LuaState,
    _housing: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    _blueprints: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    _customize_mode: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    _decor: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    _layout: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    Ok(())
}

#[cfg(feature = "housing-blueprints")]
fn register_housing_methods(state: &mut LuaState, housing: NamespaceTable) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        housing,
        "HouseFinderIgnoreNeighborhood",
        house_finder_ignore_neighborhood,
    )?;
    table_set_rust_fn_static(
        state,
        housing,
        "IsInsideOwnedHouseOrPlot",
        is_inside_owned_house_or_plot,
    )?;
    table_set_rust_fn_static(state, housing, "IsInsideOwnedHouse", is_inside_owned_house)?;
    table_set_rust_fn_static(state, housing, "IsInsideOwnedPlot", is_inside_owned_plot)?;
    table_set_rust_fn_static(state, housing, "ResetHouse", reset_house)
}

#[cfg(feature = "housing-blueprints")]
fn register_blueprint_methods(state: &mut LuaState, blueprints: NamespaceTable) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        blueprints,
        "CanImportTypeFromCurrentLocation",
        can_import_type_from_current_location,
    )?;
    table_set_rust_fn_static(state, blueprints, "CanExportRoom", can_export_room)?;
    table_set_rust_fn_static(
        state,
        blueprints,
        "CanExportTypeFromCurrentLocation",
        can_export_type_from_current_location,
    )?;
    table_set_rust_fn_static(
        state,
        blueprints,
        "UpdateBlueprintStringFromInput",
        update_blueprint_string_from_input,
    )?;
    table_set_rust_fn_static(state, blueprints, "DeleteBlueprint", delete_blueprint)?;
    table_set_rust_fn_static(state, blueprints, "ExportBlueprint", export_blueprint)?;
    table_set_rust_fn_static(
        state,
        blueprints,
        "ExportRoomBlueprint",
        export_room_blueprint,
    )?;
    table_set_rust_fn_static(
        state,
        blueprints,
        "GetBlueprintHyperlink",
        get_blueprint_hyperlink,
    )?;
    table_set_rust_fn_static(
        state,
        blueprints,
        "GetBlueprintTypeForCode",
        get_blueprint_type_for_code,
    )?;
    table_set_rust_fn_static(
        state,
        blueprints,
        "GetExportAvailability",
        get_export_availability,
    )?;
    table_set_rust_fn_static(
        state,
        blueprints,
        "GetFeatureAvailability",
        get_feature_availability,
    )?;
    table_set_rust_fn_static(
        state,
        blueprints,
        "GetImportAvailability",
        get_import_availability,
    )?;
    table_set_rust_fn_static(state, blueprints, "ImportBlueprint", import_blueprint)?;
    table_set_rust_fn_static(state, blueprints, "IsShareCodeValid", is_share_code_valid)?;
    table_set_rust_fn_static(state, blueprints, "RenameBlueprint", rename_blueprint)?;
    table_set_rust_fn_static(
        state,
        blueprints,
        "RequestBlueprintCollection",
        request_blueprint_collection,
    )?;
    table_set_rust_fn_static(
        state,
        blueprints,
        "RequestBlueprintContents",
        request_blueprint_contents,
    )?;
    table_set_rust_fn_static(
        state,
        blueprints,
        "RequestBlueprintContentsForContext",
        request_blueprint_contents_for_context,
    )?;
    table_set_rust_fn_static(
        state,
        blueprints,
        "StartImportRoomBlueprint",
        start_import_room_blueprint,
    )
}

#[cfg(feature = "housing-room-queries")]
fn register_catalog_methods(state: &mut LuaState) -> LuaResult<()> {
    let catalog = ensure_namespace(state, "C_HousingCatalog")?;
    table_set_rust_fn_static(
        state,
        catalog,
        "GetCatalogCategoryAndSubcategoryNames",
        get_catalog_category_and_subcategory_names,
    )
}

#[cfg(feature = "housing-blueprints")]
fn register_customize_mode_methods(
    state: &mut LuaState,
    customize_mode: NamespaceTable,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        customize_mode,
        "ApplyPetToSelectedDecor",
        apply_pet_to_selected_decor,
    )?;
    table_set_rust_fn_static(
        state,
        customize_mode,
        "GetSelectedDecorPetInfo",
        get_selected_decor_pet_info,
    )?;
    register_patch_12_0_7_customize_mode_methods(state, customize_mode)
}

#[cfg(feature = "housing-room-queries")]
fn register_patch_12_0_7_customize_mode_methods(
    state: &mut LuaState,
    customize_mode: NamespaceTable,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        customize_mode,
        "RoomConnectionSupportsDoorType",
        room_connection_supports_door_type,
    )
}

#[cfg(feature = "housing-room-queries")]
fn register_patch_12_0_7_layout_methods(
    state: &mut LuaState,
    layout: NamespaceTable,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, layout, "CanSetViewedFloor", can_set_viewed_floor)?;
    table_set_rust_fn_static(state, layout, "GetViewedFloor", patch_12_0_7::viewed_floor)?;
    table_set_rust_fn_static(
        state,
        layout,
        "SetViewedFloor",
        patch_12_0_7::set_viewed_floor,
    )
}

#[cfg(feature = "housing-blueprints")]
fn register_decor_methods(state: &mut LuaState, decor: NamespaceTable) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        decor,
        "AnyDecorPlacedInRoom",
        any_decor_placed_in_room,
    )?;
    table_set_rust_fn_static(
        state,
        decor,
        "GetAllMaxPlacementBudgets",
        get_all_max_placement_budgets,
    )?;
    table_set_rust_fn_static(
        state,
        decor,
        "GetAllSpentPlacementBudgets",
        get_all_spent_placement_budgets,
    )?;
    #[cfg(feature = "retail-12-1-0")]
    register_both_placement_budgets(state, decor)?;
    table_set_rust_fn_static(
        state,
        decor,
        "GetDecorAssignedPetName",
        get_decor_assigned_pet_name,
    )?;
    table_set_rust_fn_static(
        state,
        decor,
        "GetDecorCanAttachPet",
        get_decor_can_attach_pet,
    )?;
    table_set_rust_fn_static(
        state,
        decor,
        "GetMaxPetPlacementBudget",
        get_max_pet_placement_budget,
    )?;
    table_set_rust_fn_static(
        state,
        decor,
        "GetSpentPetPlacementBudget",
        get_spent_pet_placement_budget,
    )
}

/// Neither Retail nor Forever API docs declare the GetBoth* pair; Retail keeps
/// publishing it, Forever does not.
#[cfg(feature = "retail-12-1-0")]
fn register_both_placement_budgets(state: &mut LuaState, decor: NamespaceTable) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        decor,
        "GetBothMaxPlacementBudgets",
        get_both_max_placement_budgets,
    )?;
    table_set_rust_fn_static(
        state,
        decor,
        "GetBothSpentPlacementBudgets",
        get_both_spent_placement_budgets,
    )
}

#[cfg(feature = "housing-blueprints")]
fn register_layout_methods(state: &mut LuaState, layout: NamespaceTable) -> LuaResult<()> {
    table_set_rust_fn_static(state, layout, "GetBaseRoomFloor", get_base_room_floor)?;
    table_set_rust_fn_static(
        state,
        layout,
        "GetHighestOccupiedFloorIndex",
        get_highest_occupied_floor_index,
    )?;
    table_set_rust_fn_static(
        state,
        layout,
        "GetLowestOccupiedFloorIndex",
        get_lowest_occupied_floor_index,
    )?;
    table_set_rust_fn_static(state, layout, "GetRoomPlayerIsIn", get_room_player_is_in)?;
    table_set_rust_fn_static(state, layout, "RoomHasStairs", room_has_stairs)?;
    table_set_rust_fn_static(
        state,
        layout,
        "GetSelectedBlueprintFloorplan",
        get_selected_blueprint_floorplan,
    )?;
    table_set_rust_fn_static(
        state,
        layout,
        "HasSelectedBlueprintFloorplan",
        has_selected_blueprint_floorplan,
    )
}

#[cfg(feature = "housing-room-queries")]
use patch_12_0_7::{
    can_view_floor as can_set_viewed_floor, names as get_catalog_category_and_subcategory_names,
    supports_door as room_connection_supports_door_type,
};

#[cfg(feature = "housing-blueprints")]
fn house_finder_ignore_neighborhood(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

#[cfg(feature = "housing-blueprints")]
fn is_inside_owned_house_or_plot(state: &mut LuaState) -> LuaResult<u32> {
    let is_inside = {
        let sim = borrow_state(state)?;
        sim.housing.inside_owned_house || sim.housing.inside_owned_plot
    };
    state.push(Val::Bool(is_inside));
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn is_inside_owned_house(state: &mut LuaState) -> LuaResult<u32> {
    let inside_owned_house = { borrow_state(state)?.housing.inside_owned_house };
    state.push(Val::Bool(inside_owned_house));
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn is_inside_owned_plot(state: &mut LuaState) -> LuaResult<u32> {
    let inside_owned_plot = { borrow_state(state)?.housing.inside_owned_plot };
    state.push(Val::Bool(inside_owned_plot));
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn reset_house(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.housing = HousingState::default();
    Ok(0)
}

#[cfg(feature = "housing-blueprints")]
fn can_import_type_from_current_location(state: &mut LuaState) -> LuaResult<u32> {
    is_inside_owned_house_or_plot(state)
}

#[cfg(feature = "housing-blueprints")]
fn delete_blueprint(state: &mut LuaState) -> LuaResult<u32> {
    let blueprint_id = Option::<String>::from_stack(state, 1)?;
    borrow_state_mut(state)?.housing.last_deleted_blueprint_id = blueprint_id;
    Ok(0)
}

#[cfg(feature = "housing-blueprints")]
fn export_blueprint(state: &mut LuaState) -> LuaResult<u32> {
    let blueprint_id = string_arg_or_empty(state, 1)?;
    borrow_state_mut(state)?.housing.last_exported_blueprint_id = Some(blueprint_id.clone());
    push_string(state, &blueprint_code(BLUEPRINT_CODE_PREFIX, &blueprint_id));
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn export_room_blueprint(state: &mut LuaState) -> LuaResult<u32> {
    let blueprint_id = string_arg_or_empty(state, 1)?;
    borrow_state_mut(state)?
        .housing
        .last_exported_room_blueprint_id = Some(blueprint_id.clone());
    push_string(
        state,
        &blueprint_code(ROOM_BLUEPRINT_CODE_PREFIX, &blueprint_id),
    );
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn get_blueprint_hyperlink(state: &mut LuaState) -> LuaResult<u32> {
    let code = Option::<String>::from_stack(state, 1)?;
    match code.filter(|code| is_valid_share_code(code)) {
        Some(code) => push_string(
            state,
            &format!("|Hhousingblueprint:{code}|h[Housing Blueprint]|h"),
        ),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn get_blueprint_type_for_code(state: &mut LuaState) -> LuaResult<u32> {
    let blueprint_type =
        Option::<String>::from_stack(state, 1)?.and_then(|code| blueprint_type_for_code(&code));
    match blueprint_type {
        Some(blueprint_type) => state.push(Val::Num(f64::from(blueprint_type))),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn import_blueprint(state: &mut LuaState) -> LuaResult<u32> {
    let code = Option::<String>::from_stack(state, 1)?.filter(|code| is_valid_share_code(code));
    borrow_state_mut(state)?
        .housing
        .last_imported_blueprint_code = code;
    Ok(0)
}

#[cfg(feature = "housing-blueprints")]
fn is_share_code_valid(state: &mut LuaState) -> LuaResult<u32> {
    let valid =
        Option::<String>::from_stack(state, 1)?.is_some_and(|code| is_valid_share_code(&code));
    state.push(Val::Bool(valid));
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn rename_blueprint(state: &mut LuaState) -> LuaResult<u32> {
    let blueprint_id = string_arg_or_empty(state, 1)?;
    let name = string_arg_or_empty(state, 2)?;
    borrow_state_mut(state)?.housing.last_renamed_blueprint = Some((blueprint_id, name));
    Ok(0)
}

#[cfg(feature = "housing-blueprints")]
fn request_blueprint_collection(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .housing
        .requested_blueprint_collection = true;
    Ok(0)
}

#[cfg(feature = "housing-blueprints")]
fn request_blueprint_contents(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .housing
        .last_requested_blueprint_contents_id = Option::<String>::from_stack(state, 1)?;
    Ok(0)
}

#[cfg(feature = "housing-blueprints")]
fn request_blueprint_contents_for_context(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .housing
        .requested_blueprint_context_contents = true;
    Ok(0)
}

#[cfg(feature = "housing-blueprints")]
fn start_import_room_blueprint(state: &mut LuaState) -> LuaResult<u32> {
    let code =
        Option::<String>::from_stack(state, 1)?.filter(|code| is_valid_room_blueprint_code(code));
    borrow_state_mut(state)?
        .housing
        .last_imported_room_blueprint_code = code;
    Ok(0)
}

#[cfg(feature = "housing-blueprints")]
fn get_export_availability(state: &mut LuaState) -> LuaResult<u32> {
    let availability = { borrow_state(state)?.housing.blueprint_export_availability };
    state.push(Val::Num(f64::from(availability)));
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn get_feature_availability(state: &mut LuaState) -> LuaResult<u32> {
    let availability = { borrow_state(state)?.housing.blueprint_feature_availability };
    state.push(Val::Num(f64::from(availability)));
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn get_import_availability(state: &mut LuaState) -> LuaResult<u32> {
    let availability = { borrow_state(state)?.housing.blueprint_import_availability };
    state.push(Val::Num(f64::from(availability)));
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn apply_pet_to_selected_decor(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.housing.selected_decor_pet_guid =
        Option::<String>::from_stack(state, 1)?;
    Ok(0)
}

#[cfg(feature = "housing-blueprints")]
fn get_selected_decor_pet_info(state: &mut LuaState) -> LuaResult<u32> {
    let pet_info = {
        let sim = borrow_state(state)?;
        sim.housing
            .selected_decor_pet_guid
            .clone()
            .map(|guid| (guid, sim.housing.selected_decor_pet_name.clone()))
    };
    match pet_info {
        Some((guid, name)) => {
            let table = selected_pet_table(state, &guid, name.as_deref());
            state.push(table);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn any_decor_placed_in_room(state: &mut LuaState) -> LuaResult<u32> {
    let room_id = i32::from_stack(state, 1)?;
    let has_decor = borrow_state(state)?
        .housing
        .rooms_with_decor
        .contains(&room_id);
    state.push(Val::Bool(has_decor));
    Ok(1)
}

#[cfg(feature = "retail-12-1-0")]
fn get_both_max_placement_budgets(state: &mut LuaState) -> LuaResult<u32> {
    let budgets = {
        let sim = borrow_state(state)?;
        (
            sim.housing.max_indoor_placement_budget,
            sim.housing.max_outdoor_placement_budget,
        )
    };
    push_optional_pair(state, budgets)
}

#[cfg(feature = "retail-12-1-0")]
fn get_both_spent_placement_budgets(state: &mut LuaState) -> LuaResult<u32> {
    let budgets = {
        let sim = borrow_state(state)?;
        (
            sim.housing.spent_indoor_placement_budget,
            sim.housing.spent_outdoor_placement_budget,
        )
    };
    push_optional_pair(state, budgets)
}

#[cfg(feature = "housing-blueprints")]
fn get_decor_assigned_pet_name(state: &mut LuaState) -> LuaResult<u32> {
    let decor_guid = string_arg_or_empty(state, 1)?;
    let pet_name = borrow_state(state)?
        .housing
        .decor_pet_names
        .get(&decor_guid)
        .cloned();
    push_optional_string(state, pet_name.as_deref());
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn get_decor_can_attach_pet(state: &mut LuaState) -> LuaResult<u32> {
    // HousingDecorUIDocumentation.lua:94–106: record ID, not an instance GUID.
    let decor_id = i32::from_stack(state, 1)?;
    let can_attach = borrow_state(state)?
        .housing
        .pet_attachable_decor_ids
        .contains(&decor_id);
    state.push(Val::Bool(can_attach));
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn get_max_pet_placement_budget(state: &mut LuaState) -> LuaResult<u32> {
    let budget = { borrow_state(state)?.housing.max_pet_placement_budget };
    push_optional_i32(state, budget);
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn get_spent_pet_placement_budget(state: &mut LuaState) -> LuaResult<u32> {
    let budget = { borrow_state(state)?.housing.spent_pet_placement_budget };
    push_optional_i32(state, budget);
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn get_base_room_floor(state: &mut LuaState) -> LuaResult<u32> {
    let room_id = i32::from_stack(state, 1)?;
    let floor = borrow_state(state)?
        .housing
        .base_room_floors
        .get(&room_id)
        .copied();
    push_optional_i32(state, floor);
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn get_room_player_is_in(state: &mut LuaState) -> LuaResult<u32> {
    let room_id = { borrow_state(state)?.housing.room_player_is_in };
    push_optional_i32(state, room_id);
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn get_selected_blueprint_floorplan(state: &mut LuaState) -> LuaResult<u32> {
    let floorplan = { borrow_state(state)?.housing.selected_blueprint_floorplan };
    push_optional_i32(state, floorplan);
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn has_selected_blueprint_floorplan(state: &mut LuaState) -> LuaResult<u32> {
    let has_floorplan = borrow_state(state)?
        .housing
        .selected_blueprint_floorplan
        .is_some();
    state.push(Val::Bool(has_floorplan));
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn get_highest_occupied_floor_index(state: &mut LuaState) -> LuaResult<u32> {
    let (_, highest) = occupied_floor_range(state)?;
    state.push(Val::Num(f64::from(highest)));
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn get_lowest_occupied_floor_index(state: &mut LuaState) -> LuaResult<u32> {
    let (lowest, _) = occupied_floor_range(state)?;
    state.push(Val::Num(f64::from(lowest)));
    Ok(1)
}

/// `(lowest, highest)` floor holding a modeled room; an empty layout occupies only floor 0.
#[cfg(feature = "housing-blueprints")]
fn occupied_floor_range(state: &LuaState) -> LuaResult<(i32, i32)> {
    let sim = borrow_state(state)?;
    let floors = sim.housing.base_room_floors.values().copied();
    let lowest = floors.clone().min().unwrap_or(0);
    let highest = floors.max().unwrap_or(0);
    Ok((lowest, highest))
}

#[cfg(feature = "housing-blueprints")]
fn room_has_stairs(state: &mut LuaState) -> LuaResult<u32> {
    // Documented: invalid room GUIDs return false.
    let has_stairs = match room_arg(state) {
        Some(room) => borrow_state(state)?.housing.stairwell_rooms.contains(&room),
        None => false,
    };
    state.push(Val::Bool(has_stairs));
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn can_export_room(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED from Blizzard_HouseEditorLayoutModePin: a false result shows
    // ERR_HOUSING_LAYOUT_RESTRICTION_BASE_ROOM, so the base room is the refusal case.
    let can_export = room_arg(state).is_some_and(|room| {
        borrow_state(state).is_ok_and(|sim| {
            sim.housing.inside_owned_house
                && sim.housing.base_room_floors.contains_key(&room)
                && sim.housing.base_room != Some(room)
        })
    });
    state.push(Val::Bool(can_export));
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn can_export_type_from_current_location(state: &mut LuaState) -> LuaResult<u32> {
    let blueprint_type = Option::<i32>::from_stack(state, 1)?;
    let location_valid = {
        let housing = &borrow_state(state)?.housing;
        // INFERRED: interior-scoped types need the owned house, exterior the owned
        // plot, and a room export needs the player standing in a room.
        match blueprint_type {
            Some(BLUEPRINT_TYPE_HOUSE) => housing.inside_owned_house || housing.inside_owned_plot,
            Some(BLUEPRINT_TYPE_ROOM) => {
                housing.inside_owned_house && housing.room_player_is_in.is_some()
            }
            Some(BLUEPRINT_TYPE_INTERIOR) => housing.inside_owned_house,
            Some(BLUEPRINT_TYPE_EXTERIOR) => housing.inside_owned_plot,
            _ => false,
        }
    };
    state.push(Val::Bool(location_valid));
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn update_blueprint_string_from_input(state: &mut LuaState) -> LuaResult<u32> {
    let input = string_arg_or_empty(state, 1)?;
    // INFERRED: pasted blueprint hyperlinks normalize to their bare share code.
    let code = share_code_from_input(&input);
    if code.is_empty() {
        return Ok(0);
    }
    push_string(state, code);
    Ok(1)
}

#[cfg(feature = "housing-blueprints")]
fn share_code_from_input(input: &str) -> &str {
    let trimmed = input.trim();
    trimmed
        .split_once("|Hhousingblueprint:")
        .and_then(|(_, link)| link.split_once("|h"))
        .map_or(trimmed, |(code, _)| code)
}

#[cfg(feature = "housing-blueprints")]
fn get_all_max_placement_budgets(state: &mut LuaState) -> LuaResult<u32> {
    let budgets = {
        let housing = &borrow_state(state)?.housing;
        owned_location(housing).then(|| {
            (
                [
                    (BUDGET_TYPE_DECOR, housing.max_indoor_placement_budget),
                    (BUDGET_TYPE_PET_DECOR, housing.max_pet_placement_budget),
                ],
                [(BUDGET_TYPE_DECOR, housing.max_outdoor_placement_budget)],
            )
        })
    };
    push_budget_maps(state, budgets)
}

#[cfg(feature = "housing-blueprints")]
fn get_all_spent_placement_budgets(state: &mut LuaState) -> LuaResult<u32> {
    let budgets = {
        let housing = &borrow_state(state)?.housing;
        owned_location(housing).then(|| {
            (
                [
                    (BUDGET_TYPE_DECOR, housing.spent_indoor_placement_budget),
                    (BUDGET_TYPE_PET_DECOR, housing.spent_pet_placement_budget),
                ],
                [(BUDGET_TYPE_DECOR, housing.spent_outdoor_placement_budget)],
            )
        })
    };
    push_budget_maps(state, budgets)
}

#[cfg(feature = "housing-blueprints")]
fn owned_location(housing: &HousingState) -> bool {
    housing.inside_owned_house || housing.inside_owned_plot
}

/// Pushes `(interior, exterior)` HousingBudgetType maps, or two nils outside an
/// owned house/plot. Budget types the simulator does not track stay absent.
#[cfg(feature = "housing-blueprints")]
fn push_budget_maps(
    state: &mut LuaState,
    budgets: Option<([(i32, Option<i32>); 2], [(i32, Option<i32>); 1])>,
) -> LuaResult<u32> {
    let Some((interior, exterior)) = budgets else {
        state.push(Val::Nil);
        state.push(Val::Nil);
        return Ok(2);
    };
    let interior = budget_map(state, &interior);
    let exterior = budget_map(state, &exterior);
    state.push(interior);
    state.push(exterior);
    Ok(2)
}

#[cfg(feature = "housing-blueprints")]
fn budget_map(state: &mut LuaState, entries: &[(i32, Option<i32>)]) -> Val {
    let map = create_table(state);
    let Val::Table(table) = map else {
        unreachable!("create_table must return a table");
    };
    for (budget_type, amount) in entries {
        if let Some(amount) = amount {
            crate::lua_api::methods::table_set_num(
                state,
                table,
                f64::from(*budget_type),
                Val::Num(f64::from(*amount)),
            );
        }
    }
    map
}

/// Room identifiers are the simulator's numeric room keys; anything else is invalid.
#[cfg(feature = "housing-blueprints")]
fn room_arg(state: &LuaState) -> Option<i32> {
    match crate::lua_bridge::stack_val(state, 1) {
        Val::Num(room) if room.fract() == 0.0 => Some(room as i32),
        _ => None,
    }
}

#[cfg(feature = "housing-blueprints")]
fn string_arg_or_empty(state: &mut LuaState, index: i32) -> LuaResult<String> {
    Ok(Option::<String>::from_stack(state, index)?.unwrap_or_default())
}

#[cfg(feature = "housing-blueprints")]
fn push_string(state: &mut LuaState, value: &str) {
    let value = create_string(state, value);
    state.push(value);
}

#[cfg(feature = "housing-blueprints")]
fn push_optional_string(state: &mut LuaState, value: Option<&str>) {
    match value {
        Some(value) => push_string(state, value),
        None => state.push(Val::Nil),
    }
}

#[cfg(feature = "housing-blueprints")]
fn push_optional_i32(state: &mut LuaState, value: Option<i32>) {
    match value {
        Some(value) => state.push(Val::Num(f64::from(value))),
        None => state.push(Val::Nil),
    }
}

#[cfg(feature = "retail-12-1-0")]
fn push_optional_pair(state: &mut LuaState, pair: (Option<i32>, Option<i32>)) -> LuaResult<u32> {
    let Some(first) = pair.0 else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let Some(second) = pair.1 else {
        state.push(Val::Nil);
        return Ok(1);
    };
    state.push(Val::Num(f64::from(first)));
    state.push(Val::Num(f64::from(second)));
    Ok(2)
}

#[cfg(feature = "housing-blueprints")]
fn selected_pet_table(state: &mut LuaState, guid: &str, name: Option<&str>) -> Val {
    let table = create_table(state);
    let guid = create_string(state, guid);
    table_set(state, table, "petGUID", guid);
    if let Some(name) = name {
        let name = create_string(state, name);
        table_set(state, table, "petName", name);
    }
    table
}

#[cfg(feature = "housing-blueprints")]
fn blueprint_code(prefix: &str, blueprint_id: &str) -> String {
    format!("{prefix}{blueprint_id}")
}

#[cfg(feature = "housing-blueprints")]
fn is_valid_share_code(code: &str) -> bool {
    blueprint_type_for_code(code).is_some()
}

#[cfg(feature = "housing-blueprints")]
fn is_valid_room_blueprint_code(code: &str) -> bool {
    code.strip_prefix(ROOM_BLUEPRINT_CODE_PREFIX)
        .is_some_and(|id| !id.is_empty())
}

#[cfg(feature = "housing-blueprints")]
fn blueprint_type_for_code(code: &str) -> Option<i32> {
    if code
        .strip_prefix(BLUEPRINT_CODE_PREFIX)
        .is_some_and(|id| !id.is_empty())
    {
        Some(BLUEPRINT_TYPE_HOUSE)
    } else if is_valid_room_blueprint_code(code) {
        Some(BLUEPRINT_TYPE_ROOM)
    } else {
        None
    }
}
