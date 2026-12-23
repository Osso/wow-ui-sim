//! Explicit set catalog and slot-source membership used by outfit imports.

use crate::c_api::crafting_input::read_array;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set,
    table_set_num,
};
use crate::lua_api::state_types::character_world::TransmogSearch;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default)]
pub struct TransmogSets {
    pub entries: Vec<TransmogSetInfo>,
    pub slot_sources: BTreeMap<(i32, i32), Vec<i64>>,
    /// Disabled base filters; absence means checked, separate from outfit filters.
    pub(super) base_filters: BTreeSet<i32>,
    latest_source: Option<i32>,
    new_sources: BTreeSet<i64>,
    camera_ids: (Option<u32>, Option<u32>),
    class_filter: Option<i32>,
}

#[derive(Debug, Clone, Default)]
pub struct TransmogSetPrimaryAppearanceInfo {
    pub appearance_id: i32,
    pub collected: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TransmogSetItemInfo {
    pub item_id: i32,
    pub item_modified_appearance_id: i32,
    pub inventory_slot: i32,
    pub inventory_type: String,
}

#[derive(Debug, Clone, Default)]
pub struct TransmogSetInfo {
    pub set_id: i32,
    pub name: String,
    pub base_set_id: Option<i32>,
    pub description: Option<String>,
    pub label: Option<String>,
    pub expansion_id: i32,
    pub patch_id: i32,
    pub ui_order: i32,
    pub class_mask: i32,
    pub hidden_until_collected: bool,
    pub required_faction: Option<String>,
    pub collected: bool,
    pub favorite: bool,
    pub limited_time_set: bool,
    pub valid_for_character: bool,
    pub grant_as_preceding_variant: bool,
    /// Host filter classification, not a returned TransmogSetInfo field.
    pub is_pvp: bool,
    pub primary_appearances: Vec<TransmogSetPrimaryAppearanceInfo>,
    pub appearances: Vec<TransmogSetItemInfo>,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = builder.set_function("SetTransmogSetCatalog", set_catalog)?;
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        builder.set_function("SetTransmogSetCameraIDs", set_camera_ids)
    } else {
        Ok(builder)
    }
}

fn set_catalog(state: &mut LuaState) -> LuaResult<u32> {
    let rows = read_array(state, stack_val(state, 1))?;
    let parsed = rows
        .into_iter()
        .map(|row| read_set(state, row))
        .collect::<LuaResult<Vec<_>>>()?;
    let (entries, source_maps): (Vec<_>, Vec<_>) = parsed.into_iter().unzip();
    let slot_sources = source_maps.into_iter().flatten().collect();
    let mut sim = borrow_state_mut(state)?;
    sim.transmog_sets.entries = entries;
    sim.transmog_sets.slot_sources = slot_sources;
    sim.transmog_sets.retain_latest_source();
    Ok(0)
}

fn read_set(
    state: &mut LuaState,
    row: Val,
) -> LuaResult<(TransmogSetInfo, BTreeMap<(i32, i32), Vec<i64>>)> {
    let set_id = required_integer(state, row, "setID")?;
    let entry = TransmogSetInfo {
        set_id,
        name: required_text(state, row, "name")?,
        base_set_id: optional_integer(state, row, "baseSetID")?,
        collected: required_bool(state, row, "collected")?,
        valid_for_character: required_bool(state, row, "validForCharacter")?,
        is_pvp: optional_pvp(state, row)?,
        class_mask: optional_integer(state, row, "classMask")?.unwrap_or(0),
        primary_appearances: read_primary_appearances(state, row)?,
        appearances: read_appearances(state, row)?,
        ..Default::default()
    };
    Ok((entry, read_slot_sources(state, row, set_id)?))
}

fn read_primary_appearances(
    state: &mut LuaState,
    row: Val,
) -> LuaResult<Vec<TransmogSetPrimaryAppearanceInfo>> {
    optional_array(state, row, "primaryAppearances")?
        .into_iter()
        .map(|appearance| {
            Ok(TransmogSetPrimaryAppearanceInfo {
                appearance_id: required_integer(state, appearance, "appearanceID")?,
                collected: required_bool(state, appearance, "collected")?,
            })
        })
        .collect()
}

