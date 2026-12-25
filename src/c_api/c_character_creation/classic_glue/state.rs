//! Selection state of the Classic character screens.

use super::catalog::{self, ClassRow, RACES, RaceRow};
use super::events::GlueEvent;
use std::collections::{HashSet, VecDeque};

pub(super) const CUSTOMIZATION_OPTIONS: usize = 5;

// Knuth's MMIX linear congruential generator; choices need no stronger source.
const RANDOM_MULTIPLIER: u64 = 6_364_136_223_846_793_005;
const RANDOM_INCREMENT: u64 = 1_442_695_040_888_963_407;

#[derive(Debug)]
pub(crate) struct ClassicCreation {
    pub(super) race: u32,
    pub(super) class: u32,
    pub(super) female: bool,
    /// The Vanilla screen's self-found checkbox, sent before the create request.
    pub(super) self_found: bool,
    pub(super) choices: [u32; CUSTOMIZATION_OPTIONS],
    pub(super) preview_feature: usize,
    random_state: u64,
    pub(super) pending_events: VecDeque<GlueEvent>,
    /// GUIDs of created female characters; fixture characters are male.
    pub(crate) female_guids: HashSet<String>,
    /// GUIDs of characters created in self-found mode.
    pub(crate) self_found_guids: HashSet<String>,
    pub(crate) select_facing: f64,
}

impl Default for ClassicCreation {
    fn default() -> Self {
        Self {
            race: RACES[0].id,
            class: RACES[0].classes[0],
            female: false,
            self_found: false,
            choices: [0; CUSTOMIZATION_OPTIONS],
            preview_feature: 0,
            random_state: 0,
            pending_events: VecDeque::new(),
            female_guids: HashSet::new(),
            self_found_guids: HashSet::new(),
            select_facing: 0.0,
        }
    }
}

impl ClassicCreation {
    pub(super) fn race_row(&self) -> &'static RaceRow {
        catalog::race(self.race).expect("the selected race comes from the catalog")
    }

    pub(super) fn class_row(&self) -> &'static ClassRow {
        catalog::class(self.class).expect("the selected class comes from the catalog")
    }

    pub(super) fn reset(&mut self) {
        self.race = RACES[0].id;
        self.class = RACES[0].classes[0];
        self.female = false;
        self.self_found = false;
        self.choices = [0; CUSTOMIZATION_OPTIONS];
        self.preview_feature = 0;
    }

    /// A race change keeps the class when the new race allows it.
    pub(super) fn select_race(&mut self, id: u32) {
        let Some(race) = catalog::race(id) else {
            return;
        };
        self.race = id;
        if !race.classes.contains(&self.class) {
            self.class = race.classes[0];
        }
        self.clamp_choices();
    }

    pub(super) fn select_class(&mut self, id: u32) {
        if self.race_row().classes.contains(&id) {
            self.class = id;
            self.clamp_choices();
        }
    }

    pub(super) fn select_sex(&mut self, female: bool) {
        self.female = female;
        self.clamp_choices();
    }

    pub(super) fn option_count(&self, option: usize) -> u32 {
        self.race_row().options[usize::from(self.female)]
            .get(option)
            .map_or(0, |row| row.count(self.class))
    }

    pub(super) fn select_choice(&mut self, option: usize, choice: u32) {
        if choice < self.option_count(option) {
            self.choices[option] = choice;
        }
    }

    pub(super) fn cycle_choice(&mut self, option: usize, delta: i64) {
        let count = i64::from(self.option_count(option));
        if count > 0 {
            let choice = (i64::from(self.choices[option]) + delta).rem_euclid(count);
            self.choices[option] = choice as u32;
        }
    }

    pub(super) fn randomize_choices(&mut self) {
        for option in 0..CUSTOMIZATION_OPTIONS {
            self.choices[option] = self.random_below(self.option_count(option));
        }
    }

    pub(super) fn random_name(&mut self) -> &'static str {
        let names = self.race_row().random_names[usize::from(self.female)];
        let index = self.random_below(names.len() as u32) as usize;
        names.get(index).copied().unwrap_or_default()
    }

    /// Uniform enough index below `count`; 0 when `count` is 0.
    fn random_below(&mut self, count: u32) -> u32 {
        self.random_state = self
            .random_state
            .wrapping_mul(RANDOM_MULTIPLIER)
            .wrapping_add(RANDOM_INCREMENT);
        (((self.random_state >> 32) * u64::from(count)) >> 32) as u32
    }

    fn clamp_choices(&mut self) {
        for option in 0..CUSTOMIZATION_OPTIONS {
            let last = self.option_count(option).saturating_sub(1);
            self.choices[option] = self.choices[option].min(last);
        }
    }
}
