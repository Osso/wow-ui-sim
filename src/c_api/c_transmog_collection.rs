//! Owned custom-set storage; native validation and persistence are not modeled.
// C_TransmogCollection.AreAllCollectionTypeFiltersChecked: TransmogItemsDocumentation.lua:27.
// C_TransmogCollection.AreAllSourceTypeFiltersChecked: TransmogItemsDocumentation.lua:36.

#[cfg(feature = "retail-12-0-5")]
pub(crate) mod illusion_catalog;
mod illusion_info;
#[cfg(feature = "retail-12-0-5")]
mod illusions;
pub use illusion_info::IllusionInfo;
#[cfg(any(feature = "retail-12-0-5", collections_api))]
pub(crate) use illusion_info::write_illusion_fields;

mod appearance_source_info;
pub(crate) mod appearance_sources;
pub use appearance_source_info::AppearanceSourceInfo;
pub(crate) use appearance_source_info::read_source_info;

mod hyperlinks;

use std::collections::BTreeMap;

use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set,
    table_set_num,
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

#[derive(Debug)]
pub struct CustomSets {
    pub max_sets: usize,
    last_id: i32,
    records: BTreeMap<i32, CustomSet>,
}

impl Default for CustomSets {
    fn default() -> Self {
        // INFERRED local capacity, not a verified native limit.
        Self {
            max_sets: 30,
            last_id: 0,
            records: BTreeMap::new(),
        }
    }
}

pub(crate) fn valid_name(name: &str) -> bool {
    // INFERRED: nonblank names of at most 128 characters, no control characters.
    !name.trim().is_empty() && name.chars().count() <= 128 && !name.chars().any(char::is_control)
}

#[derive(Debug, Clone)]
struct CustomSet {
    name: String,
    icon: i32,
    items: Vec<ItemTransmogInfo>,
}

pub(crate) use crate::lua_api::state_types::data::transmog_collection_types::ItemTransmogInfo;

pub(crate) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    #[cfg(feature = "retail-12-0-5")]
    illusions::register(state, table)?;
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        table,
        "IsSpellItemEnchantmentHiddenVisual",
        hidden_enchantment,
    )?;
    table_set_rust_fn_static(
        state,
        table,
        "IsAppearanceHiddenVisual",
        is_appearance_hidden_visual,
    )?;
    appearance_sources::register(state, table)?;
    #[cfg(collections_api)]
    register_category_counts(state, table)?;
    #[cfg(collections_api)]
    table_set_rust_fn_static(state, table, "PlayerCanCollectSource", can_collect_source)?;
    #[cfg(modern_retail_api)]
    table_set_rust_fn_static(
        state,
        table,
        "GetInspectItemTransmogInfoList",
        get_inspect_transmog,
    )?;
    register_custom_set_queries(state, table)
}

/// The sources of the items "Hidden Helm", "Hidden Cloak" and so on, one for each armor slot. They are
/// equal in the `ItemModifiedAppearance` rows of Retail 12.1.5, PTR 12.1.7 and Forever 1.60.1.
const HIDDEN_APPEARANCES: [i32; 11] = [
    77343, 77344, 77345, 83202, 83203, 84223, 94331, 104602, 104603, 104604, 198608,
];

/// INFERRED: the stock callers give a source ID as `appearanceID`.
fn is_appearance_hidden_visual(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    state.push(Val::Bool(HIDDEN_APPEARANCES.contains(&id)));
    Ok(1)
}

// Forever 70707 TransmogItemsDocumentation.lua:794; Retail :784.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn hidden_enchantment(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let hidden = {
        let sim = borrow_state(state)?;
        let mut illusions = sim.transmog_illusions.iter();
        sim.hidden_spell_item_enchantments.contains(&id)
            || illusions.any(|row| row.source_id == id && row.is_hide_visual)
    };
    state.push(Val::Bool(hidden));
    Ok(1)
}

