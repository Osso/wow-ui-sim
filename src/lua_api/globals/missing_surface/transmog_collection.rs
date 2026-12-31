//! `C_TransmogCollection` probe surface backed by `WorldState.transmog_appearances`
//! and `WorldState.collected_transmogs`.

use super::ensure_namespace;
use crate::c_api::c_transmog_sets::ROW_INVENTORY_TYPE_OFFSET;
use crate::c_api::wardrobe_items;
use crate::lua_api::SimState;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set, table_set_num,
    val_to_string,
};
use crate::lua_api::state_types::{
    TransmogAppearance,
    character_world::{TransmogSearch, WorldState},
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::HashSet;

const DEFAULT_CLASS_FILTER: i32 = 2;
type StaticLuaFn = fn(&mut LuaState) -> LuaResult<u32>;
type StaticFunction = (&'static str, StaticLuaFn);

const APPEARANCE_QUERY_FUNCTIONS: &[StaticFunction] = &[
    ("GetAppearanceSources", get_appearance_sources),
    (
        "GetValidAppearanceSourcesForClass",
        get_valid_appearance_sources_for_class,
    ),
    ("GetSourceInfo", get_source_info),
    ("GetItemInfo", get_item_info),
    ("PlayerHasTransmog", player_has_transmog),
    (
        "PlayerHasTransmogByItemInfo",
        player_has_transmog_by_item_info,
    ),
    (
        "PlayerHasTransmogItemModifiedAppearance",
        player_has_transmog_item_modified_appearance,
    ),
    ("GetNumTransmogSources", get_num_transmog_sources),
    ("GetAllAppearanceSources", get_all_appearance_sources),
];

pub(super) fn register_transmog_collection_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_TransmogCollection")?;
    crate::c_api::journal_collected::register_has_any_appearance(state, table_ref)?;
    register_transmog_collection_appearance_queries(state, table_ref)?;
    register_transmog_collection_category_queries(state, table_ref)?;
    register_transmog_collection_flags(state, table_ref)?;
    register_transmog_collection_outfits(state, table_ref)?;
    // Forever custom-set shapes are VERIFIED in TransmogItemsDocumentation.lua;
    // this group's semantics are INFERRED from the existing Retail model.
    #[cfg(any(
        feature = "retail-12-0-0",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ))]
    crate::c_api::c_transmog_collection::register(state, table_ref)?;
    Ok(())
}

fn register_transmog_collection_appearance_queries(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    register_static_functions(state, table_ref, APPEARANCE_QUERY_FUNCTIONS)
}

fn register_transmog_collection_category_queries(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetCategoryAppearances",
        get_category_appearances,
    )?;
    table_set_rust_fn_static(state, table_ref, "GetCategoryInfo", get_category_info)?;
    table_set_rust_fn_static(state, table_ref, "PlayerKnowsSource", player_knows_source)?;
    Ok(())
}

fn register_transmog_collection_flags(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    register_transmog_filter_defaults(state, table_ref)?;
    register_transmog_source_filters(state, table_ref)?;
    register_transmog_filter_counts(state, table_ref)?;
    register_static_functions(
        state,
        table_ref,
        &[
            ("IsSearchInProgress", return_false),
            ("IsAppearanceHiddenVisual", is_appearance_hidden_visual),
            #[cfg(not(feature = "retail-12-0-0"))]
            (
                "GetShowMissingSourceInItemTooltips",
                get_show_missing_source_in_item_tooltips,
            ),
        ],
    )
}

