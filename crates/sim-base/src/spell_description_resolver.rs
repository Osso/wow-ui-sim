//! Resolve Blizzard spell-description tokens into simulator tooltip text.

use crate::lua_api::globals::missing_surface::traits::learned_talent;
use crate::lua_api::state::SimState;
use crate::spell_amounts::talent_points::{Change, change};
use crate::spell_amounts::{AmountKey, ItemKind, Levels, Power, amount};
use std::cell::RefCell;
use std::ops::Deref;
use unread_tokens::Failures;

pub mod amount_text;
pub(crate) mod aura_points;
pub mod conditions;
pub(crate) use conditions::has_aura;
mod duration;
pub mod level_amounts;
pub mod text_values;
pub mod unread_tokens;

/// The state that a text is read for.
#[derive(Clone, Copy)]
pub struct Reader<'a> {
    pub sim: &'a SimState,
    /// The item that shows the text.
    pub item: Option<(u32, ItemKind)>,
    /// The ID of the item that selects the enchant of a recipe.
    pub enchant_item: Option<u32>,
    /// Whether the spell power and the attack power of the player are in the amounts.
    pub has_modifiers: bool,
    /// The spell power of the pet, for the text of a spell of the pet.
    pub pet_power: Option<f64>,
    /// The aura whose text is read.
    pub aura: Option<ShownAura<'a>>,
    /// The amount of effect 1 of the buff that is shown: the capability of a mount. INFERRED: a text of
    /// `$@spellaura` has it too, because the flying mounts of Retail take their text from a spell without an aura.
    pub mount_capability: Option<f64>,
    /// The spell of the text.
    pub text_spell: u32,
    pub talents: Talents,
    /// The number of texts around this one, and the rank that the last of them gives.
    pub depth: u32,
    pub rank: u32,
    /// Where a tooltip collects the spells of `$@spelltooltip`.
    pub added_tooltips: Option<&'a RefCell<Vec<u32>>>,
    /// Where a text reports its tokens without a value.
    pub failures: Option<&'a Failures>,
}

/// A rank of the definition of a talent.
#[derive(Clone, Copy, PartialEq)]
pub struct TalentRank {
    pub definition: u32,
    pub rank: u32,
}

/// The talents that change the amounts of a text.
#[derive(Clone, Copy)]
pub enum Talents {
    None,
    /// The talent whose text is read. It stays in the texts that its text contains.
    Shown(TalentRank),
    /// Those that the player has learned.
    Learned,
}

/// An aura on a unit.
#[derive(Clone, Copy)]
pub struct ShownAura<'a> {
    pub spell_id: u32,
    /// The unit token of the caster and its name.
    pub caster: &'a str,
    pub caster_name: &'a str,
    /// The amounts of the server for `$w`.
    pub points: Option<&'a [f64]>,
}

impl Deref for Reader<'_> {
    type Target = SimState;

    fn deref(&self) -> &SimState {
        self.sim
    }
}

impl<'a> Reader<'a> {
    pub fn new(sim: &'a SimState) -> Self {
        Self {
            sim,
            item: None,
            enchant_item: None,
            has_modifiers: true,
            pet_power: None,
            aura: None,
            mount_capability: None,
            text_spell: 0,
            talents: Talents::None,
            depth: 0,
            rank: 1,
            added_tooltips: None,
            failures: None,
        }
    }

    /// The speed behind `$j1g`, `$j1f` or `$j1s`. VERIFIED (answer 498): a text without a live buff has none.
    pub fn mount_speed(&self, letter: char) -> i32 {
        let capability = self.mount_capability.unwrap_or_default();
        crate::mount_capabilities::speed(capability as u32, letter)
    }

    pub fn amount(&self, key: AmountKey, letter: char) -> Option<(f32, f32)> {
        let levels = Levels {
            player: self.player.level as u32,
            item: self.item,
        };
        let power = Power {
            player: &self.sim.player,
            has_modifiers: self.has_modifiers,
            pet: self.pet_power,
        };
        let change = self.talent_change(key);
        if matches!(letter, 'o' | 'O')
            && let Some(ticks) = self.changed_ticks(key)
        {
            let (low, high) = amount(key, 's', levels, power, change)?;
            return Some((low * ticks, high * ticks));
        }
        amount(key, letter, levels, power, change)
    }

    /// The amount of an aura that the server of the simulator sends: the calculated one, not cut (a decision of this
    /// project). VERIFIED (answer 440, c): a talent does not change `$w`.
    pub fn sent_amount(&self, spell_id: u32, index: u32) -> Option<f64> {
        let reader = Reader {
            talents: Talents::None,
            ..*self
        };
        let (low, high) = reader.amount(AmountKey::Effect(spell_id, index), 's')?;
        Some(f64::from((low + high) / 2.0))
    }

    /// VERIFIED (answer 440, c and d): a shown talent changes only the effects of the spell of the text. For a text that
    /// this one contains, that is the other spell, with the same definition. A learned talent changes the effects of its
    /// own spell in each text.
    fn talent_change(&self, key: AmountKey) -> Option<Change> {
        let AmountKey::Effect(spell, effect) = key else {
            return None;
        };
        let talent = match self.talents {
            Talents::None => None,
            Talents::Shown(talent) => (spell == self.text_spell).then_some(talent),
            Talents::Learned => learned_talent(self.sim, spell),
        }?;
        change(talent.definition, effect, talent.rank)
    }
}