fn read_appearances(state: &mut LuaState, row: Val) -> LuaResult<Vec<TransmogSetItemInfo>> {
    optional_array(state, row, "appearances")?
        .into_iter()
        .map(|item| {
            Ok(TransmogSetItemInfo {
                item_id: required_integer(state, item, "itemID")?,
                item_modified_appearance_id: required_integer(
                    state,
                    item,
                    "itemModifiedAppearanceID",
                )?,
                inventory_slot: required_integer(state, item, "invSlot")?,
                inventory_type: required_text(state, item, "invType")?,
            })
        })
        .collect()
}

fn read_slot_sources(
    state: &mut LuaState,
    row: Val,
    set_id: i32,
) -> LuaResult<BTreeMap<(i32, i32), Vec<i64>>> {
    optional_array(state, row, "slotSources")?
        .into_iter()
        .map(|source_row| {
            let slot = required_integer(state, source_row, "slot")?;
            let ids_value = table_get(state, source_row, "sourceIDs");
            let ids = read_array(state, ids_value)?
                .into_iter()
                .map(|value| integer_i64(value, "sourceID"))
                .collect::<LuaResult<Vec<_>>>()?;
            Ok(((set_id, slot), ids))
        })
        .collect()
}

fn optional_array(state: &mut LuaState, row: Val, key: &str) -> LuaResult<Vec<Val>> {
    match table_get(state, row, key) {
        Val::Nil => Ok(Vec::new()),
        values => read_array(state, values),
    }
}

fn required_integer(state: &mut LuaState, row: Val, key: &str) -> LuaResult<i32> {
    match table_get(state, row, key) {
        Val::Num(value)
            if value.is_finite()
                && value.fract() == 0.0
                && (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&value) =>
        {
            Ok(value as i32)
        }
        _ => Err(rilua::runtime_error(format!(
            "transmog set {key} must be an i32"
        ))),
    }
}

fn integer_i64(value: Val, key: &str) -> LuaResult<i64> {
    match value {
        Val::Num(value)
            if value.is_finite()
                && value.fract() == 0.0
                && value >= i64::MIN as f64
                && value < -(i64::MIN as f64) =>
        {
            Ok(value as i64)
        }
        _ => Err(rilua::runtime_error(format!(
            "transmog set {key} must be an i64"
        ))),
    }
}

fn optional_integer(state: &mut LuaState, row: Val, key: &str) -> LuaResult<Option<i32>> {
    match table_get(state, row, key) {
        Val::Nil => Ok(None),
        Val::Num(value)
            if value.is_finite()
                && value.fract() == 0.0
                && (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&value) =>
        {
            Ok(Some(value as i32))
        }
        _ => Err(rilua::runtime_error(format!(
            "transmog set {key} must be an integer"
        ))),
    }
}

fn required_bool(state: &mut LuaState, row: Val, key: &str) -> LuaResult<bool> {
    match table_get(state, row, key) {
        Val::Bool(value) => Ok(value),
        _ => Err(rilua::runtime_error(format!(
            "transmog set {key} must be a boolean"
        ))),
    }
}

fn optional_pvp(state: &mut LuaState, row: Val) -> LuaResult<bool> {
    match table_get(state, row, "isPvp") {
        Val::Nil => Ok(false),
        Val::Bool(value) => Ok(value),
        _ => Err(rilua::runtime_error("transmog set isPvp must be a boolean")),
    }
}

fn required_text(state: &mut LuaState, row: Val, key: &str) -> LuaResult<String> {
    let value = table_get(state, row, key);
    crate::lua_api::methods::val_to_string(state, value)
        .ok_or_else(|| rilua::runtime_error(format!("transmog set {key} must be a string")))
}

pub(super) fn register_source_relations(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    use crate::lua_bridge::table_set_rust_fn_static;
    // Retail and Forever TransmogSetsDocumentation.lua:45,215.
    // Retail and Forever TransmogSetsDocumentation.lua:11,158.
    table_set_rust_fn_static(state, namespace, "GetLatestSource", get_latest_source)?;
    table_set_rust_fn_static(state, namespace, "ClearLatestSource", clear_latest_source)?;
    table_set_rust_fn_static(state, namespace, "GetAllSourceIDs", all_source_ids)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetSetsContainingSourceID",
        sets_containing_source,
    )
}

