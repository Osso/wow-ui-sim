//! The known spells and the starter action bar of the player, from the class data
//! of the client. See `docs/specs/spell-usability.md`.

use super::SimState;
use crate::c_api::c_spell::{clear_ranged_auto_attack_spell, record_ranged_auto_attack_spell};
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_upgrade_eligibility::discard_location;
#[cfg(feature = "client-mists")]
use crate::c_api::mists_talents::MistsTalentInfo;
#[cfg(feature = "client-mists")]
use crate::class_spellbook;
use crate::lua_api::globals::missing_surface::traits::player_spec_id;
use crate::lua_api::globals::spellbook_data::{known_player_spells, player_knows_spell};
use crate::lua_api::state_defaults::class_outfits::{HAND_SLOTS, outfit};
use crate::lua_api::state_types::EquippedItem;
use crate::spell_auto_place::Placement;
use std::collections::HashMap;

impl SimState {
    /// Call after a change of class, race, level or specialization.
    pub fn refresh_class_kit(&mut self) {
        self.follow_player_spec();
        self.follow_starter_build();
        self.reseed_outfit();
        source::learn_class_spells(self);
        #[cfg(feature = "client-mists")]
        self.drop_spells_that_talents_replace();
        self.select_ranged_auto_attack();
        self.refresh_shapeshift_forms();
        self.reseed_action_bar();
        // The pages of the bar decide if the start stance is entered.
        self.enter_start_stance();
        self.usability_watch.mark_dirty();
    }

    /// The talents of the player's specialization, before the spells that they give.
    fn follow_player_spec(&mut self) {
        let spec_id = player_spec_id(self).filter(|&id| id != self.talents.active_spec_id);
        let Some(spec_id) = spec_id else {
            return;
        };
        if cfg!(feature = "client-wowforever") {
            self.talents.switch_camelot_class(spec_id);
        } else {
            self.talents.switch_to_spec(spec_id);
        }
    }

    /// A config with the starter build flag has the build of the player's level. Edits that are not
    /// committed stay.
    fn follow_starter_build(&mut self) {
        let config = self.talents.active_config_id;
        if self.talents.is_starter_build_active() && !self.talents.has_staged_changes(config) {
            self.talents.commit_starter_build(self.player.level);
        }
    }

    /// A trainer and `A_Admin.LearnSpell` add one spell here. It takes the slots of the spells
    /// that it replaces. Another new spell goes to empty slots; the result has these slots. Returns `None` for a spell that was added before.
    pub fn learn_spell(&mut self, spell_id: u32) -> Option<Placement> {
        // Retail also knows the spells of its class catalogue.
        let was_known = player_knows_spell(self, spell_id);
        record_ranged_auto_attack_spell(self, spell_id);
        if !self.known_spells.insert(spell_id) {
            return None;
        }
        let replaced = source::remove_replaced_by(self, spell_id);
        self.refresh_shapeshift_forms();
        self.enter_start_stance();
        replace_on_bar(&mut self.action_bars, &replaced, spell_id);
        // The seeded copy too, so that a seeded bar stays one.
        replace_on_bar(&mut self.player.seeded_action_bars, &replaced, spell_id);
        self.usability_watch.mark_dirty();
        if was_known || !replaced.is_empty() {
            return Some(Placement::default());
        }
        Some(crate::spell_auto_place::place(self, spell_id))
    }

    /// The captured character knew the spells of its slots. Call after an import of the action
    /// bars. Not `learn_spell`: that would put the spells in more slots, and a higher rank would
    /// take the slot of a lower rank.
    pub fn know_imported_bar_spells(&mut self) {
        self.imported_bar_spells = self.action_bars.values().copied().collect();
        self.refresh_shapeshift_forms();
        self.restart_stance();
        self.usability_watch.mark_dirty();
    }

    /// `A_Admin.UnlearnSpell`. Returns whether the spell was known.
    pub fn unlearn_spell(&mut self, spell_id: u32) -> bool {
        let was_known =
            self.known_spells.remove(&spell_id) | self.imported_bar_spells.remove(&spell_id);
        clear_ranged_auto_attack_spell(self, spell_id);
        self.refresh_shapeshift_forms();
        self.enter_start_stance();
        self.usability_watch.mark_dirty();
        was_known
    }

    /// The spell of a learned talent takes the place and the slots of the spell that it replaces.
    /// Returns where the client puts another new spell.
    #[cfg(feature = "client-mists")]
    pub fn learn_talent_spell(&mut self, talent: &MistsTalentInfo) -> Placement {
        let replaced = talent.replaced_spell;
        match replaced.filter(|old| self.known_spells.contains(old)) {
            Some(old) => {
                self.swap_spell(old, talent.spell_id);
                Placement::default()
            }
            None => self.learn_spell(talent.spell_id).unwrap_or_default(),
        }
    }

    /// The spell that the talent replaced comes back if the player has its level.
    #[cfg(feature = "client-mists")]
    pub fn unlearn_talent_spell(&mut self, talent: &MistsTalentInfo) {
        let kit = class_spellbook::kit_of(&class_spellbook::player_filter(self));
        match talent.replaced_spell.filter(|old| kit.contains(old)) {
            Some(old) => self.swap_spell(talent.spell_id, old),
            None => {
                self.unlearn_spell(talent.spell_id);
            }
        }
    }

    #[cfg(feature = "client-mists")]
    fn swap_spell(&mut self, old: u32, new: u32) {
        self.known_spells.remove(&old);
        self.known_spells.insert(new);
        replace_on_bar(&mut self.action_bars, &[old], new);
        replace_on_bar(&mut self.player.seeded_action_bars, &[old], new);
        self.refresh_shapeshift_forms();
        self.usability_watch.mark_dirty();
    }

