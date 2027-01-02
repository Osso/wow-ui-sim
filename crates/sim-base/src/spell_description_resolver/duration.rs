//! `$d` and the ticks of `$o`: the duration of a spell with the talents, the auras and the haste of the player. VERIFIED on Retail and
//! Forever, INFERRED on PTR (clean room answers 713, B and 718, C). The other clients have no rows for it.

use super::{Reader, Talents, has_aura};
use crate::combat_ratings::Rating;
use crate::spell_amounts::{AmountKey, TimeModifiers, changing_period, duration, duration_changes};

impl Reader<'_> {
    /// In seconds. 0 or less for a spell without an end, none for a spell without a row.
    pub fn duration(&self, spell_id: u32) -> Option<f64> {
        self.changed_duration(spell_id, true)
    }

    /// The number of ticks of an effect, with its fraction. None if the player does not change it.
    /// VERIFIED (answer 718, C): without the modifiers of the player, haste does not count, but the changes of the
    /// period do. INFERRED: the haste of the period is also off then, and the period is whole milliseconds.
    pub(super) fn changed_ticks(&self, key: AmountKey) -> Option<f32> {
        let AmountKey::Effect(spell_id, _) = key else {
            return None;
        };
        let period = changing_period(key)?;
        let duration = self.changed_duration(spell_id, self.has_modifiers)? * 1000.0;
        let mut every = self.modified(period.milliseconds, &period.modifiers);
        if period.has_haste && self.has_modifiers {
            every = self.hasted(every);
        }
        if duration <= 0.0 || every <= 0.0 {
            return Some(0.0);
        }
        Some(duration as f32 / every + f32::from(u8::from(period.is_longer)))
    }

    fn changed_duration(&self, spell_id: u32, can_have_haste: bool) -> Option<f64> {
        let seconds = duration(spell_id)?;
        let changes = duration_changes(spell_id)?;
        let mut milliseconds = (seconds * 1000.0).round() as f32;
        if milliseconds <= 0.0 {
            return Some(seconds);
        }
        // `has_modifiers` is false for an aura of another unit.
        if self.has_modifiers || changes.is_foreign {
            milliseconds = self.modified(milliseconds, &changes.modifiers);
        }
        if changes.has_haste && can_have_haste {
            milliseconds = self.hasted(milliseconds);
        }
        Some(f64::from(milliseconds) / 1000.0)
    }

    fn hasted(&self, milliseconds: f32) -> f32 {
        let factor = 1.0 / (1.0 + self.player.rating_percent(Rating::Haste) / 100.0);
        (milliseconds * factor as f32).round_ties_even()
    }

    fn modified(&self, milliseconds: f32, changes: &TimeModifiers) -> f32 {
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