// INFERRED display metadata and collected-source flags (R88h81). Retail/Forever
// TransmogSetsDocumentation.lua:111,183; Retail :440,455, Forever :449,464.
pub(super) fn register_wardrobe_display_queries(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    use crate::lua_bridge::table_set_rust_fn_static;
    for (name, method) in [
        ("GetCameraIDs", get_camera_ids as rilua::RustFn),
        ("GetSetNewSources", get_set_new_sources),
        ("SetHasNewSources", set_has_new_sources),
        ("SetHasNewSourcesForSlot", set_has_new_sources_for_slot),
        // Retail/Forever TransmogSetsDocumentation.lua:25,141,281,309;
        // Retail:471,493; Forever:480,502. INFERRED from Wardrobe consumers.
        ("ClearSetNewSourcesForSlot", clear_set_new_sources_for_slot),
        ("GetIsFavorite", get_is_favorite),
        ("SetIsFavorite", set_is_favorite),
        ("GetValidClassForSet", get_valid_class_for_set),
        ("GetTransmogSetsClassFilter", get_class_filter),
        ("SetTransmogSetsClassFilter", set_class_filter),
    ] {
        table_set_rust_fn_static(state, namespace, name, method)?;
    }
    Ok(())
}

fn set_camera_ids(state: &mut LuaState) -> LuaResult<u32> {
    let details = Option::<u32>::from_stack(state, 1)?;
    let transmog = Option::<u32>::from_stack(state, 2)?;
    borrow_state_mut(state)?.transmog_sets.camera_ids = (details, transmog);
    Ok(0)
}

fn get_camera_ids(state: &mut LuaState) -> LuaResult<u32> {
    let (details, transmog) = borrow_state(state)?.transmog_sets.camera_ids;
    for id in [details, transmog] {
        state.push(id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    }
    Ok(2)
}

fn new_sources_for_set(state: &LuaState, id: i32) -> LuaResult<Option<BTreeSet<i64>>> {
    let sim = borrow_state(state)?;
    let catalog = &sim.transmog_sets;
    let Some(entry) = catalog.entries.iter().find(|entry| entry.set_id == id) else {
        return Ok(None);
    };
    Ok(Some(
        catalog
            .source_ids(entry)
            .filter(|id| catalog.new_sources.contains(id))
            .collect(),
    ))
}

fn get_set_new_sources(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_relation_id(state, "GetSetNewSources")?;
    let Some(sources) = new_sources_for_set(state, id)? else {
        return Ok(0);
    };
    push_relation_ids(state, sources)
}

fn set_has_new_sources(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_relation_id(state, "SetHasNewSources")?;
    let result = new_sources_for_set(state, id)?.is_some_and(|sources| !sources.is_empty());
    state.push(Val::Bool(result));
    Ok(1)
}

fn set_has_new_sources_for_slot(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_relation_id(state, "SetHasNewSourcesForSlot")?;
    let slot = i32::from_stack(state, 2)?;
    let result = {
        let sim = borrow_state(state)?;
        let catalog = &sim.transmog_sets;
        catalog
            .slot_sources
            .get(&(id, slot))
            .is_some_and(|sources| {
                sources
                    .iter()
                    .any(|source| catalog.new_sources.contains(source))
            })
    };
    state.push(Val::Bool(result));
    Ok(1)
}

fn clear_set_new_sources_for_slot(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_relation_id(state, "ClearSetNewSourcesForSlot")?;
    let slot = i32::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let catalog = &mut sim.transmog_sets;
    if let Some(sources) = catalog.slot_sources.get(&(id, slot)) {
        for source in sources {
            catalog.new_sources.remove(source);
        }
    }
    Ok(0)
}

fn get_is_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_relation_id(state, "GetIsFavorite")?;
    let favorite = {
        let sim = borrow_state(state)?;
        let entries = &sim.transmog_sets.entries;
        let Some(entry) = entries.iter().find(|entry| entry.set_id == id) else {
            return Ok(0);
        };
        let base = entry.base_set_id.unwrap_or(id);
        let group = entries
            .iter()
            .any(|member| member.base_set_id.unwrap_or(member.set_id) == base && member.favorite);
        (entry.favorite, group)
    };
    state.push(Val::Bool(favorite.0));
    state.push(Val::Bool(favorite.1));
    Ok(2)
}

fn set_is_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_relation_id(state, "SetIsFavorite")?;
    let favorite = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let Some(entry) = sim
        .transmog_sets
        .entries
        .iter_mut()
        .find(|entry| entry.set_id == id)
    else {
        return Ok(0);
    };
    if entry.favorite != favorite {
        entry.favorite = favorite;
        sim.events.push(crate::event::Event {
            name: "TRANSMOG_SETS_UPDATE_FAVORITE".into(),
            args: Vec::new(),
        });
    }
    Ok(0)
}