// Retail TransmogItemsDocumentation.lua:495; INFERRED per inspected GUID.
#[cfg(modern_retail_api)]
fn get_inspect_transmog(state: &mut LuaState) -> LuaResult<u32> {
    let items = {
        let sim = borrow_state(state)?;
        sim.inspect_honor
            .selected_guid
            .as_ref()
            .and_then(|guid| sim.inspect_transmog.get(guid))
            .cloned()
    };
    let Some(items) = items else { return Ok(0) };
    let list = build_items(state, &items);
    state.push(list);
    Ok(1)
}

#[cfg(modern_retail_api)]
pub(crate) fn set_inspect_transmog(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let items = read_items(state, 2)?;
    borrow_state_mut(state)?
        .inspect_transmog
        .insert(guid, items);
    Ok(0)
}

fn register_custom_set_queries(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    for (name, handler) in [
        (
            "NewCustomSet",
            new_custom_set as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("GetCustomSets", get_custom_sets),
        ("GetCustomSetInfo", get_custom_set_info),
        ("GetCustomSetItemTransmogInfoList", get_custom_set_items),
        ("ModifyCustomSet", modify_custom_set),
        ("RenameCustomSet", rename_custom_set),
        ("DeleteCustomSet", delete_custom_set),
        ("GetNumMaxCustomSets", get_max_custom_sets),
        ("IsValidCustomSetName", is_valid_custom_set_name),
        (
            "GetCustomSetHyperlinkFromItemTransmogInfoList",
            hyperlinks::encode,
        ),
        (
            "GetItemTransmogInfoListFromCustomSetHyperlink",
            hyperlinks::decode,
        ),
    ] {
        table_set_rust_fn_static(state, table, name, handler)?;
    }
    Ok(())
}

fn read_item_id(state: &mut LuaState, row: Val, key: &str) -> LuaResult<i32> {
    let Val::Num(value) = table_get(state, row, key) else {
        return Err(rilua::runtime_error(format!(
            "ItemTransmogInfo.{key} requires a number"
        )));
    };
    Ok(value as i32)
}

fn read_items(state: &mut LuaState, index: i32) -> LuaResult<Vec<ItemTransmogInfo>> {
    let Val::Table(list) = stack_val(state, index) else {
        return Err(rilua::runtime_error(
            "itemTransmogInfoList requires a table",
        ));
    };
    let count = state
        .gc
        .tables
        .get(list)
        .ok_or_else(|| rilua::runtime_error("invalid item list"))?
        .len(&state.gc.string_arena);
    let mut items = Vec::with_capacity(count);
    for index in 1..=count {
        let row = state
            .gc
            .tables
            .get(list)
            .ok_or_else(|| rilua::runtime_error("invalid item list"))?
            .get_int(index as i64);
        if !matches!(row, Val::Table(_)) {
            return Err(rilua::runtime_error(format!(
                "itemTransmogInfoList[{index}] requires a table"
            )));
        }
        items.push(ItemTransmogInfo {
            appearance_id: read_item_id(state, row, "appearanceID")?,
            secondary_appearance_id: read_item_id(state, row, "secondaryAppearanceID")?,
            illusion_id: read_item_id(state, row, "illusionID")?,
        });
    }
    Ok(items)
}

fn new_custom_set(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let icon = i32::from_stack(state, 2)?;
    if !valid_name(&name) {
        return Err(rilua::runtime_error("invalid custom set name"));
    }
    let items = read_items(state, 3)?;
    let id = {
        let mut sim = borrow_state_mut(state)?;
        let sets = &mut sim.transmog_custom_sets;
        if sets.records.len() >= sets.max_sets {
            return Err(rilua::runtime_error("custom set capacity reached"));
        }
        let id = sets
            .last_id
            .checked_add(1)
            .ok_or_else(|| rilua::runtime_error("custom set ID space exhausted"))?;
        sets.records.insert(id, CustomSet { name, icon, items });
        sets.last_id = id;
        id
    };
    state.push(Val::Num(id as f64));
    Ok(1)
}

fn get_custom_sets(state: &mut LuaState) -> LuaResult<u32> {
    let ids: Vec<_> = borrow_state(state)?
        .transmog_custom_sets
        .records
        .keys()
        .copied()
        .collect();
    let array = create_table(state);
    let Val::Table(table) = array else {
        unreachable!()
    };
    for (index, id) in ids.into_iter().enumerate() {
        table_set_num(state, table, (index + 1) as f64, Val::Num(id as f64));
    }
    state.push(array);
    Ok(1)
}

fn get_custom_set_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let info = borrow_state(state)?
        .transmog_custom_sets
        .records
        .get(&id)
        .map(|record| (record.name.clone(), record.icon));
    let Some((name, icon)) = info else {
        return Ok(0);
    };
    let name = create_string(state, &name);
    state.push(name);
    state.push(Val::Num(icon as f64));
    Ok(2)
}

