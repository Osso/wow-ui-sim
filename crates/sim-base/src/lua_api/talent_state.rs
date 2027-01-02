//! Talent tree interactive state (ranks purchased, selections, currency mappings).

use crate::lua_api::globals::hero_talents::node_price;
use crate::lua_api::globals::missing_surface::traits::DELVES_COMPANION_CONFIG_ID;
use crate::lua_api::globals::starter_build;
use std::collections::{BTreeSet, HashMap, HashSet};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TalentLoadoutState {
    pub node_ranks: HashMap<u32, u32>,
    pub node_selections: HashMap<u32, u32>,
}

/// A trait config that is no combat config, with the same fields as the active config. It is kept
/// apart from the combat configs because their number is limited and gives new config numbers.
#[derive(Clone, Debug, Default)]
pub struct ParkedConfig {
    config_id: i32,
    node_ranks: HashMap<u32, u32>,
    node_selections: HashMap<u32, u32>,
    currency_spent: HashMap<u32, u32>,
    config_states: HashMap<i32, TalentLoadoutState>,
    committed_config_states: HashMap<i32, TalentLoadoutState>,
}

impl ParkedConfig {
    fn without_ranks(config_id: i32) -> Self {
        let states = HashMap::from([(config_id, TalentLoadoutState::default())]);
        Self {
            config_id,
            config_states: states.clone(),
            committed_config_states: states,
            ..Default::default()
        }
    }
}

/// The active config of a specialization has the number of the specialization plus this. The
/// number is the simulator's own choice. Forever's specializations are far from all other
/// config numbers.
pub const FIRST_ACTIVE_CONFIG: i32 = if cfg!(feature = "client-wowforever") {
    0
} else {
    100_000
};

/// The one config that is active while the player has this specialization. A loadout is
/// another config: `LoadConfig` copies it into this one (VERIFIED, clean-room answer 473).
pub(crate) fn active_config_of_spec(spec_id: u32) -> Option<i32> {
    let mut specs = crate::specializations::SPECS.iter();
    specs
        .any(|spec| spec.id == spec_id)
        .then_some(FIRST_ACTIVE_CONFIG + spec_id as i32)
}

/// The specialization whose active config this is. `None` for each other number.
pub fn spec_of_active_config(config_id: i32) -> Option<u32> {
    let spec_id = u32::try_from(config_id.checked_sub(FIRST_ACTIVE_CONFIG)?).ok()?;
    active_config_of_spec(spec_id).map(|_| spec_id)
}

pub(crate) fn build_currency_maps() -> (HashMap<u32, u32>, HashMap<u32, u32>) {
    let groups = build_group_currency_map();
    let nodes = build_node_currency_map(&groups);
    (groups, nodes)
}

fn build_group_currency_map() -> HashMap<u32, u32> {
    use crate::traits::TRAIT_COND_DB;
    let mut map = HashMap::new();
    for (_, cond) in TRAIT_COND_DB.entries() {
        if cond.cond_type == 0 && cond.group_id != 0 && cond.currency_id != 0 {
            map.insert(cond.group_id, cond.currency_id);
        }
    }
    map
}

fn build_node_currency_map(group_currency_map: &HashMap<u32, u32>) -> HashMap<u32, u32> {
    use super::globals::hero_talents::{hero_tree_currency, priced_node_currency};
    use crate::traits::{TRAIT_NODE_DB, TRAIT_TREE_DB};
    let mut map = HashMap::new();
    for (&node_id, node) in TRAIT_NODE_DB.entries() {
        if cfg!(feature = "client-wowforever")
            && let Some(tree) = TRAIT_TREE_DB.get(&node.tree_id)
        {
            if let [currency] = tree.currency_ids {
                map.insert(node_id, *currency);
                continue;
            }
        }
        let currency =
            hero_tree_currency(node.sub_tree_id).or_else(|| priced_node_currency(node_id));
        if let Some(currency_id) = currency {
            map.insert(node_id, currency_id);
            continue;
        }
        for &gid in node.group_ids {
            if let Some(&cid) = group_currency_map.get(&gid) {
                map.insert(node_id, cid);
                break;
            }
        }
    }
    map
}

fn seed_hero_spec_nodes(active_spec_id: u32) -> (HashMap<u32, u32>, HashMap<u32, u32>) {
    let mut node_ranks = HashMap::new();
    let mut node_selections = HashMap::new();
    super::globals::hero_talents::auto_select_hero_spec_for_spec(
        active_spec_id,
        &mut node_ranks,
        &mut node_selections,
    );
    (node_ranks, node_selections)
}