fn matches_class(entry: &TransmogSetInfo, class_id: i32) -> bool {
    let mask = 1_i32
        .checked_shl(class_id.saturating_sub(1) as u32)
        .unwrap_or(0);
    entry.class_mask == 0 || entry.class_mask & mask != 0
}

fn get_valid_class_for_set(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_relation_id(state, "GetValidClassForSet")?;
    let class = {
        let sim = borrow_state(state)?;
        let current = sim.player.class_index;
        sim.transmog_sets
            .entries
            .iter()
            .find(|entry| entry.set_id == id)
            .and_then(|entry| {
                if matches_class(entry, current) {
                    Some(current)
                } else {
                    super::super::class_catalog::selected_ids()
                        .iter()
                        .copied()
                        .find(|&class| matches_class(entry, class))
                }
            })
    };
    state.push(class.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn get_class_filter(state: &mut LuaState) -> LuaResult<u32> {
    let class = {
        let sim = borrow_state(state)?;
        sim.transmog_sets
            .class_filter
            .unwrap_or(sim.player.class_index)
    };
    state.push(Val::Num(f64::from(class)));
    Ok(1)
}

fn set_class_filter(state: &mut LuaState) -> LuaResult<u32> {
    let class = i32::from_stack(state, 1)?;
    if !super::super::class_catalog::selected_ids().contains(&class) {
        return Err(rilua::runtime_error("invalid transmog set class ID"));
    }
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let previous = sim.transmog_sets.class_filter.replace(class);
        previous.unwrap_or(sim.player.class_index) != class
    };
    if changed && matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Mists) {
        // INFERRED R88h243: the original Wardrobe invalidates its set list on this event.
        // TransmogSharedDocumentation.lua:72–81 defines TransmogSearchType.BaseSets.
        const BASE_SETS: f64 = 2.0;
        dispatch_event_now(state, "TRANSMOG_SEARCH_UPDATED", &[Val::Num(BASE_SETS)])?;
    }
    Ok(0)
}

fn get_latest_source(state: &mut LuaState) -> LuaResult<u32> {
    let latest = borrow_state(state)?
        .transmog_sets
        .latest_source
        .unwrap_or(0);
    state.push(Val::Num(f64::from(latest)));
    Ok(1)
}

fn clear_latest_source(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.transmog_sets.latest_source = None;
    Ok(0)
}

impl TransmogSets {
    pub(super) fn base_filter(&self, index: i32) -> bool {
        !self.base_filters.contains(&index)
    }

    pub(super) fn set_base_filter(&mut self, index: i32, checked: bool) -> bool {
        if checked {
            self.base_filters.remove(&index)
        } else {
            self.base_filters.insert(index)
        }
    }

    fn visible_base_sets(&self) -> impl Iterator<Item = &TransmogSetInfo> + '_ {
        self.entries.iter().filter(|entry| {
            let collection = if entry.collected { 1 } else { 2 };
            let content = if entry.is_pvp { 4 } else { 3 };
            is_base_set(entry)
                && self.is_visible_for_class(entry)
                && self.base_filter(collection)
                && self.base_filter(content)
        })
    }

    fn is_visible_for_class(&self, entry: &TransmogSetInfo) -> bool {
        let valid = self
            .class_filter
            .map_or(entry.valid_for_character, |class| {
                matches_class(entry, class)
            });
        valid && (!entry.hidden_until_collected || entry.collected)
    }

    /// INFERRED: only collected sources belonging to a set activate its tab indicator.
    pub(crate) fn record_collected_source(&mut self, source: i32) {
        if self.contains_source(source) {
            self.latest_source = Some(source);
            self.new_sources.insert(i64::from(source));
        }
    }

    fn contains_source(&self, source: i32) -> bool {
        self.entries
            .iter()
            .any(|entry| self.source_ids(entry).any(|id| id == i64::from(source)))
    }

    fn retain_latest_source(&mut self) {
        self.latest_source = self
            .latest_source
            .filter(|&source| self.contains_source(source));
        self.new_sources = self
            .new_sources
            .iter()
            .copied()
            .filter(|&source| {
                self.entries
                    .iter()
                    .any(|entry| self.source_ids(entry).any(|id| id == source))
            })
            .collect();
    }

    fn source_ids<'a>(&'a self, entry: &'a TransmogSetInfo) -> impl Iterator<Item = i64> + 'a {
        let id = entry.set_id;
        let appearance_ids = entry
            .appearances
            .iter()
            .map(|item| i64::from(item.item_modified_appearance_id));
        let slot_ids = self
            .slot_sources
            .range((id, i32::MIN)..=(id, i32::MAX))
            .flat_map(|(_, ids)| ids.iter().copied());
        appearance_ids.chain(slot_ids)
    }
}

