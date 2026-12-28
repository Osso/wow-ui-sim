//! Heirloom filter state shared across both namespaces on the clients of the
//! shared collections model: Retail, Forever and Mists.
use crate::c_api::collection_name_search::CollectionNameSearch;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
use std::collections::{BTreeMap, BTreeSet};

/// The source of every item without host input. Mists: all 111 rows of its Heirloom table (build
/// 5.5.4.71089) have the first source type. The other clients have no source data here.
const DATA_SOURCE: Option<i32> = if cfg!(feature = "client-mists") {
    Some(1)
} else {
    None
};

#[derive(Debug, Clone)]
pub struct Filters {
    collected: bool,
    uncollected: bool,
    blocked_sources: BTreeSet<i32>,
    item_sources: BTreeMap<u32, i32>,
    search: CollectionNameSearch,
}

impl Default for Filters {
    fn default() -> Self {
        Self {
            collected: true,
            uncollected: true,
            blocked_sources: BTreeSet::new(),
            item_sources: BTreeMap::new(),
            search: CollectionNameSearch::default(),
        }
    }
}

impl Filters {
    pub fn displays(&self, item: u32, collected: bool) -> bool {
        let status = if collected {
            self.collected
        } else {
            self.uncollected
        };
        status
            && self
                .source(item)
                .is_none_or(|source| !self.blocked_sources.contains(&source))
    }

    /// The source type of an item, from 1.
    pub(super) fn source(&self, item: u32) -> Option<i32> {
        if self.item_sources.is_empty() {
            return DATA_SOURCE;
        }
        self.item_sources.get(&item).copied()
    }

    fn sources(&self) -> BTreeSet<i32> {
        if self.item_sources.is_empty() {
            return DATA_SOURCE.into_iter().collect();
        }
        self.item_sources.values().copied().collect()
    }

    pub(crate) fn matches_name(&self, name: &str) -> bool {
        self.search.matches(name)
    }

    fn all_collections(&self) -> bool {
        self.collected && self.uncollected
    }
    fn all_sources(&self) -> bool {
        self.blocked_sources.is_empty()
    }
    fn set_sources(&mut self, checked: bool) {
        self.blocked_sources = if checked {
            BTreeSet::new()
        } else {
            self.sources()
        };
    }
}

pub(crate) fn applies() -> bool {
    cfg!(collections_api)
}

pub(crate) fn register_legacy(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, f) in [
        (
            "GetCollectedHeirloomFilter",
            get_collected as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("SetCollectedHeirloomFilter", set_collected),
        ("GetUncollectedHeirloomFilter", get_uncollected),
        ("SetUncollectedHeirloomFilter", set_uncollected),
        ("GetHeirloomSourceFilter", get_source),
        ("SetHeirloomSourceFilter", set_source),
        ("SetSearch", set_search),
    ] {
        table_set_rust_fn_static(state, ns, name, f)?;
    }
    Ok(())
}

// Undeclared legacy API consumed by the search box of the pinned Heirloom
// Collection; the callback refreshes its own layout.
fn set_search(state: &mut LuaState) -> LuaResult<u32> {
    let term = String::from_stack(state, 1)?;
    borrow_state_mut(state)?.heirloom_filters.search = CollectionNameSearch::new(&term);
    Ok(0)
}

pub(crate) fn register_info(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, f) in [
        (
            "AreAllCollectionFiltersChecked",
            all_collection as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("AreAllSourceFiltersChecked", all_source),
        ("IsUsingDefaultFilters", is_default),
        ("SetAllCollectionFilters", set_all_collection),
        ("SetAllSourceFilters", set_all_source),
        ("SetDefaultFilters", set_defaults),
        ("IsHeirloomSourceValid", is_source_valid),
    ] {
        table_set_rust_fn_static(state, ns, name, f)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if !applies() {
        return Ok(builder);
    }
    builder.set_function("SetHeirloomItemSources", supply_sources)
}
fn supply_sources(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let rows = serde_json::from_str(&json)
        .map_err(|e| runtime_error(format!("SetHeirloomItemSources: {e}")))?;
    let mut host = borrow_state_mut(state)?;
    host.heirloom_filters.item_sources = rows;
    host.heirloom_filters.blocked_sources.clear();
    Ok(0)
}
fn query(state: &mut LuaState, read: impl FnOnce(&Filters) -> bool) -> LuaResult<u32> {
    let result = read(&borrow_state(state)?.heirloom_filters);
    state.push(Val::Bool(result));
    Ok(1)
}
fn get_collected(state: &mut LuaState) -> LuaResult<u32> {
    query(state, |f| f.collected)
}
fn get_uncollected(state: &mut LuaState) -> LuaResult<u32> {
    query(state, |f| f.uncollected)
}
fn all_collection(state: &mut LuaState) -> LuaResult<u32> {
    query(state, Filters::all_collections)
}
fn all_source(state: &mut LuaState) -> LuaResult<u32> {
    query(state, Filters::all_sources)
}
fn is_default(state: &mut LuaState) -> LuaResult<u32> {
    query(state, |f| f.all_collections() && f.all_sources())
}
fn get_source(state: &mut LuaState) -> LuaResult<u32> {
    let source = i32::from_stack(state, 1)?;
    query(state, |f| !f.blocked_sources.contains(&source))
}
fn is_source_valid(state: &mut LuaState) -> LuaResult<u32> {
    let source = i32::from_stack(state, 1)?;
    query(state, |f| f.sources().contains(&source))
}
fn set_collected(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.heirloom_filters.collected = enabled;
    Ok(0)
}
fn set_uncollected(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.heirloom_filters.uncollected = enabled;
    Ok(0)
}
fn set_all_collection(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    let mut host = borrow_state_mut(state)?;
    host.heirloom_filters.collected = enabled;
    host.heirloom_filters.uncollected = enabled;
    Ok(0)
}
fn set_all_source(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .heirloom_filters
        .set_sources(enabled);
    Ok(0)
}
fn set_source(state: &mut LuaState) -> LuaResult<u32> {
    let source = i32::from_stack(state, 1)?;
    let enabled = bool::from_stack(state, 2)?;
    let mut host = borrow_state_mut(state)?;
    let filters = &mut host.heirloom_filters;
    if !filters.sources().contains(&source) {
        return Ok(0);
    }
    if enabled {
        filters.blocked_sources.remove(&source);
    } else {
        filters.blocked_sources.insert(source);
    }
    Ok(0)
}
fn set_defaults(state: &mut LuaState) -> LuaResult<u32> {
    let mut host = borrow_state_mut(state)?;
    let filters = &mut host.heirloom_filters;
    filters.collected = true;
    filters.uncollected = true;
    filters.blocked_sources.clear();
    Ok(0)
}
