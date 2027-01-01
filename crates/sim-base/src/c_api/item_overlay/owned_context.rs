//! INFERRED: scenario-supplied owned item and pending spell eligibility.
use std::collections::HashSet;

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnedItemContext {
    pub can_scrap: bool,
    pub can_view_powers: bool,
    pub corrupted: bool,
    pub corruption_related: bool,
    pub corruption_resistant: bool,
    pub conversion_output_icon: Option<u32>,
    pub target_spell_id: Option<i32>,
    pub matches_bonus_tree: bool,
    pub matches_enchanting: bool,
    pub matches_track_jump: bool,
    #[serde(skip)]
    pub item_condition_spells: HashSet<i32>,
}

impl OwnedItemContext {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub fn set_spell_item_condition(&mut self, spell_id: i32, matches: bool) {
        if matches {
            self.item_condition_spells.insert(spell_id);
        } else {
            self.item_condition_spells.remove(&spell_id);
        }
    }

    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    pub fn matches_spell_item_condition(&self, spell_id: i32) -> bool {
        self.item_condition_spells.contains(&spell_id)
    }
}