fn read_relation_id(state: &LuaState, api: &str) -> LuaResult<i32> {
    crate::c_api::helpers::read_untainted_signed32_argument(state, 1, api, api)
}

// INFERRED R88h243: the Retail chat handler passes the decimal link field
// through the original Wardrobe selection without converting it to a number.
fn read_wardrobe_set_id(state: &LuaState, api: &str) -> LuaResult<i32> {
    if ACTIVE == ClientProfile::Retail {
        return read_relation_id(state, api);
    }
    i32::from_stack(state, 1)
}

fn push_relation_ids(state: &mut LuaState, ids: impl IntoIterator<Item = i64>) -> LuaResult<u32> {
    let array = create_table(state);
    for (index, id) in ids.into_iter().enumerate() {
        crate::c_api::helpers::set_table_array(state, array, index as i64 + 1, Val::Num(id as f64));
    }
    state.push(array);
    Ok(1)
}

fn all_source_ids(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_relation_id(state, "GetAllSourceIDs")?;
    let sources = {
        let sim = borrow_state(state)?;
        let catalog = &sim.transmog_sets;
        let Some(entry) = catalog.entries.iter().find(|entry| entry.set_id == id) else {
            return Ok(0);
        };
        catalog
            .source_ids(entry)
            .collect::<std::collections::BTreeSet<_>>()
    };
    push_relation_ids(state, sources)
}

fn sets_containing_source(state: &mut LuaState) -> LuaResult<u32> {
    let source = i64::from(read_relation_id(state, "GetSetsContainingSourceID")?);
    let sets = {
        let sim = borrow_state(state)?;
        let catalog = &sim.transmog_sets;
        catalog
            .entries
            .iter()
            .filter(|entry| catalog.source_ids(entry).any(|id| id == source))
            .map(|entry| i64::from(entry.set_id))
            .collect::<Vec<_>>()
    };
    if sets.is_empty() {
        return Ok(0);
    }
    push_relation_ids(state, sets)
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn catalog_source_relations_project_membership_in_both_directions() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetTransmogSetCatalog({
            {setID=11,name='A',collected=false,validForCharacter=true,
             slotSources={{slot=1,sourceIDs={105,106}},{slot=2,sourceIDs={106,107}}}},
            {setID=22,name='B',collected=true,validForCharacter=true,
             slotSources={{slot=1,sourceIDs={105,209}}}},
        })
        assert(table.concat(C_TransmogSets.GetAllSourceIDs(11), ',') == '105,106,107')
        assert(table.concat(C_TransmogSets.GetAllSourceIDs(22), ',') == '105,209')
        assert(table.concat(C_TransmogSets.GetSetsContainingSourceID(105), ',') == '11,22')
        assert(table.concat(C_TransmogSets.GetSetsContainingSourceID(209), ',') == '22')
        assert(C_TransmogSets.GetSetsContainingSourceID(99) == nil)
        assert(C_TransmogSets.GetAllSourceIDs(99) == nil)
    "#,
        )
        .unwrap();
}

fn set_array(state: &mut LuaState, entries: &[TransmogSetInfo]) -> Val {
    let array = create_table(state);
    let Val::Table(table) = array else {
        unreachable!()
    };
    for (index, entry) in entries.iter().enumerate() {
        let row = build_set_info(state, entry);
        table_set_num(state, table, (index + 1) as f64, row);
    }
    Val::Table(table)
}

pub(super) fn get_all_sets(state: &mut LuaState) -> LuaResult<u32> {
    let entries = borrow_state(state)?.transmog_sets.entries.clone();
    let array = set_array(state, &entries);
    state.push(array);
    Ok(1)
}

// INFERRED (R88cs pending): a base entry has no parent or names itself.
pub(super) fn get_base_sets(state: &mut LuaState) -> LuaResult<u32> {
    let entries = {
        let sim = borrow_state(state)?;
        let search = sim.world.transmog_search(TransmogSearch::BaseSets);
        sim.transmog_sets
            .visible_base_sets()
            .filter(|entry| matches_search(entry, search))
            .cloned()
            .collect::<Vec<_>>()
    };
    let array = set_array(state, &entries);
    state.push(array);
    Ok(1)
}