fn register_transmog_filter_defaults(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    register_static_functions(
        state,
        table_ref,
        &[
            ("GetClassFilter", get_class_filter),
            ("SetClassFilter", set_class_filter),
            ("SetSearchAndFilterCategory", set_search_and_filter_category),
            ("GetCollectedShown", get_collected_shown),
            ("GetUncollectedShown", get_uncollected_shown),
            ("SetCollectedShown", set_collected_shown),
            ("SetUncollectedShown", set_uncollected_shown),
            ("GetAllFactionsShown", get_all_factions_shown),
            ("GetAllRacesShown", get_all_races_shown),
            ("SetAllFactionsShown", set_all_factions_shown),
            ("SetAllRacesShown", set_all_races_shown),
            ("SetAllSourceTypeFilters", set_all_source_type_filters),
            ("SetSourceTypeFilter", set_source_type_filter),
            ("IsUsingDefaultFilters", is_using_default_filters),
            ("SetDefaultFilters", set_default_filters),
            ("SetSearch", set_search),
            ("ClearSearch", clear_search),
            ("EndSearch", end_search),
            ("SearchSize", search_size),
            ("SearchProgress", search_progress),
            ("IsSearchDBLoading", return_false),
        ],
    )
}

fn register_transmog_source_filters(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    register_static_functions(
        state,
        table_ref,
        &[
            ("IsValidTransmogSource", is_valid_transmog_source),
            ("IsSourceTypeFilterChecked", is_source_type_filter_checked),
        ],
    )
}

fn register_transmog_filter_counts(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    register_static_functions(
        state,
        table_ref,
        &[
            (
                "GetFilteredCategoryCollectedCount",
                get_filtered_category_collected_count,
            ),
            ("GetFilteredCategoryTotal", get_filtered_category_total),
        ],
    )
}

fn register_transmog_collection_outfits(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    #[cfg(not(feature = "retail-12-0-5"))]
    table_set_rust_fn_static(state, table_ref, "GetIllusions", get_illusions)?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetAppearanceCameraID",
        get_appearance_camera_id,
    )?;
    register_retail_ui86_transmog_surface(state, table_ref)
}

/// INFERRED (retail-ui86): by-source camera query and usable refresh
/// were missing. Retail matches their secure-publication rows; Mists declares both.
#[cfg(any(modern_retail_api, feature = "client-mists"))]
fn register_retail_ui86_transmog_surface(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetAppearanceCameraIDBySource",
        get_appearance_camera_id_by_source,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "UpdateUsableAppearances",
        update_usable_appearances,
    )
}

#[cfg(not(any(modern_retail_api, feature = "client-mists")))]
fn register_retail_ui86_transmog_surface(
    _state: &mut LuaState,
    _table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    Ok(())
}

fn register_static_functions(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    functions: &[StaticFunction],
) -> LuaResult<()> {
    for (name, function) in functions {
        table_set_rust_fn_static(state, table_ref, name, *function)?;
    }
    Ok(())
}

fn get_appearance_sources(state: &mut LuaState) -> LuaResult<u32> {
    let visual_id = i32::from_stack(state, 1)?;
    push_appearance_sources(state, visual_id)
}

fn get_valid_appearance_sources_for_class(state: &mut LuaState) -> LuaResult<u32> {
    let visual_id = i32::from_stack(state, 1)?;
    let _class_id = i32::from_stack(state, 2)?;
    push_appearance_sources(state, visual_id)
}

fn push_appearance_sources(state: &mut LuaState, visual_id: i32) -> LuaResult<u32> {
    let appearances = transmog_appearances(state, Some(visual_id), None);
    let array = create_table(state);
    let Val::Table(array_ref) = array else {
        state.push(Val::Nil);
        return Ok(1);
    };

    for (index, appearance) in appearances.iter().enumerate() {
        let row = appearance_row(state, appearance, None);
        table_set_num(state, array_ref, (index + 1) as f64, row);
    }

    state.push(array);
    Ok(1)
}

fn get_source_info(state: &mut LuaState) -> LuaResult<u32> {
    let source_id = i32::from_stack(state, 1)?;
    let appearance = transmog_appearance(state, source_id).or_else(|| {
        if has_collected_transmog(state, source_id) {
            Some(TransmogAppearance {
                source_id,
                visual_id: 0,
                category_id: 0,
                item_id: source_id,
                is_collected: true,
                source_type: 0,
                item_mod_id: 0,
                inventory_type: None,
            })
        } else {
            None
        }
    });

    let Some(appearance) = appearance else {
        state.push(Val::Nil);
        return Ok(1);
    };

    let row = appearance_row(state, &appearance, None);
    state.push(row);
    Ok(1)
}