pub fn tally_currency_spent(
    node_ranks: &HashMap<u32, u32>,
    node_currency_map: &HashMap<u32, u32>,
) -> HashMap<u32, u32> {
    let mut spent = HashMap::new();
    for (&node_id, &ranks) in node_ranks {
        if let Some(&currency_id) = node_currency_map.get(&node_id) {
            *spent.entry(currency_id).or_insert(0) += ranks * node_price(node_id);
        }
    }
    spent
}

pub(crate) fn default_loadout_state_for_spec(active_spec_id: u32) -> TalentLoadoutState {
    let (node_ranks, node_selections) = seed_hero_spec_nodes(active_spec_id);
    TalentLoadoutState {
        node_ranks,
        node_selections,
    }
}

fn default_loadout_states_for_spec(active_spec_id: u32) -> HashMap<i32, TalentLoadoutState> {
    let state = default_loadout_state_for_spec(active_spec_id);
    active_config_of_spec(active_spec_id)
        .map(|config_id| (config_id, state))
        .into_iter()
        .collect()
}

/// A late answer of the server.
#[cfg(modern_retail_api)]
#[derive(Clone, Copy, Debug)]
pub enum TalentReply {
    /// `TRAIT_CONFIG_UPDATED` of this config.
    Updated(i32),
    StarterBuildRefused,
}

/// Talent tree interactive state.
pub struct TalentState {
    /// EMULATED Forever legacy grid inputs, separate from Retail trait data.
    pub forever: crate::c_api::forever_talents::ForeverTalentState,
    /// Supplied lifetime talent-award history; false means empty host history.
    /// Native acquisition and its relationship to level/current ranks are unknown.
    pub has_earned_talent_point: bool,
    /// Scenario input, not a native specialization eligibility rule.
    pub spec_selection_enabled: bool,
    /// Active spec ID for the current loadout state.
    pub active_spec_id: u32,
    /// Spec currently loaded into the talent viewer surface.
    pub view_spec_id: Option<u32>,
    pub view_level: Option<i32>,
    /// Ranks and selections of the talent viewer, from `C_ClassTalents.ViewLoadout`.
    #[cfg(modern_retail_api)]
    pub view_loadout: TalentLoadoutState,
    /// Per-node purchased ranks: node_id → ranks_purchased (default 0).
    pub node_ranks: HashMap<u32, u32>,
    /// Per-node selected entry (for choice nodes): node_id → entry_id.
    pub node_selections: HashMap<u32, u32>,
    /// Group → currency mapping (built at init from cond_type=0 conditions).
    pub group_currency_map: HashMap<u32, u32>,
    /// Node → currency mapping (built at init from group membership).
    pub node_currency_map: HashMap<u32, u32>,
    /// Cached spent totals by currency for fast talent condition checks.
    pub currency_spent: HashMap<u32, u32>,
    /// The active config of the specialization or, on Forever, of the talent group.
    pub active_config_id: i32,
    /// The loadout that the talent window stored per specialization. A delete does not clear it
    /// (VERIFIED, clean-room answer 494).
    pub last_selected_config_id_by_spec_id: HashMap<u32, i32>,
    /// The server answer to `LoadConfig` or `SetStarterBuildActive`; it follows at the next tick.
    #[cfg(modern_retail_api)]
    pub pending_load_reply: Option<TalentReply>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub pending_save: Option<crate::c_api::class_talent_save::PendingSave>,
    /// Whether the player can currently change talents. Drives
    /// `C_ClassTalents.CanChangeTalents`. Seeded true (out of combat,
    /// not in arena preparation). Flip off before firing combat enter
    /// events in tests.
    pub can_change_talents: bool,
    /// The active configs with the starter build flag (VERIFIED, 690: one flag of a config). A new
    /// config has it; that is the simulator's own choice.
    pub starter_build_configs: HashSet<i32>,
    /// Working loadout state per config ID.
    pub config_states: HashMap<i32, TalentLoadoutState>,
    /// The config of the Delves companion. During its edit it holds the class talents.
    pub parked: ParkedConfig,
    /// Committed loadout state per config ID.
    pub committed_config_states: HashMap<i32, TalentLoadoutState>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub saved_loadouts: crate::c_api::class_talent_configs::SavedLoadouts,
}

