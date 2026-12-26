//! The known spells and the starter action bar of the player, from the class data
//! of the client. See `docs/specs/spell-usability.md`.

use super::SimState;
use crate::lua_api::globals::spellbook_data::player_knows_spell;
use std::collections::HashMap;

impl SimState {
    /// Call after a change of class, race, level or specialization.
    pub fn refresh_class_kit(&mut self) {
        source::learn_class_spells(self);
        self.refresh_shapeshift_forms();
        self.reseed_action_bar();
        self.usability_watch.mark_dirty();
    }

    /// A trainer and `A_Admin.LearnSpell` add one spell here. It takes the slots of the spells
    /// that it replaces. Mists and Retail put another new spell in empty slots and get these
    /// slots back. Returns `None` for a spell that was added before.
    pub(crate) fn learn_spell(&mut self, spell_id: u32) -> Option<Vec<u32>> {
        // Retail also knows the spells of its class catalogue.
        let was_known = player_knows_spell(self, spell_id);
        if !self.known_spells.insert(spell_id) {
            return None;
        }
        let replaced = source::remove_replaced_by(self, spell_id);
        self.refresh_shapeshift_forms();
        replace_on_bar(&mut self.action_bars, &replaced, spell_id);
        // The seeded copy too, so that a seeded bar stays one.
        replace_on_bar(&mut self.player.seeded_action_bars, &replaced, spell_id);
        self.usability_watch.mark_dirty();
        if was_known || !replaced.is_empty() {
            return Some(Vec::new());
        }
        Some(crate::spell_auto_place::place(self, spell_id))
    }

    /// `A_Admin.UnlearnSpell`. Returns whether the spell was known.
    pub(crate) fn unlearn_spell(&mut self, spell_id: u32) -> bool {
        let was_known = self.known_spells.remove(&spell_id);
        self.refresh_shapeshift_forms();
        self.usability_watch.mark_dirty();
        was_known
    }

    /// A bar that differs from the last seeded bar is the user's and stays.
    fn reseed_action_bar(&mut self) {
        if self.action_bars != self.player.seeded_action_bars {
            return;
        }
        self.action_bars = source::starter_bar(self);
        self.player.seeded_action_bars.clone_from(&self.action_bars);
    }
}

fn replace_on_bar(bar: &mut HashMap<u32, u32>, replaced: &[u32], new_spell: u32) {
    for spell in bar.values_mut().filter(|spell| replaced.contains(spell)) {
        *spell = new_spell;
    }
}

fn numbered(spells: impl Iterator<Item = u32>) -> HashMap<u32, u32> {
    // The main action bar has twelve slots.
    (1..).zip(spells.take(12)).collect()
}

/// Classic and Forever: the class spells of the level are learned. The bar holds the
/// first learned active spells, one rank for each name. The Forever paladin has an
/// authored bar.
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
mod source {
    use super::{HashMap, SimState, numbered};
    use crate::class_spellbook as class_data;
    use std::collections::HashSet;

    pub(super) use class_data::{learn_class_spells, remove_replaced_by};

    pub(super) fn starter_bar(sim: &SimState) -> HashMap<u32, u32> {
        #[cfg(feature = "client-wowforever")]
        if sim.player.class_index == 2 {
            let mut bar = crate::lua_api::game_data::default_action_bars();
            bar.retain(|_, spell| sim.known_spells.contains(spell));
            return bar;
        }
        let mut spells = class_data::bar_candidates(sim);
        spells.sort_unstable();
        let mut names = HashSet::new();
        spells.retain(|&(_, _, name)| names.insert(name));
        numbered(spells.into_iter().map(|(_, spell, _)| spell))
    }
}

/// Retail and PTR know the spells of their class catalogue.
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)))]
mod source {
    use super::{HashMap, SimState};
    use crate::lua_api::game_data::default_action_bars;

    pub(super) fn learn_class_spells(_sim: &mut SimState) {}

    pub(super) fn remove_replaced_by(_sim: &mut SimState, _spell_id: u32) -> Vec<u32> {
        Vec::new()
    }

    pub(super) fn starter_bar(sim: &SimState) -> HashMap<u32, u32> {
        #[cfg(feature = "retail-12-1-5")]
        if sim.player.class_index != 2 {
            use crate::lua_api::globals::spellbook_data::starter_class_actions;
            return super::numbered(starter_class_actions(sim));
        }
        let _ = sim;
        default_action_bars()
    }
}