fn player_has_transmog(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = i32::from_stack(state, 1)?;
    let modifier = Option::<i32>::from_stack(state, 2)?.unwrap_or(0);
    let collected = borrow_state(state)?
        .world
        .has_collected_item(item_id, Some(modifier));
    state.push(Val::Bool(collected));
    Ok(1)
}

fn player_has_transmog_by_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(item_id) = parse_item_id_from_val(state, stack_val(state, 1)) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let collected = borrow_state(state)?
        .world
        .has_collected_item(item_id as i32, None);
    state.push(Val::Bool(collected));
    Ok(1)
}

/// `GetItemInfo(itemInfo)` -> `itemAppearanceID, itemModifiedAppearanceID` for the
/// item's base (lowest modifier) appearance; returns nothing for items without one.
/// The item's own look, without a changed appearance.
pub(crate) fn item_look(world: &WorldState, item_id: u32) -> Option<&TransmogAppearance> {
    world
        .transmog_appearances
        .iter()
        .filter(|appearance| appearance.item_id == item_id as i32)
        .min_by_key(|appearance| appearance.item_mod_id)
}

fn get_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(item_id) = parse_item_id_from_val(state, stack_val(state, 1)) else {
        return Ok(0);
    };
    let appearance = item_look(&borrow_state(state)?.world, item_id)
        .map(|appearance| (appearance.visual_id, appearance.source_id));
    let Some((visual_id, source_id)) = appearance else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(visual_id)));
    state.push(Val::Num(f64::from(source_id)));
    Ok(2)
}

fn player_has_transmog_item_modified_appearance(state: &mut LuaState) -> LuaResult<u32> {
    let source_id = i32::from_stack(state, 1)?;
    let collected = source_is_collected(state, source_id);
    state.push(Val::Bool(collected));
    Ok(1)
}

fn source_is_collected(state: &mut LuaState, source_id: i32) -> bool {
    match transmog_appearance(state, source_id) {
        Some(appearance) => appearance.is_collected,
        None => has_collected_transmog(state, source_id),
    }
}

fn get_num_transmog_sources(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(7.0));
    Ok(1)
}

/// `CollectionsUtil.lua:414` reads the source IDs of a look from it.
fn get_all_appearance_sources(state: &mut LuaState) -> LuaResult<u32> {
    let visual_id = i32::from_stack(state, 1)?;
    let array = create_table(state);
    if let Val::Table(array_ref) = array {
        let sources = transmog_appearances(state, Some(visual_id), None);
        for (index, appearance) in sources.iter().enumerate() {
            let source = Val::Num(f64::from(appearance.source_id));
            table_set_num(state, array_ref, (index + 1) as f64, source);
        }
    }
    state.push(array);
    Ok(1)
}

fn get_category_appearances(state: &mut LuaState) -> LuaResult<u32> {
    let category_id = i32::from_stack(state, 1)?;
    let appearances = visible_looks(state, Some(category_id));
    let array = create_table(state);
    let Val::Table(array_ref) = array else {
        state.push(Val::Nil);
        return Ok(1);
    };

    for (index, appearance) in appearances.iter().enumerate() {
        let row = appearance_row(state, appearance, Some((index + 1) as i32));
        table_set_num(state, array_ref, (index + 1) as f64, row);
    }

    state.push(array);
    Ok(1)
}

fn get_category_info(state: &mut LuaState) -> LuaResult<u32> {
    let category_id = i32::from_stack(state, 1)?;
    let info = category_info(category_id);
    let category_name = create_string(state, info.name);
    state.push(category_name);
    for flag in [
        info.is_weapon,
        info.can_have_illusions,
        info.can_main_hand,
        info.can_off_hand,
        info.can_ranged,
    ] {
        state.push(Val::Bool(flag));
    }
    Ok(6)
}

