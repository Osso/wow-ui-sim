//! Currency display-list state. Catalog positions identify headers; Lua indices do not.
use std::collections::HashMap;
#[cfg(any(modern_retail_api, feature = "client-mists"))]
use std::collections::HashSet;

#[cfg(any(modern_retail_api, feature = "client-mists"))]
use crate::lua_api::globals::currency_data::{self, CurrencyEntry};

#[cfg(any(modern_retail_api, feature = "client-mists"))]
pub(crate) type CurrencyListRow = (i32, CurrencyEntry);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurrencyAccountSource {
    pub character_guid: String,
    pub character_name: String,
    pub full_character_name: String,
    pub quantity: u64,
}

#[derive(Default)]
pub struct CurrencyTransferRules {
    pub faction_key_0: Option<bool>,
    pub faction_key_1: Option<bool>,
    pub award_condition_met: Option<bool>,
    pub quantity_cap_reached: Option<bool>,
    pub weekly_cap_reached: Option<bool>,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CurrencyTransferTransaction {
    #[serde(rename = "sourceCharacterGUID")]
    pub source_character_guid: String,
    pub source_character_name: String,
    pub full_source_character_name: String,
    #[serde(rename = "destinationCharacterGUID")]
    pub destination_character_guid: String,
    pub destination_character_name: String,
    pub full_destination_character_name: String,
    pub currency_type: u32,
    pub quantity_transferred: u64,
    pub total_quantity_consumed: u64,
    pub timestamp: u64,
}

pub struct CurrencyListState {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub transfer_history: Option<Vec<CurrencyTransferTransaction>>,
    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    collapsed_headers: HashSet<i32>,
    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    watched_overrides: HashMap<i32, bool>,
    #[cfg(any(feature = "client-wowforever", feature = "client-mists"))]
    unused_currencies: HashSet<i32>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    filter: i32,
    pub server_enabled: bool,
    pub account_context_present: bool,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub account_cache_invalidated: bool,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub cached_transaction_count: usize,
    pub transfer_rules: HashMap<i32, CurrencyTransferRules>,
    pub account_currency_sources: HashMap<i32, Vec<CurrencyAccountSource>>,
    pub account_loading: bool,
    pub transaction_loading: bool,
    pub pending_character_requests: usize,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    account_rows: Vec<CurrencyEntry>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    projected_account_rows: Vec<CurrencyEntry>,
}

impl Default for CurrencyListState {
    fn default() -> Self {
        Self {
            #[cfg(any(modern_retail_api, feature = "client-mists"))]
            collapsed_headers: HashSet::new(),
            #[cfg(any(modern_retail_api, feature = "client-mists"))]
            watched_overrides: HashMap::new(),
            #[cfg(any(feature = "client-wowforever", feature = "client-mists"))]
            unused_currencies: HashSet::new(),
            #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
            filter: 1,
            #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
            transfer_history: Some(Vec::new()),
            server_enabled: false,
            account_context_present: true,
            #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
            account_cache_invalidated: false,
            #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
            cached_transaction_count: 0,
            transfer_rules: HashMap::new(),
            account_currency_sources: HashMap::new(),
            account_loading: false,
            transaction_loading: false,
            pending_character_requests: 0,
            #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
            account_rows: Vec::new(),
            #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
            projected_account_rows: Vec::new(),
        }
    }
}

impl CurrencyListState {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub fn filter(&self) -> i32 {
        self.filter
    }

