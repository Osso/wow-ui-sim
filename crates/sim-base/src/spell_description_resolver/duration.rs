//! `$d`: the duration of a spell with the talents, the auras and the haste of the player. VERIFIED on Retail and
//! Forever, INFERRED on PTR (clean room answer 713, B). The other clients have no rows for it.

use super::{Reader, Talents, has_aura};
use crate::combat_ratings::Rating;
use crate::spell_amounts::{AmountKey, DurationChanges, duration, duration_changes};

impl Reader<'_> {
    /// In seconds. 0 or less for a spell without an end, none for a spell without a row.
    pub fn duration(&self, spell_id: u32) -> Option<f64> {
        let seconds = duration(spell_id)?;
        let changes = duration_changes(spell_id)?;
        let mut milliseconds = (seconds * 1000.0).round() as f32;
        if milliseconds <= 0.0 {
            return Some(seconds);
        }
        // `has_modifiers` is false for an aura of another unit.
        if self.has_modifiers || changes.is_foreign {
            milliseconds = self.modified(milliseconds, &changes);
        }
        if changes.has_haste {
            let factor = 1.0 / (1.0 + self.player.rating_percent(Rating::Haste) / 100.0);
            milliseconds = (milliseconds * factor as f32).round_ties_even();
        }
        Some(f64::from(milliseconds) / 1000.0)
    }

    fn modified(&self, milliseconds: f32, changes: &DurationChanges) -> f32 {
        let flat: f32 = changes.flat().map(|key| self.change_of_player(key)).sum();
        let percent: f32 = changes
            .percent()
            .map(|key| 1.0 + self.change_of_player(key) / 100.0)
            .product();
        ((milliseconds + flat) * percent).round_ties_even()
    }

    /// The amount of an effect of a learned talent or of an aura of the player, 0 without it.
    fn change_of_player(&self, key: AmountKey) -> f32 {
        let AmountKey::Effect(spell_id, _) = key else {
            return 0.0;
        };
        if !has_aura(self.sim, spell_id) {
            return 0.0;
        }
        let reader = Reader {
            talents: Talents::Learned,
            ..*self
        };
        reader
            .amount(key, 's')
            .map_or(0.0, |(low, high)| (low + high) / 2.0)
    }
}