/// INFERRED: the same fact as `GetAppearanceInfoBySource().sourceIsKnown`. A
/// source without supplied details is known when it is collected.
fn player_knows_source(state: &mut LuaState) -> LuaResult<u32> {
    let source_id = i32::from_stack(state, 1)?;
    #[cfg(collections_api)]
    let supplied = borrow_state(state)?
        .collection_observation
        .supplied_source_is_known(i64::from(source_id));
    #[cfg(not(collections_api))]
    let supplied: Option<bool> = None;
    let known = supplied.unwrap_or_else(|| source_is_collected(state, source_id));
    state.push(Val::Bool(known));
    Ok(1)
}

fn is_appearance_hidden_visual(state: &mut LuaState) -> LuaResult<u32> {
    let _visual_id = i32::from_stack(state, 1)?;
    state.push(Val::Bool(false));
    Ok(1)
}

fn is_source_type_filter_checked(state: &mut LuaState) -> LuaResult<u32> {
    let source_type = i32::from_stack(state, 1).unwrap_or_default();
    let checked = borrow_state(state)
        .map(|sim| source_type_filter_enabled(&sim.world, source_type))
        .unwrap_or(false);
    state.push(Val::Bool(checked));
    Ok(1)
}

fn source_type_filter_enabled(world: &WorldState, source_type: i32) -> bool {
    world.transmog_source_type_filters.contains(&source_type)
}

fn is_valid_transmog_source(state: &mut LuaState) -> LuaResult<u32> {
    let source_type = i32::from_stack(state, 1).unwrap_or_default();
    state.push(Val::Bool((1..=7).contains(&source_type)));
    Ok(1)
}

fn get_filtered_category_collected_count(state: &mut LuaState) -> LuaResult<u32> {
    let category_id = i32::from_stack(state, 1)?;
    let count = visible_looks(state, Some(category_id))
        .iter()
        .filter(|appearance| appearance.is_collected)
        .count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_filtered_category_total(state: &mut LuaState) -> LuaResult<u32> {
    let category_id = i32::from_stack(state, 1)?;
    let count = visible_looks(state, Some(category_id)).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_class_filter(state: &mut LuaState) -> LuaResult<u32> {
    let class_filter = borrow_state(state)
        .map(|sim| sim.world.transmog_class_filter)
        .unwrap_or(DEFAULT_CLASS_FILTER);
    state.push(Val::Num(class_filter as f64));
    Ok(1)
}

fn set_class_filter(state: &mut LuaState) -> LuaResult<u32> {
    let class_filter = i32::from_stack(state, 1).unwrap_or(DEFAULT_CLASS_FILTER);
    borrow_state_mut(state)?.world.transmog_class_filter = class_filter;
    Ok(0)
}

fn get_collected_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = borrow_state(state)
        .map(|sim| sim.world.transmog_collected_shown)
        .unwrap_or(true);
    state.push(Val::Bool(shown));
    Ok(1)
}

fn get_uncollected_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = borrow_state(state)
        .map(|sim| sim.world.transmog_uncollected_shown)
        .unwrap_or(true);
    state.push(Val::Bool(shown));
    Ok(1)
}

fn set_collected_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = bool::from_stack(state, 1).unwrap_or(true);
    borrow_state_mut(state)?.world.transmog_collected_shown = shown;
    Ok(0)
}

fn set_uncollected_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = bool::from_stack(state, 1).unwrap_or(true);
    borrow_state_mut(state)?.world.transmog_uncollected_shown = shown;
    Ok(0)
}

fn get_all_factions_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = borrow_state(state)
        .map(|sim| sim.world.transmog_all_factions_shown)
        .unwrap_or(false);
    state.push(Val::Bool(shown));
    Ok(1)
}

fn get_all_races_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = borrow_state(state)
        .map(|sim| sim.world.transmog_all_races_shown)
        .unwrap_or(false);
    state.push(Val::Bool(shown));
    Ok(1)
}

