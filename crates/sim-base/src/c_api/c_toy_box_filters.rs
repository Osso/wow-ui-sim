//! Toy Box search, visibility and category controls (R88h136) of the shared
//! collections model: Retail, Forever and Mists.

use std::collections::{HashMap, HashSet};

#[derive(Debug, Default, Clone)]
pub struct ToyBoxFilters {
    pub search: String,
    pub visibility: ToyVisibility,
    pub sources: CategorySelection,
    pub expansions: CategorySelection,
    pub categories: HashMap<u32, ToyCategories>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToyVisibility {
    pub collected: bool,
    pub uncollected: bool,
    pub unusable: bool,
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
    pub fn includes(&self, toy: &crate::lua_api::state_types::ToyData) -> bool {
        let collection_shown = if toy.is_collected {
            self.collected
        } else {
            self.uncollected
        };
        collection_shown && (toy.is_usable || self.unusable)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ToyCategories {
    pub source: u32,
    pub expansion: u32,
}

#[derive(Debug, Clone)]
pub struct CategorySelection {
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
    pub fn includes(&self, category: Option<u32>) -> bool {
        let inverted = category.is_some_and(|index| self.inverted.contains(&index));
        self.default_selected != inverted
    }

    pub fn set_all(&mut self, selected: bool) {
        self.default_selected = selected;
        self.inverted.clear();
    }

    pub fn set_one(&mut self, category: u32, selected: bool) {
        if selected == self.default_selected {
            self.inverted.remove(&category);
        } else {
            self.inverted.insert(category);
        }
    }

    pub fn all_selected(&self) -> bool {
        self.default_selected && self.inverted.is_empty()
    }
}

impl ToyBoxFilters {
    pub fn includes(&self, item_id: u32, name: &str) -> bool {
        let categories = self.categories.get(&item_id);
        self.sources.includes(categories.map(|row| row.source))
            && self
                .expansions
                .includes(categories.map(|row| row.expansion))
            && (self.search.is_empty() || name.to_lowercase().contains(&self.search))
    }
}
