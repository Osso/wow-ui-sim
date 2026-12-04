//! Retail Toy Box search and category controls (R88h136).

use std::collections::{HashMap, HashSet};

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::WorldState;
use crate::lua_bridge::{FromStack, IntoStack, TableBuilder};
use rilua::LuaResult;
#[cfg(feature = "client-retail")]
use rilua::runtime_error;
use rilua::vm::state::LuaState;

#[derive(Debug, Default, Clone)]
pub(crate) struct ToyBoxFilters {
    search: String,
    visibility: ToyVisibility,
    sources: CategorySelection,
    expansions: CategorySelection,
    categories: HashMap<u32, ToyCategories>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ToyVisibility {
    collected: bool,
    uncollected: bool,
    unusable: bool,
}

impl Default for ToyVisibility {
    fn default() -> Self {
        Self {
            collected: true,
            uncollected: true,
            unusable: true,
        }
    }
}

impl ToyVisibility {
    fn includes(&self, toy: &crate::lua_api::state_types::ToyData) -> bool {
        let collection_shown = if toy.is_collected {
            self.collected
        } else {
            self.uncollected
        };
        collection_shown && (toy.is_usable || self.unusable)
    }
}

#[derive(Debug, Clone, Copy)]
struct ToyCategories {
    source: u32,
    expansion: u32,
}

#[derive(Debug, Clone)]
struct CategorySelection {
    default_selected: bool,
    inverted: HashSet<u32>,
}

impl Default for CategorySelection {
    fn default() -> Self {
        Self {
            default_selected: true,
            inverted: HashSet::new(),
        }
    }
}

impl CategorySelection {
    fn includes(&self, category: Option<u32>) -> bool {
        let inverted = category.is_some_and(|index| self.inverted.contains(&index));
        self.default_selected != inverted
    }

    fn set_all(&mut self, selected: bool) {
        self.default_selected = selected;
        self.inverted.clear();
    }

    fn set_one(&mut self, category: u32, selected: bool) {
        if selected == self.default_selected {
            self.inverted.remove(&category);
        } else {
            self.inverted.insert(category);
        }
    }

    fn all_selected(&self) -> bool {
        self.default_selected && self.inverted.is_empty()
    }
}

impl ToyBoxFilters {
    fn includes(&self, item_id: u32, name: &str) -> bool {
        let categories = self.categories.get(&item_id);
        self.sources.includes(categories.map(|row| row.source))
            && self
                .expansions
                .includes(categories.map(|row| row.expansion))
            && (self.search.is_empty() || name.to_lowercase().contains(&self.search))
    }
}

pub(crate) fn register(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = builder
        .set_function("GetNumFilteredToys", filtered_toy_count)?
        .set_function("GetToyFromIndex", filtered_toy_id)?
        .set_function("SetFilterString", set_search_text)?;
    let builder = register_visibility_filters(builder)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    let builder = builder.set_function("PickupToyBoxItem", pickup_toy)?;
    register_category_filters(builder)
}

fn register_category_filters(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetAllSourceTypeFilters", |state| {
            set_all(state, |filters| &mut filters.sources)
        })?
        .set_function("SetAllExpansionTypeFilters", |state| {
            set_all(state, |filters| &mut filters.expansions)
        })?
        .set_function("SetSourceTypeFilter", |state| {
            set_one(state, |filters| &mut filters.sources)
        })?
        .set_function("SetExpansionTypeFilter", |state| {
            set_one(state, |filters| &mut filters.expansions)
        })?
        .set_function("IsSourceTypeFilterChecked", |state| {
            is_selected(state, |filters| &filters.sources)
        })?
        .set_function("IsExpansionTypeFilterChecked", |state| {
            is_selected(state, |filters| &filters.expansions)
        })
}

pub(crate) fn register_info(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("IsUsingDefaultFilters", uses_default_category_filters)?
        .set_function("SetDefaultFilters", reset_category_filters)
}

#[cfg(feature = "client-retail")]
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetToyBoxCategories", supply_categories)
}

#[cfg(feature = "client-retail")]
fn supply_categories(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let source = u32::from_stack(state, 2)?;
    let expansion = u32::from_stack(state, 3)?;
    if source == 0 || expansion == 0 {
        return Err(runtime_error("Toy Box category indices are one-based"));
    }
    let world = &mut borrow_state_mut(state)?.world;
    if !world.toys.iter().any(|toy| toy.item_id == id) {
        return Err(runtime_error(format!("unknown Toy Box item {id}")));
    }
    world
        .toy_box_filters
        .categories
        .insert(id, ToyCategories { source, expansion });
    Ok(0)
}

fn filtered_toy_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = displayed_toys(&borrow_state(state)?.world).count();
    (count as i32).into_stack(state)
}