fn get_custom_set_items(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let items = borrow_state(state)?
        .transmog_custom_sets
        .records
        .get(&id)
        .map(|record| record.items.clone());
    let Some(items) = items else { return Ok(0) };
    let array = build_items(state, &items);
    state.push(array);
    Ok(1)
}

fn build_items(state: &mut LuaState, items: &[ItemTransmogInfo]) -> Val {
    let array = create_table(state);
    let Val::Table(table) = array else {
        unreachable!()
    };
    for (index, item) in items.iter().enumerate() {
        let row = create_table(state);
        table_set(
            state,
            row,
            "appearanceID",
            Val::Num(item.appearance_id as f64),
        );
        table_set(
            state,
            row,
            "secondaryAppearanceID",
            Val::Num(item.secondary_appearance_id as f64),
        );
        table_set(state, row, "illusionID", Val::Num(item.illusion_id as f64));
        table_set_num(state, table, (index + 1) as f64, row);
    }
    array
}

#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub(crate) fn read_custom_set_items(state: &LuaState, id: i32) -> LuaResult<Vec<ItemTransmogInfo>> {
    borrow_state(state)?
        .transmog_custom_sets
        .records
        .get(&id)
        .map(|set| set.items.clone())
        .ok_or_else(|| missing_set(id))
}

fn get_max_custom_sets(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.transmog_custom_sets.max_sets;
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn is_valid_custom_set_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    state.push(Val::Bool(valid_name(&name)));
    Ok(1)
}

fn missing_set(id: i32) -> rilua::LuaError {
    rilua::runtime_error(format!("unknown custom set ID {id}"))
}

fn modify_custom_set(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let items = read_items(state, 2)?;
    borrow_state_mut(state)?
        .transmog_custom_sets
        .records
        .get_mut(&id)
        .ok_or_else(|| missing_set(id))?
        .items = items;
    Ok(0)
}

fn rename_custom_set(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    if !valid_name(&name) {
        return Err(rilua::runtime_error("invalid custom set name"));
    }
    borrow_state_mut(state)?
        .transmog_custom_sets
        .records
        .get_mut(&id)
        .ok_or_else(|| missing_set(id))?
        .name = name;
    Ok(0)
}