pub(super) fn get_usable_sets(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED (R88cs pending): the shared UI defines usable sets as complete sets.
    let entries = borrow_state(state)?
        .transmog_sets
        .entries
        .iter()
        .filter(|entry| is_usable_set(entry))
        .cloned()
        .collect::<Vec<_>>();
    let array = set_array(state, &entries);
    state.push(array);
    Ok(1)
}

// INFERRED (R88cs pending): missing records retain the shim's zero result.
pub(super) fn get_base_set_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_wardrobe_set_id(state, "GetBaseSetID")?;
    let base_id = borrow_state(state)?
        .transmog_sets
        .entries
        .iter()
        .find(|entry| entry.set_id == id)
        .map(|entry| entry.base_set_id.unwrap_or(entry.set_id))
        .unwrap_or(0);
    state.push(Val::Num(base_id as f64));
    Ok(1)
}

pub(super) fn get_primary_appearances(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_wardrobe_set_id(state, "GetSetPrimaryAppearances")?;
    let appearances = borrow_state(state)?
        .transmog_sets
        .entries
        .iter()
        .find(|entry| entry.set_id == id)
        .map(|entry| entry.primary_appearances.clone())
        .unwrap_or_default();
    let array = create_table(state);
    let Val::Table(table) = array else {
        unreachable!()
    };
    for (index, appearance) in appearances.iter().enumerate() {
        let row = create_table(state);
        table_set(
            state,
            row,
            "appearanceID",
            Val::Num(appearance.appearance_id as f64),
        );
        table_set(state, row, "collected", Val::Bool(appearance.collected));
        table_set_num(state, table, (index + 1) as f64, row);
    }
    state.push(Val::Table(table));
    Ok(1)
}

