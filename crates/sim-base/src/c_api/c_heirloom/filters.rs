//! Heirloom filter state shared across both namespaces on the clients of the
//! shared collections model: Retail, Forever and Mists.
use crate::c_api::collection_name_search::CollectionNameSearch;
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
    pub collected: bool,
    pub uncollected: bool,
    pub blocked_sources: BTreeSet<i32>,
    pub item_sources: BTreeMap<u32, i32>,
    pub search: CollectionNameSearch,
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
    pub fn source(&self, item: u32) -> Option<i32> {
        if self.item_sources.is_empty() {
            return DATA_SOURCE;
        }
        self.item_sources.get(&item).copied()
    }

    pub fn sources(&self) -> BTreeSet<i32> {
        if self.item_sources.is_empty() {
            return DATA_SOURCE.into_iter().collect();
        }
        self.item_sources.values().copied().collect()
    }

    pub fn matches_name(&self, name: &str) -> bool {
        self.search.matches(name)
    }

    pub fn all_collections(&self) -> bool {
        self.collected && self.uncollected
    }
    pub fn all_sources(&self) -> bool {
        self.blocked_sources.is_empty()
    }
    pub fn set_sources(&mut self, checked: bool) {
        self.blocked_sources = if checked {
            BTreeSet::new()
        } else {
            self.sources()
        };
    }
}