impl TalentState {
    /// Build talent state with currency mappings derived from the trait databases.
    pub fn new() -> Self {
        Self::for_spec_id(if cfg!(feature = "client-wowforever") {
            1486
        } else {
            66
        })
    }

    /// Build talent state seeded for a specific specialization.
    /// INFERRED (R88h110): Camelot's 70707 catalog has one primary config per
    /// class, not a selectable specialization. Host input can still enable it.
    pub fn for_spec_id(active_spec_id: u32) -> Self {
        let (group_currency_map, node_currency_map) = build_currency_maps();
        let (node_ranks, node_selections) = seed_hero_spec_nodes(active_spec_id);
        let mut talents = Self::empty_for_spec(active_spec_id);
        talents.currency_spent = tally_currency_spent(&node_ranks, &node_currency_map);
        talents.node_ranks = node_ranks;
        talents.node_selections = node_selections;
        talents.group_currency_map = group_currency_map;
        talents.node_currency_map = node_currency_map;
        talents
    }

    fn empty_for_spec(active_spec_id: u32) -> Self {
        let config_states = default_loadout_states_for_spec(active_spec_id);
        Self {
            forever: crate::c_api::forever_talents::ForeverTalentState::default(),
            has_earned_talent_point: false,
            spec_selection_enabled: !cfg!(feature = "client-wowforever"),
            active_spec_id,
            view_spec_id: None,
            view_level: None,
            #[cfg(modern_retail_api)]
            view_loadout: TalentLoadoutState::default(),
            node_ranks: HashMap::new(),
            node_selections: HashMap::new(),
            group_currency_map: HashMap::new(),
            node_currency_map: HashMap::new(),
            currency_spent: HashMap::new(),
            active_config_id: active_config_of_spec(active_spec_id).unwrap_or(1),
            last_selected_config_id_by_spec_id: HashMap::new(),
            #[cfg(modern_retail_api)]
            pending_load_reply: None,
            #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
            pending_save: None,
            can_change_talents: true,
            starter_build_configs: active_config_of_spec(active_spec_id)
                .filter(|_| starter_build::has_starter_build(active_spec_id))
                .into_iter()
                .collect(),
            config_states: config_states.clone(),
            committed_config_states: config_states,
            parked: ParkedConfig::without_ranks(DELVES_COMPANION_CONFIG_ID),
            #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
            saved_loadouts: Default::default(),
        }
    }

    pub fn active_loadout_state(&self) -> TalentLoadoutState {
        TalentLoadoutState {
            node_ranks: self.node_ranks.clone(),
            node_selections: self.node_selections.clone(),
        }
    }

    fn apply_loadout_state(&mut self, state: &TalentLoadoutState) {
        self.node_ranks = state.node_ranks.clone();
        self.node_selections = state.node_selections.clone();
        self.currency_spent = tally_currency_spent(&self.node_ranks, &self.node_currency_map);
    }

    fn persist_active_loadout_state(&mut self) {
        self.config_states
            .insert(self.active_config_id, self.active_loadout_state());
    }

    pub fn ensure_config_state(&mut self, config_id: i32) {
        if self.config_states.contains_key(&config_id) {
            return;
        }
        let spec_id = self.active_spec_id;
        let is_active_config = active_config_of_spec(spec_id) == Some(config_id);
        if is_active_config && starter_build::has_starter_build(spec_id) {
            self.starter_build_configs.insert(config_id);
        }
        let default_state = default_loadout_state_for_spec(spec_id);
        self.config_states.insert(config_id, default_state.clone());
        self.committed_config_states
            .insert(config_id, default_state);
    }

    /// Total points spent for a given currency across all nodes.
    pub fn spent_for_currency(&self, currency_id: u32) -> u32 {
        self.currency_spent.get(&currency_id).copied().unwrap_or(0)
    }