// INFERRED (R88cs pending): collection includes collected variants of a base.
pub(super) fn is_base_set_collected(state: &mut LuaState) -> LuaResult<u32> {
    let id: i32 = crate::lua_bridge::FromStack::from_stack(state, 1)?;
    let collected = borrow_state(state)?
        .transmog_sets
        .entries
        .iter()
        .any(|entry| (entry.set_id == id || entry.base_set_id == Some(id)) && entry.collected);
    state.push(Val::Bool(collected));
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-0", collections_api))]
pub(super) fn get_sources_for_slot(state: &mut LuaState) -> LuaResult<u32> {
    let set_id: i32 = crate::lua_bridge::FromStack::from_stack(state, 1)?;
    let slot: i32 = crate::lua_bridge::FromStack::from_stack(state, 2)?;
    let ids = borrow_state(state)?
        .transmog_sets
        .slot_sources
        .get(&(set_id, slot))
        .cloned()
        .unwrap_or_default();
    let sources = {
        let sim = borrow_state(state)?;
        ids.iter()
            .filter_map(|&id| {
                crate::c_api::c_transmog_collection::read_source_info(&sim, id)
                    .map(|source| (id, source))
            })
            .collect::<Vec<_>>()
    };
    let array = create_table(state);
    let Val::Table(table) = array else {
        unreachable!()
    };
    for (index, (id, source)) in sources.iter().enumerate() {
        let row = build_slot_source(state, *id, source);
        table_set_num(state, table, (index + 1) as f64, row);
    }
    state.push(Val::Table(table));
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-0", collections_api))]
fn build_slot_source(
    state: &mut LuaState,
    id: i64,
    source: &crate::c_api::c_transmog_collection::AppearanceSourceInfo,
) -> Val {
    let row =
        crate::c_api::c_transmog_collection::appearance_sources::build_source_table(state, source);
    // AppearanceSourceDocumentation.lua declares both selectors for this array.
    table_set(state, row, "sourceID", Val::Num(id as f64));
    table_set(
        state,
        row,
        "visualID",
        Val::Num(source.item_appearance_id as f64),
    );
    row
}

pub(super) fn get_all_set_appearances(state: &mut LuaState) -> LuaResult<u32> {
    let id: i32 = crate::lua_bridge::FromStack::from_stack(state, 1)?;
    let items = borrow_state(state)?
        .transmog_sets
        .entries
        .iter()
        .find(|entry| entry.set_id == id)
        .map(|entry| entry.appearances.clone())
        .unwrap_or_default();
    let array = create_table(state);
    let Val::Table(table) = array else {
        unreachable!()
    };
    for (index, item) in items.iter().enumerate() {
        let row = create_table(state);
        table_set(state, row, "itemID", Val::Num(item.item_id as f64));
        table_set(
            state,
            row,
            "itemModifiedAppearanceID",
            Val::Num(item.item_modified_appearance_id as f64),
        );
        table_set(state, row, "invSlot", Val::Num(item.inventory_slot as f64));
        let inventory_type = create_string(state, &item.inventory_type);
        table_set(state, row, "invType", inventory_type);
        table_set_num(state, table, (index + 1) as f64, row);
    }
    state.push(Val::Table(table));
    Ok(1)
}

pub(super) fn get_available(state: &mut LuaState) -> LuaResult<u32> {
    let entries = {
        let sim = borrow_state(state)?;
        // The search box of the transmog window lists these sets. GetUsableSets
        // finds the applied set, so it ignores the search.
        let search = sim.world.transmog_search(TransmogSearch::UsableSets);
        sim.transmog_sets
            .entries
            .iter()
            .filter(|entry| matches_search(entry, search))
            .filter(|entry| {
                let collection_filter = if entry.collected { 1 } else { 2 };
                let content_filter = if entry.is_pvp { 4 } else { 3 };
                let checked = |index| {
                    sim.transmog_set_filters
                        .get(&index)
                        .copied()
                        .unwrap_or(true)
                };
                is_available(entry) && checked(collection_filter) && checked(content_filter)
            })
            .cloned()
            .collect::<Vec<_>>()
    };
    let array = create_table(state);
    let Val::Table(table) = array else {
        unreachable!()
    };
    for (index, entry) in entries.iter().enumerate() {
        let row = build_set_info(state, entry);
        table_set_num(state, table, (index + 1) as f64, row);
    }
    state.push(array);
    Ok(1)
}

fn is_available(entry: &TransmogSetInfo) -> bool {
    entry.valid_for_character && (!entry.hidden_until_collected || entry.collected)
}

#[cfg(modern_retail_api)]
pub(super) fn has_any_valid(state: &mut LuaState) -> LuaResult<u32> {
    let valid = borrow_state(state)?
        .transmog_sets
        .entries
        .iter()
        .any(|entry| entry.valid_for_character);
    state.push(Val::Bool(valid));
    Ok(1)
}

pub(super) fn has_available(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: availability ignores UI filters, so a zero-result filter does
    // not hide the controls needed to recover the player's available sets.
    let available = borrow_state(state)?
        .transmog_sets
        .entries
        .iter()
        .any(is_available);
    state.push(Val::Bool(available));
    Ok(1)
}

fn build_set_info(state: &mut LuaState, entry: &TransmogSetInfo) -> Val {
    let row = create_table(state);
    for (key, value) in [
        ("setID", entry.set_id),
        ("expansionID", entry.expansion_id),
        ("patchID", entry.patch_id),
        ("uiOrder", entry.ui_order),
        ("classMask", entry.class_mask),
    ] {
        table_set(state, row, key, Val::Num(value as f64));
    }
    for (key, value) in [
        ("hiddenUntilCollected", entry.hidden_until_collected),
        ("collected", entry.collected),
        ("favorite", entry.favorite),
        ("limitedTimeSet", entry.limited_time_set),
        ("validForCharacter", entry.valid_for_character),
        ("grantAsPrecedingVariant", entry.grant_as_preceding_variant),
    ] {
        table_set(state, row, key, Val::Bool(value));
    }
    let name = create_string(state, &entry.name);
    table_set(state, row, "name", name);
    if let Some(id) = entry.base_set_id {
        table_set(state, row, "baseSetID", Val::Num(id as f64));
    }
    for (key, value) in [
        ("description", &entry.description),
        ("label", &entry.label),
        ("requiredFaction", &entry.required_faction),
    ] {
        if let Some(value) = value {
            let value = create_string(state, value);
            table_set(state, row, key, value);
        }
    }
    row
}

pub(super) fn get_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_wardrobe_set_id(state, "GetSetInfo")?;
    let entry = borrow_state(state)?
        .transmog_sets
        .entries
        .iter()
        .find(|e| e.set_id == id)
        .cloned();
    match entry {
        Some(entry) => {
            let row = build_set_info(state, &entry);
            state.push(row);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub(super) fn get_variants(state: &mut LuaState) -> LuaResult<u32> {
    let id: i32 = crate::lua_bridge::FromStack::from_stack(state, 1)?;
    let entries: Vec<_> = borrow_state(state)?
        .transmog_sets
        .entries
        .iter()
        .filter(|e| e.base_set_id == Some(id) && e.set_id != id)
        .cloned()
        .collect();
    let array = create_table(state);
    state.push(array);
    for (index, entry) in entries.iter().enumerate() {
        let row = build_set_info(state, entry);
        crate::c_api::helpers::set_table_array(state, array, index as i64 + 1, row);
    }
    Ok(1)
}

/// INFERRED: the set search compares the texts that a list row shows.
fn matches_search(entry: &TransmogSetInfo, search: Option<&str>) -> bool {
    let Some(search) = search else {
        return true;
    };
    let needle = search.to_lowercase();
    [
        Some(&entry.name),
        entry.label.as_ref(),
        entry.description.as_ref(),
    ]
    .into_iter()
    .flatten()
    .any(|text| text.to_lowercase().contains(&needle))
}

fn is_base_set(entry: &TransmogSetInfo) -> bool {
    entry
        .base_set_id
        .is_none_or(|base_id| base_id == entry.set_id)
}

fn is_usable_set(entry: &TransmogSetInfo) -> bool {
    entry.valid_for_character && entry.collected
}

pub(super) fn has_usable_sets(state: &mut LuaState) -> LuaResult<u32> {
    let usable = borrow_state(state)?
        .transmog_sets
        .entries
        .iter()
        .any(is_usable_set);
    state.push(Val::Bool(usable));
    Ok(1)
}

pub(super) fn filtered_base_set_counts(state: &mut LuaState) -> LuaResult<u32> {
    let (collected, total) = {
        let sim = borrow_state(state)?;
        let search = sim.world.transmog_search(TransmogSearch::BaseSets);
        sim.transmog_sets
            .visible_base_sets()
            .filter(|entry| matches_search(entry, search))
            .fold((0, 0), |(collected, total), entry| {
                (collected + usize::from(entry.collected), total + 1)
            })
    };
    state.push(Val::Num(collected as f64));
    state.push(Val::Num(total as f64));
    Ok(2)
}

pub(super) fn is_set_visible(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_relation_id(state, "IsSetVisible")?;
    let visible = {
        let sim = borrow_state(state)?;
        let catalog = &sim.transmog_sets;
        catalog
            .entries
            .iter()
            .find(|entry| entry.set_id == id)
            .is_some_and(|entry| {
                let base = entry.base_set_id.unwrap_or(entry.set_id);
                catalog.is_visible_for_class(entry)
                    && catalog.visible_base_sets().any(|row| row.set_id == base)
            })
    };
    state.push(Val::Bool(visible));
    Ok(1)
}

pub(super) fn full_base_set_counts(state: &mut LuaState) -> LuaResult<u32> {
    base_set_counts(state, false)
}

pub(super) fn valid_base_set_counts(state: &mut LuaState) -> LuaResult<u32> {
    base_set_counts(state, true)
}

fn base_set_counts(state: &mut LuaState, valid_only: bool) -> LuaResult<u32> {
    let (collected, total) = {
        let sim = borrow_state(state)?;
        sim.transmog_sets
            .entries
            .iter()
            .filter(|entry| is_base_set(entry) && (!valid_only || entry.valid_for_character))
            .fold((0, 0), |(collected, total), entry| {
                (collected + usize::from(entry.collected), total + 1)
            })
    };
    state.push(Val::Num(collected as f64));
    state.push(Val::Num(total as f64));
    Ok(2)
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn catalog_counts_distinguish_base_sets_variants_and_character_validity() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetTransmogSetCatalog({
            {setID=101,name="A",collected=false,validForCharacter=true},
            {setID=102,name="B",baseSetID=101,collected=true,validForCharacter=false},
            {setID=201,name="C",collected=true,validForCharacter=false},
        })
        local collected, total = C_TransmogSets.GetFullBaseSetsCounts()
        assert(collected == 1 and total == 2)
        collected, total = C_TransmogSets.GetValidBaseSetsCountsForCharacter()
        assert(collected == 0 and total == 1)
        assert(C_TransmogSets.HasUsableSets() == false)
        A_Admin.SetTransmogSetCatalog({
            {setID=101,name="A",collected=true,validForCharacter=true},
            {setID=201,name="C",collected=true,validForCharacter=true},
            {setID=202,name="D",baseSetID=201,collected=false,validForCharacter=true},
        })
        collected, total = C_TransmogSets.GetFullBaseSetsCounts()
        assert(collected == 2 and total == 2)
        collected, total = C_TransmogSets.GetValidBaseSetsCountsForCharacter()
        assert(collected == 2 and total == 2)
        assert(C_TransmogSets.HasUsableSets() == true)
    "#,
    )
    .unwrap();
}