fn set_all_factions_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = bool::from_stack(state, 1).unwrap_or(false);
    borrow_state_mut(state)?.world.transmog_all_factions_shown = shown;
    Ok(0)
}

fn set_all_races_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = bool::from_stack(state, 1).unwrap_or(false);
    borrow_state_mut(state)?.world.transmog_all_races_shown = shown;
    Ok(0)
}

fn set_all_source_type_filters(state: &mut LuaState) -> LuaResult<u32> {
    let checked = bool::from_stack(state, 1).unwrap_or(true);
    let mut sim = borrow_state_mut(state)?;
    sim.world.transmog_source_type_filters.clear();
    if checked {
        sim.world.transmog_source_type_filters.extend(1..=7);
    }
    Ok(0)
}

fn set_source_type_filter(state: &mut LuaState) -> LuaResult<u32> {
    let source_type = i32::from_stack(state, 1).unwrap_or_default();
    let checked = bool::from_stack(state, 2).unwrap_or(true);
    let mut sim = borrow_state_mut(state)?;
    if checked {
        sim.world.transmog_source_type_filters.insert(source_type);
    } else {
        sim.world.transmog_source_type_filters.remove(&source_type);
    }
    Ok(0)
}

fn is_using_default_filters(state: &mut LuaState) -> LuaResult<u32> {
    let is_default = borrow_state(state)
        .map(|sim| {
            sim.world.transmog_collected_shown
                && sim.world.transmog_uncollected_shown
                && !sim.world.transmog_all_factions_shown
                && !sim.world.transmog_all_races_shown
                && sim.world.transmog_class_filter == DEFAULT_CLASS_FILTER
                && (1..=7).all(|source| sim.world.transmog_source_type_filters.contains(&source))
                && sim.world.transmog_source_type_filters.len() == 7
        })
        .unwrap_or(false);
    state.push(Val::Bool(is_default));
    Ok(1)
}

fn set_default_filters(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.world.transmog_collected_shown = true;
    sim.world.transmog_uncollected_shown = true;
    sim.world.transmog_all_factions_shown = false;
    sim.world.transmog_all_races_shown = false;
    sim.world.transmog_class_filter = DEFAULT_CLASS_FILTER;
    sim.world.transmog_source_type_filters.clear();
    sim.world.transmog_source_type_filters.extend(1..=7);
    Ok(0)
}

fn set_search_and_filter_category(state: &mut LuaState) -> LuaResult<u32> {
    let _category_id = i32::from_stack(state, 1).unwrap_or_default();
    Ok(0)
}

fn set_search(state: &mut LuaState) -> LuaResult<u32> {
    let search_type = i32::from_stack(state, 1).unwrap_or_default();
    let text = String::from_stack(state, 2).unwrap_or_default();
    borrow_state_mut(state)?
        .world
        .transmog_search_text
        .insert(search_type, text);
    state.push(Val::Bool(true));
    Ok(1)
}

fn clear_search(state: &mut LuaState) -> LuaResult<u32> {
    let search_type = i32::from_stack(state, 1).unwrap_or_default();
    borrow_state_mut(state)?
        .world
        .transmog_search_text
        .remove(&search_type);
    Ok(0)
}

fn end_search(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.world.transmog_search_text.clear();
    Ok(0)
}