fn filtered_toy_id(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let item_id = usize::try_from(index)
        .ok()
        .and_then(|index| index.checked_sub(1));
    let Some(index) = item_id else {
        return (-1i32).into_stack(state);
    };
    let item = displayed_toys(&borrow_state(state)?.world)
        .nth(index)
        .map_or(-1, |id| id as i32);
    item.into_stack(state)
}

fn displayed_toys(world: &WorldState) -> impl Iterator<Item = u32> {
    let filters = &world.toy_box_filters;
    world
        .toys
        .iter()
        .filter(move |toy| {
            filters.includes(toy.item_id, &toy.name) && filters.visibility.includes(toy)
        })
        .map(|toy| toy.item_id)
}

fn set_search_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = String::from_stack(state, 1)?;
    borrow_state_mut(state)?.world.toy_box_filters.search = text.to_lowercase();
    Ok(0)
}

fn set_all(
    state: &mut LuaState,
    select: impl FnOnce(&mut ToyBoxFilters) -> &mut CategorySelection,
) -> LuaResult<u32> {
    let selected = bool::from_stack(state, 1)?;
    select(&mut borrow_state_mut(state)?.world.toy_box_filters).set_all(selected);
    Ok(0)
}

fn set_one(
    state: &mut LuaState,
    select: impl FnOnce(&mut ToyBoxFilters) -> &mut CategorySelection,
) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let selected = bool::from_stack(state, 2)?;
    select(&mut borrow_state_mut(state)?.world.toy_box_filters).set_one(index, selected);
    Ok(0)
}

fn is_selected(
    state: &mut LuaState,
    select: impl FnOnce(&ToyBoxFilters) -> &CategorySelection,
) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let selected = select(&borrow_state(state)?.world.toy_box_filters).includes(Some(index));
    selected.into_stack(state)
}

fn uses_default_category_filters(state: &mut LuaState) -> LuaResult<u32> {
    let is_default = {
        let world = &borrow_state(state)?.world;
        let filters = &world.toy_box_filters;
        filters.sources.all_selected()
            && filters.expansions.all_selected()
            && filters.visibility == ToyVisibility::default()
    };
    is_default.into_stack(state)
}

fn reset_category_filters(state: &mut LuaState) -> LuaResult<u32> {
    {
        let filters = &mut borrow_state_mut(state)?.world.toy_box_filters;
        filters.sources.set_all(true);
        filters.expansions.set_all(true);
        filters.visibility = ToyVisibility::default();
    }
    publish_toy_update(state)
}

// Mainline Blizzard_ToyBox.lua:109-119,143-158,178. Changes redraw the
// provider through TOYS_UPDATED; no new item or fanfare is implied.
fn register_visibility_filters(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("GetCollectedShown", |s| visibility(s, |v| v.collected))?
        .set_function("GetUncollectedShown", |s| visibility(s, |v| v.uncollected))?
        .set_function("GetUnusableShown", |s| visibility(s, |v| v.unusable))?
        .set_function("SetCollectedShown", |s| {
            set_visibility(s, |v| &mut v.collected)
        })?
        .set_function("SetUncollectedShown", |s| {
            set_visibility(s, |v| &mut v.uncollected)
        })?
        .set_function("SetUnusableShown", |s| {
            set_visibility(s, |v| &mut v.unusable)
        })?
        .set_function("ForceToyRefilter", publish_toy_update)
}

fn visibility(state: &mut LuaState, get: impl FnOnce(&ToyVisibility) -> bool) -> LuaResult<u32> {
    let shown = get(&borrow_state(state)?.world.toy_box_filters.visibility);
    shown.into_stack(state)
}

fn set_visibility(
    state: &mut LuaState,
    select: impl FnOnce(&mut ToyVisibility) -> &mut bool,
) -> LuaResult<u32> {
    let requested = bool::from_stack(state, 1)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let flag = select(&mut sim.world.toy_box_filters.visibility);
        let changed = *flag != requested;
        *flag = requested;
        changed
    };
    if changed {
        return publish_toy_update(state);
    }
    Ok(0)
}

fn publish_toy_update(state: &mut LuaState) -> LuaResult<u32> {
    crate::lua_api::script_helpers::fire_named_event_state(state, "TOYS_UPDATED", &[]);
    Ok(0)
}

// Retail and Forever Mainline/Blizzard_ToyBox.lua forward the owned item ID.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn pickup_toy(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::real::cursor_model;
    use crate::lua_api::state::CursorInfo;
    let item_id = u32::from_stack(state, 1)?;
    let owned = borrow_state(state)?
        .world
        .toys
        .iter()
        .any(|toy| toy.item_id == item_id && toy.is_collected);
    if owned {
        cursor_model::place(state, CursorInfo::ActionBar { item_id })?;
        cursor_model::legacy_changed(state);
    }
    Ok(0)
}