    /// Set a node's purchased rank and update cached currency totals.
    pub fn set_node_rank(&mut self, node_id: u32, new_rank: u32) {
        let old_rank = self.node_ranks.get(&node_id).copied().unwrap_or(0);
        if old_rank == new_rank {
            return;
        }

        if new_rank == 0 {
            self.node_ranks.remove(&node_id);
        } else {
            self.node_ranks.insert(node_id, new_rank);
        }

        if let Some(&currency_id) = self.node_currency_map.get(&node_id) {
            let price = node_price(node_id);
            let entry = self.currency_spent.entry(currency_id).or_insert(0);
            *entry = *entry + new_rank * price - old_rank * price;
            if *entry == 0 {
                self.currency_spent.remove(&currency_id);
            }
        }
        self.persist_active_loadout_state();
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub fn wipe_active_loadout(&mut self) {
        let empty = TalentLoadoutState::default();
        self.apply_loadout_state(&empty);
        self.persist_active_loadout_state();
        self.committed_config_states
            .insert(self.active_config_id, empty);
        if let Some(group) = self.forever.groups.get_mut(self.forever.current_group) {
            group.selected_ids.clear();
            group.tier_mask = 0;
        }
    }

    /// Update a node's selected entry.
    pub fn set_node_selection(&mut self, node_id: u32, entry_id: Option<u32>) {
        let Some(entry_id) = entry_id else {
            self.node_selections.remove(&node_id);
            return;
        };
        self.node_selections.insert(node_id, entry_id);
        self.persist_active_loadout_state();
    }

    pub fn is_parked_config(&self, config_id: i32) -> bool {
        config_id == self.parked.config_id
    }

    /// Exchange the active config and the parked config.
    pub fn swap_parked_config(&mut self) {
        use std::mem::swap;
        let parked = &mut self.parked;
        swap(&mut self.active_config_id, &mut parked.config_id);
        swap(&mut self.node_ranks, &mut parked.node_ranks);
        swap(&mut self.node_selections, &mut parked.node_selections);
        swap(&mut self.currency_spent, &mut parked.currency_spent);
        swap(&mut self.config_states, &mut parked.config_states);
        swap(
            &mut self.committed_config_states,
            &mut parked.committed_config_states,
        );
    }

    pub fn is_active_config(&self, config_id: i32) -> bool {
        config_id == self.active_config_id
    }

    pub fn has_staged_changes(&self, config_id: i32) -> bool {
        !self.staged_purchases(config_id).is_empty()
            || !self.staged_refunds(config_id).is_empty()
            || !self.staged_selection_swaps(config_id).is_empty()
    }

    pub fn staged_purchases(&self, config_id: i32) -> Vec<u32> {
        self.staged_rank_changes(config_id, |working, committed| working > committed)
    }

    pub fn staged_refunds(&self, config_id: i32) -> Vec<u32> {
        self.staged_rank_changes(config_id, |working, committed| working < committed)
    }

    pub fn staged_selection_swaps(&self, config_id: i32) -> Vec<u32> {
        let Some(working) = self.working_loadout_state(config_id) else {
            return Vec::new();
        };
        let Some(committed) = self.committed_loadout_state(config_id) else {
            return Vec::new();
        };

        selection_change_ids(working, committed)
            .into_iter()
            .filter(|node_id| {
                matches!(
                    (
                        working.node_selections.get(node_id),
                        committed.node_selections.get(node_id),
                    ),
                    (Some(working_entry), Some(committed_entry))
                        if working_entry != committed_entry
                )
            })
            .collect()
    }

    pub fn staged_cost_deltas(&self, config_id: i32) -> Vec<(u32, i32)> {
        let Some(working) = self.working_loadout_state(config_id) else {
            return Vec::new();
        };
        let Some(committed) = self.committed_loadout_state(config_id) else {
            return Vec::new();
        };

        let working_spent = tally_currency_spent(&working.node_ranks, &self.node_currency_map);
        let committed_spent = tally_currency_spent(&committed.node_ranks, &self.node_currency_map);

        currency_change_ids(&working_spent, &committed_spent)
            .into_iter()
            .filter_map(|currency_id| {
                let working_amount = working_spent.get(&currency_id).copied().unwrap_or(0) as i32;
                let committed_amount =
                    committed_spent.get(&currency_id).copied().unwrap_or(0) as i32;
                let delta = working_amount - committed_amount;
                (delta != 0).then_some((currency_id, delta))
            })
            .collect()
    }

    pub fn seed_camelot_primary_config(&mut self) {
        if self.forever.loaded_configs.is_empty() {
            self.forever
                .loaded_configs
                .push(crate::c_api::forever_talents::LoadedTraitConfig {
                    id: self.active_config_id,
                    is_combat: true,
                    combat_flags: 1,
                });
        }
    }

    pub fn switch_camelot_class(&mut self, spec_id: u32) {
        let legacy_ranks: Vec<_> = self
            .node_ranks
            .iter()
            .filter(|(id, _)| is_legacy_node(**id))
            .map(|(&id, &rank)| (id, rank))
            .collect();
        self.switch_to_spec(spec_id);
        self.forever.loaded_configs.clear();
        self.forever.current_group = 0;
        self.seed_camelot_primary_config();
        for (node, rank) in legacy_ranks {
            self.set_node_rank(node, rank);
        }
    }

    /// The ranks of the old specialization stay in its config. Call through
    /// `SimState::refresh_class_kit`, which knows the player's specialization.
    pub fn switch_to_spec(&mut self, spec_id: u32) {
        let Some(config_id) = active_config_of_spec(spec_id) else {
            return;
        };
        self.active_spec_id = spec_id;
        self.view_spec_id = None;
        self.view_level = None;
        self.activate_config(config_id);
    }

    pub fn initialize_view_loadout(&mut self, spec_id: u32, level: Option<i32>) {
        self.view_spec_id = Some(spec_id);
        self.view_level = level;
        #[cfg(modern_retail_api)]
        {
            self.view_loadout = TalentLoadoutState::default();
        }
    }

    /// The specialization of an active config or of a saved loadout.
    pub fn spec_of_config(&self, config_id: i32) -> Option<u32> {
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        if let Some(spec_id) = self.saved_loadouts.spec_for_id(config_id) {
            return Some(spec_id);
        }
        spec_of_active_config(config_id)
    }

    /// Change to the config of another specialization or talent group. This selects no loadout.
    pub fn activate_config(&mut self, config_id: i32) {
        self.persist_active_loadout_state();
        self.active_config_id = config_id;
        self.ensure_config_state(config_id);
        if let Some(state) = self.config_states.get(&config_id).cloned() {
            self.apply_loadout_state(&state);
        }
    }

    /// The class nodes whose rank or entry differs between `ranks` and the stored loadout.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub fn nodes_to_save(&self, ranks: &TalentLoadoutState, loadout_id: i32) -> Vec<u32> {
        let Some(stored) = self.committed_loadout_state(loadout_id) else {
            return Vec::new();
        };
        let rank = |state: &TalentLoadoutState, node| state.node_ranks.get(&node).copied();
        rank_change_ids(ranks, stored)
            .union(&selection_change_ids(ranks, stored))
            .copied()
            .filter(|&node| !is_legacy_node(node))
            .filter(|&node| {
                rank(ranks, node).unwrap_or(0) != rank(stored, node).unwrap_or(0)
                    || ranks.node_selections.get(&node) != stored.node_selections.get(&node)
            })
            .collect()
    }

