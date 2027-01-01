//! Crafting / profession dynamic state.

use crate::lua_api::globals::profession_data::skill_lines::LineRank;
use std::collections::{BTreeSet, HashMap, HashSet};

/// A data source change of `C_TradeSkillUI.OpenRecipe` that is not complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataSourceChange {
    /// The profession that was open before. The window keeps its categories until the change.
    pub from: Option<i32>,
    /// False: `TRADE_SKILL_DATA_SOURCE_CHANGING` goes out on the next tick. True: the child line
    /// changes and `TRADE_SKILL_DATA_SOURCE_CHANGED` goes out on the next tick.
    pub announced: bool,
}

/// Whose recipes the window shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum RecipeSource {
    #[default]
    Player,
    Guild,
    GuildMember,
    /// A profession link in the chat; the name of its owner.
    Linked(Option<String>),
    /// The weapon runes of a death knight.
    Runeforging,
}

impl CraftingState {
    /// The profession of which the window has the categories.
    pub fn listed_profession_id(&self) -> Option<i32> {
        self.data_source_change
            .map_or(self.active_base_profession_id, |change| change.from)
    }

    pub fn is_near_focus(&self, name: &str) -> bool {
        !self.distant_spell_focuses.contains(name)
    }
}

/// Mutable crafting state. Static profession/recipe catalogue still
/// lives in `globals::profession_data`; this struct only carries
/// what the player has actually done with it.
#[derive(Debug, Clone, Default)]
pub struct CraftingState {
    pub reagents: crate::c_api::crafting_reagents::CraftingInputs,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub operations: crate::c_api::crafting_tables::trade_skill_operations::OperationInputs,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub submissions: crate::c_api::crafting_tables::trade_skill_submissions::SubmissionState,
    /// Recipe-list search text; an empty string disables name filtering.
    pub recipe_name_filter: String,
    /// Recipe-list display filters other than the name search.
    pub recipe_filters: RecipeListFilters,
    /// One deferred recipe-list update for changes of a filter or of the known recipes.
    pub recipe_filter_update_pending: bool,
    /// One deferred recipe-list update for completed bag batches.
    pub recipe_bag_update_pending: bool,
    pub(crate) customer_order_favorites: HashSet<i32>,
    pub(crate) recipe_favorites: crate::c_api::c_trade_skill_favorites::RecipeFavorites,
    /// Currently-selected skill line: a profession or its line for one expansion.
    /// `None` until `C_TradeSkillUI.
    /// SetProfessionChildSkillLineID` is called or the player opens
    /// a trainer. `Some(0)`: no line, during a data source change from a closed window.
    pub selected_profession_id: Option<i32>,
    /// The lines that `SetProfessionChildSkillLineID` selected, by the profession.
    pub saved_child_lines: HashMap<i32, i32>,
    /// Base skill line of the active trade-skill session, independent of the selected child.
    pub active_base_profession_id: Option<i32>,
    /// `C_TradeSkillUI.IsDataSourceChanging` is true while this is set.
    pub data_source_change: Option<DataSourceChange>,
    /// Client-wide count of the data source changes: `ProfessionInfo.sourceCounter`.
    pub source_counter: u32,
    /// Supplied Retail selection context; when present, ignore the base skill-line match.
    #[cfg(feature = "retail-12-1-5")]
    pub profession_selection_context: bool,
    /// Supplied Retail secondary skill line (R88h204 input B); native writers unknown.
    #[cfg(feature = "retail-12-1-5")]
    pub secondary_profession_selection_skill_line: Option<i32>,
    /// Supplied Garrison NPC trade-skill interaction; independent of the base skill.
    pub garrison_trade_skill_npc_open: bool,
    /// Skill lines of which the guild has recipes. The host supplies them.
    pub guild_recipe_lines: BTreeSet<i32>,
    /// Whose recipes the open window shows.
    pub recipe_source: RecipeSource,
    /// Spell focus objects, such as an anvil, that the player is not near. The world has no
    /// objects, so each other one is near.
    pub distant_spell_focuses: BTreeSet<String>,
    /// Ranks that differ from the start of the simulator, by skill line. Read them with
    /// `profession_data::skill_lines::line_rank`.
    pub skill_ranks: HashMap<i32, LineRank>,
    /// Recipes that `A_Admin.LearnRecipe` (true) or `UnlearnRecipe` (false) changed. Read them with
    /// `profession_data::is_recipe_known`.
    pub recipe_knowledge: HashMap<i32, bool>,
    /// Recipes with a successful inventory transaction in this simulation.
    pub completed_recipe_ids: HashSet<i32>,
    /// Professions the player has abandoned. Populated by `AbandonSkill(skillLine)`
    /// and `A_Admin.UnlearnProfession(skillLineId)`. Filters all profession queries.
    pub unlearned_profession_ids: HashSet<i32>,
    /// Currently selected legacy CraftFrame list index.
    pub selected_craft_index: Option<i32>,
}

/// Recipe-list display filters for `C_TradeSkillUI`; see
/// `docs/specs/trade-skill-recipe-filters.md`.
#[derive(Clone, Debug, PartialEq)]
pub struct RecipeListFilters {
    pub show_learned: bool,
    /// INFERRED: unlearned recipes start hidden, preserving the catalogue's
    /// learned-only list until the UI applies `Professions.SetDefaultFilters`.
    pub show_unlearned: bool,
    pub only_makeable: bool,
    pub only_available_for_orders: bool,
    pub only_skill_up: bool,
    pub only_first_craft: bool,
    /// Filtered-out `Enum.BattlePetSources` indices.
    pub filtered_source_types: BTreeSet<i32>,
    /// Filtered-out filterable inventory-slot indices.
    pub filtered_inventory_slots: BTreeSet<i32>,
    /// Filtered-out recipe category IDs.
    pub filtered_category_ids: BTreeSet<i32>,
    /// Inclusive `(min, max)` recipe item level; `None` disables the filter.
    pub item_level_range: Option<(i32, i32)>,
}

impl Default for RecipeListFilters {
    fn default() -> Self {
        Self {
            show_learned: true,
            show_unlearned: false,
            only_makeable: false,
            only_available_for_orders: false,
            only_skill_up: false,
            only_first_craft: false,
            filtered_source_types: BTreeSet::new(),
            filtered_inventory_slots: BTreeSet::new(),
            filtered_category_ids: BTreeSet::new(),
            item_level_range: None,
        }
    }
}
