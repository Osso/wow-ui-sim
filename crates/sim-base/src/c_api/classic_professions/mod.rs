pub mod trainer;
use crate::c_api::item_count::is_carried_container;
pub use crate::c_api::profession_catalog as catalog;
use crate::lua_api::state::SimState;
use catalog::Recipe;
use std::collections::BTreeSet;
pub const ENCHANTING: u32 = 333;

/// The entries of a filter menu that are on, one bit each. Entry one is the first bit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntryMask(u32);

impl Default for EntryMask {
    fn default() -> Self {
        Self::ALL
    }
}

impl EntryMask {
    pub const ALL: Self = Self(u32::MAX);

    /// The mask after a filter setter. VERIFIED on Mists (clean room request 635): index zero shows
    /// all, and an entry that goes off keeps the others, also with `exclusive`.
    pub fn with(self, index: usize, on: bool, exclusive: bool) -> Self {
        let Some(position) = index.checked_sub(1) else {
            return Self::ALL;
        };
        let bit = 1u32.checked_shl(position as u32).unwrap_or(0);
        Self(match (on, exclusive) {
            (false, _) => self.0 & !bit,
            (true, true) => bit,
            (true, false) => self.0 | bit,
        })
    }

    pub fn is_all(self) -> bool {
        self == Self::ALL
    }

    /// Whether a filter chose the entry. Index zero is the entry for all, which is alone.
    pub fn is_chosen(self, index: usize) -> bool {
        match index.checked_sub(1) {
            None => self.is_all(),
            Some(position) => {
                !self.is_all() && self.0.checked_shr(position as u32).unwrap_or(0) & 1 == 1
            }
        }
    }
}

/// Selection, collapsed headers and filters of one profession window.
#[derive(Debug, Default)]
pub struct Window {
    pub selected: Option<u32>,
    pub collapsed: BTreeSet<String>,
    /// Of the subclass names.
    pub subclasses: EntryMask,
    /// The index of the last subclass filter call; a new one is a change of the window.
    pub subclass_index: usize,
    /// Of the inventory slot names.
    pub slots: EntryMask,
    pub name_filter: String,
    /// Lowest and highest item level; zero is no bound.
    pub levels: (u32, u32),
    pub makeable_only: bool,
    /// Hide the recipes that no longer raise the skill.
    pub skill_ups_only: bool,
}

/// The recipe whose cast runs. It is over when `cast_id` is not the cast of the player any more.
#[derive(Clone, Copy, Debug)]
pub struct Making {
    pub cast_id: u32,
    pub recipe: &'static Recipe,
    /// Casts that follow the running one.
    pub repeats: u32,
    /// The update event of the window that asked for it.
    pub window_event: &'static str,
}

#[derive(Debug, Default)]
pub struct ClassicProfessionState {
    /// Profession of the trade skill window; kept after the window closes.
    pub trade_line: Option<u32>,
    pub trade: Window,
    /// Profession of the craft window (Vanilla and TBC enchanting).
    pub craft_line: Option<u32>,
    pub craft: Window,
    pub making: Option<Making>,
    /// Recipes that a trainer taught.
    pub learned: BTreeSet<u32>,
    pub trainer: trainer::TrainerWindow,
    #[cfg(not(feature = "client-wrath"))]
    pub trainer_filters: trainer::ShownTypes,
}

impl ClassicProfessionState {
    pub fn knows(&self, recipe: &Recipe) -> bool {
        !recipe.from_trainer || self.learned.contains(&recipe.spell)
    }

    pub fn known_recipes(&self, skill_line: u32) -> impl Iterator<Item = &'static Recipe> {
        catalog::recipes(skill_line).filter(|recipe| self.knows(recipe))
    }
}

pub fn item_count(sim: &SimState, item_id: u32) -> u32 {
    sim.bag_items
        .iter()
        .filter(|((bag, _), slot)| slot.item_id == item_id && is_carried_container(*bag))
        .map(|(_, slot)| slot.stack_count.max(0) as u32)
        .sum()
}