    pub fn update_active_loadout_state(&mut self) {
        self.persist_active_loadout_state();
    }

    pub fn committed_loadout_state(&self, config_id: i32) -> Option<&TalentLoadoutState> {
        let parked = &self.parked.committed_config_states;
        let states = &self.committed_config_states;
        states.get(&config_id).or_else(|| parked.get(&config_id))
    }

    pub fn working_loadout_state(&self, config_id: i32) -> Option<&TalentLoadoutState> {
        let parked = &self.parked.config_states;
        let states = &self.config_states;
        states.get(&config_id).or_else(|| parked.get(&config_id))
    }

    fn staged_rank_changes(
        &self,
        config_id: i32,
        include_node: impl Fn(u32, u32) -> bool,
    ) -> Vec<u32> {
        let Some(working) = self.working_loadout_state(config_id) else {
            return Vec::new();
        };
        let Some(committed) = self.committed_loadout_state(config_id) else {
            return Vec::new();
        };

        rank_change_ids(working, committed)
            .into_iter()
            .filter(|node_id| {
                let working_rank = working.node_ranks.get(node_id).copied().unwrap_or(0);
                let committed_rank = committed.node_ranks.get(node_id).copied().unwrap_or(0);
                include_node(working_rank, committed_rank)
            })
            .collect()
    }

    pub fn is_starter_build_active(&self) -> bool {
        self.starter_build_configs.contains(&self.active_config_id)
    }

    pub fn set_starter_build_active(&mut self, is_active: bool) {
        if is_active {
            self.starter_build_configs.insert(self.active_config_id);
        } else {
            self.starter_build_configs.remove(&self.active_config_id);
        }
    }