    /// The class kit has these spells again after each change of the level.
    #[cfg(feature = "client-mists")]
    fn drop_spells_that_talents_replace(&mut self) {
        for talent in self.mists_talents.granted() {
            if let Some(old) = talent.replaced_spell {
                self.known_spells.remove(&old);
            }
        }
    }

    /// Another class has no talents and no glyphs yet.
    #[cfg(feature = "client-mists")]
    pub(crate) fn forget_talents_and_glyphs(&mut self) {
        for talent in std::mem::take(&mut *self.mists_talents).granted() {
            self.known_spells.remove(&talent.spell_id);
        }
        self.mists_glyphs.empty_sockets();
    }

    /// The client keeps the last added ranged attack. INFERRED: the kit adds its spells by ID.
    fn select_ranged_auto_attack(&mut self) {
        let mut known: Vec<u32> = known_player_spells(self).collect();
        known.sort_unstable();
        self.ranged_auto_attack_spell_id = 0;
        for spell_id in known {
            record_ranged_auto_attack_spell(self, spell_id);
        }
    }

    /// The seeded items follow the class and the specialization. An item that the user changed stays;
    /// with one such weapon, all weapons stay. A player without seeded items gets none.
    fn reseed_outfit(&mut self) {
        let player = &self.player;
        let old = &player.seeded_outfit;
        if old.is_empty() {
            return;
        }
        let new = outfit(player.class_index, player.active_spec_index);
        let is_seeded = |slot: &i32| match player.equipped_items.get(slot) {
            Some(worn) => {
                worn.hyperlink.is_none()
                    && worn.applied_transmog.is_none()
                    && old.get(slot) == Some(&worn.item_id)
            }
            None => !old.contains_key(slot),
        };
        let keeps_hands = !HAND_SLOTS.iter().all(is_seeded);
        let mut slots: Vec<i32> = old.keys().chain(new.keys()).copied().collect();
        slots.sort_unstable();
        slots.dedup();
        slots.retain(|slot| {
            let is_kept = keeps_hands && HAND_SLOTS.contains(slot);
            old.get(slot) != new.get(slot) && !is_kept && is_seeded(slot)
        });
        for &slot in &slots {
            self.wear_seeded_item(slot, new.get(&slot).copied());
        }
        if !slots.is_empty() {
            self.recompute_player_stats();
            self.fill_player_pools();
        }
    }

    fn wear_seeded_item(&mut self, slot: i32, item_id: Option<u32>) {
        discard_location(self, ItemSlot::Equipment(slot));
        self.equipped_item_tooltip_guids.remove(&slot);
        self.equipped_item_durability.remove(&slot);
        let player = &mut self.player;
        match item_id {
            Some(id) => {
                player.equipped_items.insert(slot, EquippedItem::new(id));
                player.seeded_outfit.insert(slot, id);
            }
            None => {
                player.equipped_items.remove(&slot);
                player.seeded_outfit.remove(&slot);
            }
        }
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

fn fill_page(bar: &mut HashMap<u32, u32>, page: u32, spells: impl Iterator<Item = u32>) {
    const SLOTS: u32 = 12;
    let first = (page - 1) * SLOTS + 1;
    bar.extend((first..first + SLOTS).zip(spells));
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
    use super::{HashMap, SimState, fill_page};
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
        let mut bar = HashMap::new();
        fill_page(&mut bar, 1, one_rank_each(&spells, |_| true));
        for page in sim.form_pages() {
            let is_wanted = |spell| belongs_on(spell, page);
            fill_page(&mut bar, page, one_rank_each(&spells, is_wanted));
        }
        bar
    }

    type Candidate = (i32, u32, &'static str);

    fn one_rank_each(
        spells: &[Candidate],
        is_wanted: impl Fn(u32) -> bool,
    ) -> impl Iterator<Item = u32> {
        let mut names = HashSet::new();
        let spells = spells.iter().filter(move |spell| is_wanted(spell.1));
        spells
            .filter(move |spell| names.insert(spell.2))
            .map(|spell| spell.1)
    }

    /// The spells that the client data puts on the page.
    #[cfg(any(feature = "client-mists", feature = "client-wowforever"))]
    use crate::spell_auto_place::has_page as belongs_on;

    /// Without page data the page of a form is a copy of the first page.
    #[cfg(not(any(feature = "client-mists", feature = "client-wowforever")))]
    fn belongs_on(_spell: u32, _page: u32) -> bool {
        true
    }
}

/// Retail and PTR know the spells of their class catalogue. The bar has those for which the player
/// wears the item.
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)))]
mod source {
    use super::{HashMap, SimState, fill_page};
    use crate::lua_api::globals::spellbook_data::starter_class_actions;
    use crate::spell_requirements::missing_worn_types;

    pub(super) fn learn_class_spells(_sim: &mut SimState) {}

    pub(super) fn remove_replaced_by(_sim: &mut SimState, _spell_id: u32) -> Vec<u32> {
        Vec::new()
    }

    pub(super) fn starter_bar(sim: &SimState) -> HashMap<u32, u32> {
        let mut bar = HashMap::new();
        let is_held = |spell: &u32| missing_worn_types(sim, *spell).is_none();
        fill_page(&mut bar, 1, starter_class_actions(sim).filter(is_held));
        // The pages that a form shows.
        for page in 7..=10 {
            let spells = starter_class_actions(sim)
                .filter(is_held)
                .filter(|&spell| crate::spell_auto_place::has_page(spell, page));
            fill_page(&mut bar, page, spells);
        }
        bar
    }
}