    pub fn account_data_ready(&self) -> bool {
        !self.account_loading && !self.transaction_loading && self.pending_character_requests == 0
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) fn set_filter(&mut self, filter: i32) {
        self.filter = filter;
        if filter == 2 {
            self.request_account_data();
        }
        if filter != 2 {
            self.projected_account_rows.clear();
        } else if self.account_data_ready() {
            self.projected_account_rows.clone_from(&self.account_rows);
        }
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) fn request_account_data(&mut self) {
        if !self.server_enabled || !self.account_context_present || self.account_loading {
            return;
        }
        if self.account_cache_invalidated {
            self.account_rows.clear();
            self.account_currency_sources.clear();
            self.cached_transaction_count = 0;
            self.account_cache_invalidated = false;
        }
        if self.account_rows.is_empty() && self.account_currency_sources.is_empty() {
            self.account_loading = true;
        }
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub fn complete_account_request(&mut self, rows: Vec<CurrencyEntry>) {
        self.account_loading = false;
        self.account_rows = rows;
        if self.filter == 2 && self.account_data_ready() {
            self.projected_account_rows.clone_from(&self.account_rows);
        }
    }

    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    pub(crate) fn is_watched(&self, entry: &CurrencyEntry) -> bool {
        self.watched_overrides
            .get(&entry.currency_id)
            .copied()
            .unwrap_or(entry.is_show_in_backpack)
    }

    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    pub(crate) fn set_watched(&mut self, currency_id: i32, watched: bool) {
        self.watched_overrides.insert(currency_id, watched);
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) fn contains_currency(&self, id: i32) -> bool {
        currency_data::get_currency_by_id(id).is_some()
            || self
                .projected_account_rows
                .iter()
                .any(|row| !row.is_header && row.currency_id == id)
    }

    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    pub(crate) fn displayed_entries(&self) -> Vec<CurrencyListRow> {
        let mut hidden_below_depth = None;
        self.ordered_entries()
            .into_iter()
            .filter(|(key, entry)| {
                if hidden_below_depth.is_some_and(|depth| entry.depth > depth) {
                    return false;
                }
                hidden_below_depth = if entry.is_header && self.collapsed_headers.contains(key) {
                    Some(entry.depth)
                } else {
                    None
                };
                true
            })
            .collect()
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    fn account_entries(&self) -> impl Iterator<Item = CurrencyListRow> + '_ {
        (currency_data::currency_list_size() + 1..).zip(self.projected_account_rows.iter().copied())
    }

    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    fn ordered_entries(&self) -> Vec<CurrencyListRow> {
        let rows = (1..=currency_data::currency_list_size()).filter_map(|index| {
            currency_data::get_currency_list_entry(index).map(|entry| (index, *entry))
        });
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        let rows = rows.chain(self.account_entries());
        let rows: Vec<_> = rows.collect();
        #[cfg(any(feature = "client-wowforever", feature = "client-mists"))]
        let rows = self.relocate_unused(rows);
        rows
    }

    #[cfg(any(feature = "client-wowforever", feature = "client-mists"))]
    pub(crate) fn set_unused(&mut self, currency_id: i32, unused: bool) {
        if unused {
            self.unused_currencies.insert(currency_id);
        } else {
            self.unused_currencies.remove(&currency_id);
        }
    }

    #[cfg(any(feature = "client-wowforever", feature = "client-mists"))]
    fn relocate_unused(&self, rows: Vec<CurrencyListRow>) -> Vec<CurrencyListRow> {
        let (mut active, mut unused): (Vec<_>, Vec<_>) = rows.into_iter().partition(|(_, row)| {
            row.is_header || !self.unused_currencies.contains(&row.currency_id)
        });
        if unused.is_empty() {
            return active;
        }
        active.push((i32::MAX, currency_data::header("Unused")));
        for (_, row) in &mut unused {
            row.depth = 1;
        }
        active.extend(unused);
        active
    }

    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    pub(crate) fn displayed_entry(&self, index: i32) -> Option<CurrencyListRow> {
        let offset = usize::try_from(index.checked_sub(1)?).ok()?;
        self.displayed_entries().get(offset).copied()
    }

    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    pub(crate) fn header_expanded(&self, index: i32) -> bool {
        self.displayed_entry(index)
            .is_some_and(|(key, entry)| entry.is_header && !self.collapsed_headers.contains(&key))
    }

    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    pub(crate) fn set_header_expanded(&mut self, index: i32, expanded: bool) {
        let Some((key, entry)) = self.displayed_entry(index) else {
            return;
        };
        if !entry.is_header {
            return;
        }
        if expanded {
            self.collapsed_headers.remove(&key);
        } else {
            self.collapsed_headers.insert(key);
        }
    }
}