fn search_size(state: &mut LuaState) -> LuaResult<u32> {
    let _search_type = i32::from_stack(state, 1).unwrap_or_default();
    let count = visible_looks(state, None).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn search_progress(state: &mut LuaState) -> LuaResult<u32> {
    search_size(state)
}

fn return_false(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-0"))]
fn get_show_missing_source_in_item_tooltips(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-5"))]
fn get_illusions(state: &mut LuaState) -> LuaResult<u32> {
    let array = empty_array(state);
    state.push(array);
    Ok(1)
}

fn get_appearance_camera_id(state: &mut LuaState) -> LuaResult<u32> {
    let _appearance_id = i32::from_stack(state, 1)?;
    state.push(Val::Num(0.0));
    Ok(1)
}

#[cfg(any(modern_retail_api, feature = "client-mists"))]
/// Permanent-workaround classification (retail-ui86): permanent 3D-gap
/// placeholder in `lua_api/workarounds/permanent/` scope — the camera
/// ID feeds only 3D model-scene camera setup, an intentionally
/// unsupported domain (AGENTS.md, Intentional Gaps); no camera data
/// is modeled. Kept inline under the Retail-gated `c_api` surface
/// (existing pattern allows a comment reference; cf. plain
/// `GetAppearanceCameraID` above). VERIFIED (retail-ui87 Q3): an
/// integer is always published (never nil); unknown-source zero is
/// INFERRED there (ui87:237-246). Known-source zero here is a
/// simulator placeholder only — native value UNKNOWN; zero is not
/// claimed as native behavior. Equality with the plain variant is
/// UNKNOWN and is not asserted. Calls are recorded for test
/// receipts (`transmog_camera_calls`).
fn get_appearance_camera_id_by_source(state: &mut LuaState) -> LuaResult<u32> {
    let _source_id = i32::from_stack(state, 1)?;
    let _variation = Option::<i32>::from_stack(state, 2)?;
    borrow_state_mut(state)?.transmog_camera_calls += 1;
    state.push(Val::Num(0.0));
    Ok(1)
}

#[cfg(any(modern_retail_api, feature = "client-mists"))]
/// VERIFIED (retail-ui87 Q3a): retained text proves only that a native
/// update helper runs; no usable-flag predicate is shown. Recorded
/// no-op (retail-ui86): counts the call and mutates no collected or
/// known state, so `PlayerKnowsSource` does not change.
fn update_usable_appearances(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.transmog_usable_refreshes += 1;
    Ok(0)
}

fn appearance_row(
    state: &mut LuaState,
    appearance: &TransmogAppearance,
    ui_order: Option<i32>,
) -> Val {
    let row = create_table(state);
    set_number_field(state, row, "sourceID", appearance.source_id);
    set_number_field(state, row, "visualID", appearance.visual_id);
    set_number_field(state, row, "categoryID", appearance.category_id);
    set_number_field(state, row, "itemID", appearance.item_id);
    if let Some(inv_type) = appearance.inventory_type {
        let row_type = inv_type + ROW_INVENTORY_TYPE_OFFSET;
        set_number_field(state, row, "invType", row_type);
    }
    set_bool_field(state, row, "isCollected", appearance.is_collected);
    set_bool_field(state, row, "playerCanCollect", true);
    set_bool_field(state, row, "canDisplayOnPlayer", true);
    set_bool_field(state, row, "isUsable", true);
    set_bool_field(state, row, "isValidSourceForPlayer", true);
    set_bool_field(state, row, "isHideVisual", false);
    set_bool_field(state, row, "isFavorite", false);
    set_number_field(state, row, "sourceType", appearance.source_type);
    set_number_field(state, row, "itemModID", appearance.item_mod_id);
    set_item_identity_fields(state, row, appearance);
    if let Some(ui_order) = ui_order {
        set_number_field(state, row, "uiOrder", ui_order);
    }
    row
}

/// INFERRED: an item without a catalog row keeps a numbered name and epic quality.
fn set_item_identity_fields(state: &mut LuaState, row: Val, appearance: &TransmogAppearance) {
    let identity = borrow_state(state)
        .ok()
        .and_then(|sim| wardrobe_items::identity(&sim, appearance));
    let (name, quality) = match identity {
        Some((name, quality)) => (create_string(state, name), quality),
        None => {
            let name = format!("Item {}", appearance.item_id);
            (create_string(state, &name), 4)
        }
    };
    set_number_field(state, row, "quality", quality);
    table_set(state, row, "name", name);
}

fn set_number_field(state: &mut LuaState, table: Val, key: &str, value: i32) {
    table_set(state, table, key, Val::Num(value as f64));
}

fn set_bool_field(state: &mut LuaState, table: Val, key: &str, value: bool) {
    table_set(state, table, key, Val::Bool(value));
}

fn empty_array(state: &mut LuaState) -> Val {
    create_table(state)
}

fn has_collected_transmog(state: &LuaState, id: i32) -> bool {
    borrow_state(state)
        .map(|sim| sim.world.collected_transmogs.contains(&id))
        .unwrap_or(false)
}

fn transmog_appearance(state: &LuaState, source_id: i32) -> Option<TransmogAppearance> {
    borrow_state(state)
        .ok()?
        .world
        .transmog_appearances
        .iter()
        .find(|appearance| appearance.source_id == source_id)
        .cloned()
}

/// The looks that the active filters show: one row for each visual. A look is
/// collected through any of its sources, also one that the filters hide.
fn visible_looks(state: &LuaState, category_id: Option<i32>) -> Vec<TransmogAppearance> {
    let Ok(sim) = borrow_state(state) else {
        return Vec::new();
    };
    let world = &sim.world;
    let collected: HashSet<i32> = matching_transmog_appearances(world, None, None)
        .filter(|row| row.is_collected)
        .map(|row| row.visual_id)
        .collect();
    let mut listed = HashSet::new();
    matching_transmog_appearances(world, None, category_id)
        .filter(|row| source_filter_allows(world, row))
        .filter(|row| search_filter_allows(&sim, row))
        .filter(|row| wardrobe_items::suits_player(&sim, row))
        .filter(|row| listed.insert(row.visual_id))
        .map(|row| TransmogAppearance {
            is_collected: collected.contains(&row.visual_id),
            ..row.clone()
        })
        .filter(|look| collection_filter_allows(world, look))
        .collect()
}

fn transmog_appearances(
    state: &LuaState,
    visual_id: Option<i32>,
    category_id: Option<i32>,
) -> Vec<TransmogAppearance> {
    borrow_state(state)
        .map(|sim| {
            matching_transmog_appearances(&sim.world, visual_id, category_id)
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

fn matching_transmog_appearances(
    world: &WorldState,
    visual_id: Option<i32>,
    category_id: Option<i32>,
) -> impl Iterator<Item = &TransmogAppearance> {
    world
        .transmog_appearances
        .iter()
        .filter(move |appearance| visual_id.is_none_or(|id| appearance.visual_id == id))
        .filter(move |appearance| category_id.is_none_or(|id| appearance.category_id == id))
}

fn collection_filter_allows(world: &WorldState, appearance: &TransmogAppearance) -> bool {
    if appearance.is_collected {
        world.transmog_collected_shown
    } else {
        world.transmog_uncollected_shown
    }
}

fn source_filter_allows(world: &WorldState, appearance: &TransmogAppearance) -> bool {
    world
        .transmog_source_type_filters
        .contains(&appearance.source_type)
}

fn search_filter_allows(sim: &SimState, appearance: &TransmogAppearance) -> bool {
    let Some(search_text) = sim.world.transmog_search(TransmogSearch::Items) else {
        return true;
    };
    let needle = search_text.to_lowercase();
    if wardrobe_items::identity(sim, appearance)
        .is_some_and(|(name, _)| name.to_lowercase().contains(&needle))
    {
        return true;
    }
    [
        appearance.source_id.to_string(),
        appearance.visual_id.to_string(),
        appearance.item_id.to_string(),
        appearance.category_id.to_string(),
    ]
    .iter()
    .any(|value| value.contains(&needle))
}

/// Name and capabilities of an `Enum.TransmogCollectionType` value.
struct CategoryInfo {
    name: &'static str,
    is_weapon: bool,
    can_have_illusions: bool,
    can_main_hand: bool,
    can_off_hand: bool,
    can_ranged: bool,
}

impl CategoryInfo {
    const fn armor(name: &'static str) -> Self {
        Self {
            name,
            is_weapon: false,
            can_have_illusions: false,
            can_main_hand: false,
            can_off_hand: false,
            can_ranged: false,
        }
    }

    const fn main_hand(name: &'static str) -> Self {
        Self {
            is_weapon: true,
            can_have_illusions: true,
            can_main_hand: true,
            ..Self::armor(name)
        }
    }

    const fn one_hand(name: &'static str) -> Self {
        Self {
            can_off_hand: true,
            ..Self::main_hand(name)
        }
    }

    const fn off_hand(name: &'static str) -> Self {
        Self {
            is_weapon: true,
            can_off_hand: true,
            ..Self::armor(name)
        }
    }

    /// INFERRED: only a client that shows a ranged transmog slot reports `canRanged`;
    /// the others use bows and guns in the main hand. PTR vendor code has the slot too,
    /// but skips it while `C_PaperDollInfo.IsRangedSlotShown()` is false, as it is there.
    const fn ranged(name: &'static str) -> Self {
        let has_slot = cfg!(any(feature = "client-mists", feature = "client-wowforever"));
        Self {
            can_main_hand: !has_slot,
            can_ranged: has_slot,
            ..Self::main_hand(name)
        }
    }
}

fn category_info(category_id: i32) -> CategoryInfo {
    match category_id {
        1 => CategoryInfo::armor("Head"),
        2 => CategoryInfo::armor("Shoulder"),
        3 => CategoryInfo::armor("Back"),
        4 => CategoryInfo::armor("Chest"),
        5 => CategoryInfo::armor("Shirt"),
        6 => CategoryInfo::armor("Tabard"),
        7 => CategoryInfo::armor("Wrist"),
        8 => CategoryInfo::armor("Hands"),
        9 => CategoryInfo::armor("Waist"),
        10 => CategoryInfo::armor("Legs"),
        11 => CategoryInfo::armor("Feet"),
        _ => weapon_category_info(category_id),
    }
}

fn weapon_category_info(category_id: i32) -> CategoryInfo {
    match category_id {
        12 => CategoryInfo::ranged("Wands"),
        13 => CategoryInfo::one_hand("One-Handed Axes"),
        14 => CategoryInfo::one_hand("One-Handed Swords"),
        15 => CategoryInfo::one_hand("One-Handed Maces"),
        16 => CategoryInfo::one_hand("Daggers"),
        17 => CategoryInfo::one_hand("Fist Weapons"),
        18 => CategoryInfo::off_hand("Shield"),
        19 => CategoryInfo::off_hand("Held In Off-hand"),
        20 => CategoryInfo::main_hand("Two-Handed Axes"),
        21 => CategoryInfo::main_hand("Two-Handed Swords"),
        22 => CategoryInfo::main_hand("Two-Handed Maces"),
        23 => CategoryInfo::main_hand("Staff"),
        24 => CategoryInfo::main_hand("Polearms"),
        25 => CategoryInfo::ranged("Bows"),
        26 => CategoryInfo::ranged("Guns"),
        27 => CategoryInfo::ranged("Crossbows"),
        _ => CategoryInfo::armor(""),
    }
}

fn parse_item_id_from_val(state: &LuaState, value: Val) -> Option<u32> {
    match value {
        Val::Num(number) if number > 0.0 => Some(number as u32),
        Val::Str(_) => {
            let text = val_to_string(state, value)?;
            parse_prefixed_id(&text, "item").or_else(|| text.parse().ok())
        }
        _ => None,
    }
}

fn parse_prefixed_id(value: &str, prefix: &str) -> Option<u32> {
    let prefixed = format!("|H{prefix}:");
    if let Some(start) = value.find(&prefixed) {
        let digits: String = value[start + prefixed.len()..]
            .chars()
            .take_while(|ch| ch.is_ascii_digit())
            .collect();
        return digits.parse().ok();
    }

    let bare = format!("{prefix}:");
    if let Some(start) = value.find(&bare) {
        let digits: String = value[start + bare.len()..]
            .chars()
            .take_while(|ch| ch.is_ascii_digit())
            .collect();
        return digits.parse().ok();
    }

    None
}
