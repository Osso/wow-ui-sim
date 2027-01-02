//! Which customization options and choices a character can see (clean-room answer 351).

use super::catalog::{
    ChoiceRow, FormRow, Novelty, OptionRow, RequirementRow, options_of, requirement,
};
use crate::lua_api::SimState;
use crate::lua_api::globals::spellbook_data::player_knows_spell;
use std::collections::BTreeMap;

const PLAYER_REQUIREMENT: u32 = 1;
const SHOW_LOCKED: u32 = 0x40;
const SHOW_INELIGIBLE: u32 = 0x40;

/// The selected choice of each option.
pub type Selection = BTreeMap<u32, u32>;

#[derive(Clone, Copy)]
pub struct Character {
    pub race: i64,
    pub sex: i64,
    pub class: i64,
    /// The form that the barber shows. `None` is the model of the race.
    pub model: Option<u32>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Listing {
    Open,
    Ineligible,
    Locked(&'static str),
}

pub struct Rules<'a> {
    pub sim: &'a SimState,
    pub character: Character,
    pub selection: &'a Selection,
}

impl Rules<'_> {
    pub(super) fn shows_option(&self, option: &OptionRow) -> bool {
        self.passes(option.req)
    }

    /// `None` hides the choice.
    pub(super) fn listing(
        &self,
        option: &OptionRow,
        choice: &'static ChoiceRow,
    ) -> Option<Listing> {
        let Some(row) = requirement(choice.req) else {
            return Some(Listing::Open);
        };
        let admitted = self.admits(row);
        if admitted && self.has_required_choices(row) {
            Some(Listing::Open)
        } else if choice.flags & SHOW_LOCKED != 0 {
            Some(Listing::Locked(&row.source))
        } else if option.flags & SHOW_INELIGIBLE != 0 && admitted {
            Some(Listing::Ineligible)
        } else {
            None
        }
    }

    /// Requirement 0 and an ID without a row have no condition.
    pub(super) fn passes(&self, id: u32) -> bool {
        requirement(id).is_none_or(|row| self.admits(row) && self.has_required_choices(row))
    }

    /// INFERRED: the spell and the level are the whole `PlayerCondition` of the form.
    pub fn offers_form(&self, form: &FormRow) -> bool {
        self.passes(form.req)
            && (form.spell == 0 || player_knows_spell(self.sim, form.spell))
            && self.sim.player.level >= form.level
    }

    pub fn valid_choices<'b>(
        &'b self,
        option: &'b OptionRow,
    ) -> impl Iterator<Item = &'b ChoiceRow> {
        let choices = option.choices.iter();
        choices.filter(move |choice| self.shows_option(option) && self.passes(choice.req))
    }

    /// Whether the choice is valid, or becomes valid with other choices of its blocking options.
    pub fn can_select(&self, option: &OptionRow, choice: &ChoiceRow) -> bool {
        if !self.shows_option(option) || self.passes(choice.req) {
            return self.shows_option(option);
        }
        let blocking = self.blocking_options(option, choice);
        !blocking.is_empty() && blocking.iter().all(|(_, choices)| !choices.is_empty())
    }

    /// The other options that alone block this choice, each with the choices that unblock it.
    /// Only an option that shows ineligible choices has them.
    pub fn blocking_options(&self, option: &OptionRow, choice: &ChoiceRow) -> Vec<(u32, Vec<u32>)> {
        let row = requirement(choice.req)
            .filter(|row| option.flags & SHOW_INELIGIBLE != 0 && self.admits(row));
        let required = row.map_or(&[][..], |row| row.choices.as_slice());
        let blocking = required
            .iter()
            .filter(|(id, choices)| !self.selects_one_of(*id, choices));
        let options = options_of(self.character);
        blocking
            .map(|(id, choices)| {
                let parent = options.iter().find(|option| option.id == *id);
                let valid = parent
                    .into_iter()
                    .flat_map(|parent| self.valid_choices(parent));
                let ids = valid.map(|choice| choice.id);
                (*id, ids.filter(|id| choices.contains(id)).collect())
            })
            .collect()
    }

    /// All conditions but the other choices of the character.
    fn admits(&self, row: &RequirementRow) -> bool {
        row.kind & PLAYER_REQUIREMENT != 0
            && self.archive_matches(row)
            && self.class_matches(row)
            && self.race_matches(row)
            && unlocked(self.sim, row)
    }

    fn archive_matches(&self, row: &RequirementRow) -> bool {
        let value = self.sim.cvars.get("overrideArchive");
        let archive: i32 = value.and_then(|text| text.parse().ok()).unwrap_or(0);
        row.archive.is_none_or(|wanted| wanted == archive)
    }

    fn class_matches(&self, row: &RequirementRow) -> bool {
        let class = self.character.class;
        row.classes == 0 || class <= 0 || row.classes >> (class - 1) & 1 != 0
    }

    fn race_matches(&self, row: &RequirementRow) -> bool {
        row.races.is_empty() || row.races.contains(&self.character.race)
    }

    /// Each option of the requirement needs one of its named choices.
    fn has_required_choices(&self, row: &RequirementRow) -> bool {
        let mut required = row.choices.iter();
        required.all(|(option, choices)| self.selects_one_of(*option, choices))
    }

    fn selects_one_of(&self, option: u32, choices: &[u32]) -> bool {
        let selected = self.selection.get(&option);
        selected.is_some_and(|selected| choices.contains(selected))
    }
}

pub fn is_new(sim: &SimState, choice: &ChoiceRow) -> bool {
    let novel = match choice.new {
        None => false,
        Some(Novelty::Patch) => true,
        Some(Novelty::Unlock) => requirement(choice.req).is_some_and(|row| unlocked(sim, row)),
    };
    novel && !sim.barber_shop.seen_choices.contains(&(choice.id as i32))
}

fn unlocked(sim: &SimState, row: &RequirementRow) -> bool {
    let achievements = &sim.world.earned_achievements;
    let quests = &sim.quest_log_entries.completed_quest_ids;
    (row.achievement == 0 || achievements.contains(&row.achievement))
        && (row.quest == 0 || quests.contains(&row.quest))
        && (row.appearance == 0 || has_collected(sim, row.appearance))
}

fn has_collected(sim: &SimState, source: i32) -> bool {
    let mut appearances = sim.world.transmog_appearances.iter();
    appearances.any(|row| row.source_id == source && row.is_collected)
}