    /// Commits the starter build of the active specialization for the points of this level.
    pub fn commit_starter_build(&mut self, level: i32) {
        let currencies = &self.node_currency_map;
        let loadout = starter_build::loadout_at_level(self.active_spec_id, level, currencies);
        self.apply_loadout_state(&loadout);
        self.persist_active_loadout_state();
        self.commit_active_config();
    }

    pub fn commit_active_config(&mut self) {
        self.committed_config_states
            .insert(self.active_config_id, self.active_loadout_state());
    }

    /// The character has no bought talents, and the starter build is off.
    pub fn reset_talents(&mut self) {
        self.set_starter_build_active(false);
        self.apply_loadout_state(&default_loadout_state_for_spec(self.active_spec_id));
        self.persist_active_loadout_state();
        self.commit_active_config();
    }
}

/// The loads and commits of the loadouts of `C_ClassTalents`.
#[cfg(modern_retail_api)]
impl TalentState {
    /// Go back to the committed ranks of the active config. False without staged changes.
    pub fn drop_staged_changes(&mut self) -> bool {
        let config_id = self.active_config_id;
        if !self.has_staged_changes(config_id) {
            return false;
        }
        let Some(committed) = self.committed_loadout_state(config_id).cloned() else {
            return false;
        };
        self.apply_loadout_state(&committed);
        self.persist_active_loadout_state();
        true
    }

    /// Copy a loadout into the active config as staged changes. Returns the nodes with a higher
    /// rank, or `None` without a difference. Call `drop_staged_changes` first.
    pub fn stage_loadout(&mut self, loadout_id: i32) -> Option<Vec<u32>> {
        let mut loaded = self.committed_loadout_state(loadout_id)?.clone();
        let current = self.active_loadout_state();
        // A loadout has class talents only. The other trees stay as they are.
        loaded.node_ranks.retain(|&node, _| !is_legacy_node(node));
        loaded
            .node_selections
            .retain(|&node, _| !is_legacy_node(node));
        let legacy = |row: &(&u32, &u32)| is_legacy_node(*row.0);
        loaded
            .node_ranks
            .extend(current.node_ranks.iter().filter(legacy));
        loaded
            .node_selections
            .extend(current.node_selections.iter().filter(legacy));
        if loaded == current {
            return None;
        }
        self.apply_loadout_state(&loaded);
        self.persist_active_loadout_state();
        Some(raised_nodes(&loaded, &current))
    }
}

fn is_legacy_node(node_id: u32) -> bool {
    crate::traits::TRAIT_NODE_DB
        .get(&node_id)
        .is_some_and(|node| crate::c_api::forever_talents::legacy_tree(node.tree_id))
}

/// The nodes whose loaded entry gets a higher rank. The client keeps the order of the saved
/// entries (VERIFIED, 494). Our loadouts have no order, so this is the order of the node numbers.
#[cfg(modern_retail_api)]
fn raised_nodes(loaded: &TalentLoadoutState, current: &TalentLoadoutState) -> Vec<u32> {
    rank_change_ids(loaded, current)
        .union(&selection_change_ids(loaded, current))
        .copied()
        .filter(|&node| {
            let entry = loaded.node_selections.get(&node);
            let same_entry = entry == current.node_selections.get(&node);
            let old_rank = if same_entry {
                entry_rank(current, node)
            } else {
                0
            };
            entry_rank(loaded, node) > old_rank
        })
        .collect()
}

/// A selected entry of a node without ranks counts as one rank.
#[cfg(modern_retail_api)]
fn entry_rank(state: &TalentLoadoutState, node: u32) -> u32 {
    let ranks = state.node_ranks.get(&node).copied().unwrap_or(0);
    ranks.max(state.node_selections.contains_key(&node).into())
}

fn rank_change_ids(working: &TalentLoadoutState, committed: &TalentLoadoutState) -> BTreeSet<u32> {
    working
        .node_ranks
        .keys()
        .chain(committed.node_ranks.keys())
        .copied()
        .collect()
}

fn selection_change_ids(
    working: &TalentLoadoutState,
    committed: &TalentLoadoutState,
) -> BTreeSet<u32> {
    working
        .node_selections
        .keys()
        .chain(committed.node_selections.keys())
        .copied()
        .collect()
}

fn currency_change_ids(
    working: &HashMap<u32, u32>,
    committed: &HashMap<u32, u32>,
) -> BTreeSet<u32> {
    working.keys().chain(committed.keys()).copied().collect()
}