fn delete_custom_set(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .transmog_custom_sets
        .records
        .remove(&id)
        .ok_or_else(|| missing_set(id))?;
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register_filter_aggregates(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_TransmogCollection")?;
    table_set_rust_fn_static(
        state,
        ns,
        "AreAllCollectionTypeFiltersChecked",
        collection_filters_checked,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "AreAllSourceTypeFiltersChecked",
        source_filters_checked,
    )?;
    // Retail TransmogItemsDocumentation.lua:984; Forever:994.
    table_set_rust_fn_static(
        state,
        ns,
        "SetAllCollectionTypeFilters",
        set_all_collection_filters,
    )
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_all_collection_filters(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let Val::Bool(checked) = value else {
        return Err(rilua::runtime_error(
            "SetAllCollectionTypeFilters requires a boolean",
        ));
    };
    let mut sim = borrow_state_mut(state)?;
    sim.world.transmog_collected_shown = checked;
    sim.world.transmog_uncollected_shown = checked;
    Ok(0)
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn all_collection_filters_update_individual_controls() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        C_TransmogCollection.SetCollectedShown(false)
        C_TransmogCollection.SetUncollectedShown(true)
        C_TransmogCollection.SetAllCollectionTypeFilters(true)
        assert(C_TransmogCollection.GetCollectedShown())
        assert(C_TransmogCollection.GetUncollectedShown())
        assert(C_TransmogCollection.AreAllCollectionTypeFiltersChecked())
        C_TransmogCollection.SetAllCollectionTypeFilters(false)
        assert(not C_TransmogCollection.GetCollectedShown())
        assert(not C_TransmogCollection.GetUncollectedShown())
        assert(not C_TransmogCollection.AreAllCollectionTypeFiltersChecked())
    "#,
        )
        .unwrap();
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn collection_filters_checked(state: &mut LuaState) -> LuaResult<u32> {
    let checked = {
        let sim = borrow_state(state)?;
        sim.world.transmog_collected_shown && sim.world.transmog_uncollected_shown
    };
    state.push(Val::Bool(checked));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn source_filters_checked(state: &mut LuaState) -> LuaResult<u32> {
    // Same supported source range as the existing SetAllSourceTypeFilters.
    let checked = {
        let sim = borrow_state(state)?;
        (1..=7).all(|source| sim.world.transmog_source_type_filters.contains(&source))
    };
    state.push(Val::Bool(checked));
    Ok(1)
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn aggregate_filters_follow_existing_individual_controls() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        C_TransmogCollection.SetCollectedShown(true)
        C_TransmogCollection.SetUncollectedShown(true)
        assert(C_TransmogCollection.AreAllCollectionTypeFiltersChecked())
        C_TransmogCollection.SetCollectedShown(false)
        assert(not C_TransmogCollection.AreAllCollectionTypeFiltersChecked())
        C_TransmogCollection.SetCollectedShown(true)
        C_TransmogCollection.SetUncollectedShown(false)
        assert(not C_TransmogCollection.AreAllCollectionTypeFiltersChecked())
        C_TransmogCollection.SetAllSourceTypeFilters(true)
        assert(C_TransmogCollection.AreAllSourceTypeFiltersChecked())
        C_TransmogCollection.SetSourceTypeFilter(3,false)
        assert(not C_TransmogCollection.AreAllSourceTypeFiltersChecked())
        C_TransmogCollection.SetSourceTypeFilter(3,true)
        assert(C_TransmogCollection.AreAllSourceTypeFiltersChecked())
    "#,
        )
        .unwrap();
}

// Retail TransmogItemsDocumentation.lua:866; Forever:876. Source presence
// and player eligibility are separate observations. INFERRED: a source without a
// supplied policy has no conditions, as its row's `playerCanCollect` says.
#[cfg(collections_api)]
fn can_collect_source(state: &mut LuaState) -> LuaResult<u32> {
    let id = appearance_sources::read_source_id(state)?;
    let host = borrow_state(state)?;
    let has_data = read_source_info(&host, id).is_some();
    let can_collect = has_data
        && host
            .transmog_collectable_sources
            .get(&id)
            .copied()
            .unwrap_or(true);
    drop(host);
    state.push(Val::Bool(has_data));
    state.push(Val::Bool(can_collect));
    Ok(2)
}

// TransmogItemsDocumentation.lua:264,316. INFERRED: count distinct visuals, not sources,
// and ignore the display search and filters (the filtered queries are separate APIs).
#[cfg(collections_api)]
fn register_category_counts(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table, "GetCategoryCollectedCount", |state| {
        category_count(state, true)
    })?;
    table_set_rust_fn_static(state, table, "GetCategoryTotal", |state| {
        category_count(state, false)
    })
}

#[cfg(collections_api)]
fn category_count(state: &mut LuaState, collected_only: bool) -> LuaResult<u32> {
    let category = i32::from_stack(state, 1)?;
    let count = {
        let sim = borrow_state(state)?;
        sim.world
            .transmog_appearances
            .iter()
            .filter(|row| row.category_id == category && (!collected_only || row.is_collected))
            .filter(|row| super::wardrobe_items::suits_player(&sim, row))
            .map(|row| row.visual_id)
            .collect::<std::collections::HashSet<_>>()
            .len()
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}
