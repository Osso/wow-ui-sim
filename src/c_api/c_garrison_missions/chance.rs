//! The success chance of a mission, and what the followers change on it.
//!
//! VERIFIED (answer 523-B): `P = B + (100 - B) * S * 0.01 + A` with a cap of 100 or 200, and the
//! bias. INFERRED from the rows: the weights in S and the effects in A.

use super::party::Party;
use crate::c_api::c_garrison_followers::abilities::{COUNTER, effects_of};
use crate::c_api::c_garrison_followers::model::{FollowerRow, OwnedFollower};
use sim_data::garrison_followers::AbilityEffect;
use sim_data::garrison_missions::Mechanic;
use std::collections::BTreeMap;

const SUCCESS: u32 = 2;
const EXPERIENCE: u32 = 4;
const CURRENCY: u32 = 8;
const DURATION: u32 = 17;
const MENTOR: u32 = 18;
const SUCCESS_AGAINST_MECHANIC: u32 = 23;
pub(super) const TROOPS_DIE: u32 = 27;
const BONUS_LOOT: u32 = 29;
pub(super) const TROOPS_RECOVER: u32 = 35;
const COST: u32 = 39;
const WHOLE_PARTY: u32 = 2;
/// What a follower of the right level adds.
const FOLLOWER_WEIGHT: f64 = 100.0;
const DEFAULT_ITEM_LEVEL: u32 = 600;
/// Follower type: the chance can go to 200 percent and a mission starts above the soft cap.
pub(super) const ABOVE_CAPS: u32 = 1 << 1;

/// The parts of the bias before the limit.
pub(super) struct Bias {
    pub level: f64,
    pub item_level: f64,
}

impl Bias {
    pub fn value(&self) -> f64 {
        (self.level + self.item_level).clamp(-1.0, 1.0)
    }

    pub fn reason(&self) -> u32 {
        u32::from(self.item_level < 0.0) + 2 * u32::from(self.level < 0.0)
    }
}

pub(super) struct Outcome {
    pub chance: u32,
    pub seconds: i64,
    pub cost: u32,
    pub xp_bonus: u32,
    pub currency_multipliers: BTreeMap<u32, f64>,
    /// Followers with an ability that changes the mission as a whole.
    pub buffs: Vec<(u64, u32)>,
    /// What the followers and the threats without a counter do to the mission.
    pub effects: Vec<&'static AbilityEffect>,
}

impl Outcome {
    pub fn has(&self, action: u32) -> bool {
        self.effects.iter().any(|effect| effect.action == action)
    }

    pub fn loses_bonus_loot(&self) -> bool {
        let mut effects = self.effects.iter();
        effects.any(|effect| effect.action == BONUS_LOOT && effect.value < 0.0)
    }

    pub fn lowers_chance(&self) -> bool {
        self.effects
            .iter()
            .any(|effect| chance_factor(effect) < 1.0)
    }
}

impl Party {
    /// The level and the item level that a mentor gives to the others; 0 without a mentor.
    pub fn mentor_levels(&self) -> (u32, u32) {
        let own = self.followers.iter().map(|(_, own)| own);
        let mentors = own.filter(|own| {
            let mut effects = own.abilities.iter().flat_map(|id| effects_of(*id));
            effects.any(|effect| effect.action == MENTOR)
        });
        mentors.fold((0, 0), |(level, item_level), own| {
            (level.max(own.level), item_level.max(own.item_level()))
        })
    }

    pub fn bias(&self, of: FollowerRow, follower: &OwnedFollower) -> Bias {
        let (level_floor, item_level_floor) = self.mentor_levels();
        let scale = |divisor: u32| f64::from(divisor.max(1));
        let above = |own: u32, wanted: u32| f64::from(own) - f64::from(wanted);
        let level = above(follower.level.max(level_floor), self.level())
            / scale(self.follower_type.level_bias);
        let at_cap = of.is_max_level(follower.level) || of.is_max_level(self.level());
        let wanted = match self.row.item_level {
            0 => DEFAULT_ITEM_LEVEL,
            item_level => item_level,
        };
        let item_level = if at_cap {
            above(follower.item_level().max(item_level_floor), wanted)
                / scale(self.follower_type.item_level_bias)
        } else {
            0.0
        };
        Bias { level, item_level }
    }

    pub fn outcome(&self) -> Outcome {
        let of_followers: Vec<_> = self.follower_effects().collect();
        let of_threats = self.threat_effects().filter(|effect| self.applies(effect));
        let effects = of_followers.iter().map(|(_, effect)| *effect);
        let effects: Vec<_> = effects.chain(of_threats).collect();
        let party_xp = effects
            .iter()
            .filter(|effect| effect.target_type == WHOLE_PARTY);
        let xp_factor = factor(party_xp, EXPERIENCE);
        Outcome {
            chance: self.chance(&effects),
            seconds: scaled(self.row.duration_seconds, factor(&effects, DURATION)),
            cost: scaled(self.row.cost, factor(&effects, COST)) as u32,
            xp_bonus: (self.mission.xp * (xp_factor - 1.0)).round() as u32,
            currency_multipliers: self.currency_multipliers(&effects),
            buffs: of_followers
                .iter()
                .map(|(follower, effect)| (follower.db_id, effect.ability_id))
                .collect(),
            effects,
        }
    }

    /// INFERRED: a threat without a counter has the effects of its ability, such as "Lethal".
    fn threat_effects(&self) -> impl Iterator<Item = &'static AbilityEffect> {
        let open = self
            .mechanics()
            .filter(|mechanic| !self.is_countered(mechanic));
        open.flat_map(|mechanic| effects_of(mechanic.ability_id))
    }

    pub fn is_countered(&self, mechanic: &Mechanic) -> bool {
        self.counter_weight(mechanic.mechanic_type) > 0.0
    }

    /// The effects other than counters that apply to this mission.
    fn follower_effects(&self) -> impl Iterator<Item = (&OwnedFollower, &'static AbilityEffect)> {
        self.followers.iter().flat_map(move |(_, follower)| {
            let abilities = follower.abilities.iter();
            let effects = abilities.flat_map(|id| effects_of(*id));
            effects
                .filter(|effect| self.applies(effect))
                .map(move |effect| (follower, effect))
        })
    }

    pub fn applies(&self, effect: &AbilityEffect) -> bool {
        match effect.action {
            SUCCESS | EXPERIENCE | DURATION | TROOPS_DIE | BONUS_LOOT | TROOPS_RECOVER => true,
            COST => effect.record_id == self.row.cost_currency,
            CURRENCY => self.changed_currency(effect).is_some(),
            SUCCESS_AGAINST_MECHANIC => self.has_mechanic(effect.mechanic_id),
            _ => false,
        }
    }

    /// INFERRED: an effect without a currency changes the one that the missions of the garrison
    /// cost, as its description says.
    fn changed_currency(&self, effect: &AbilityEffect) -> Option<u32> {
        let currency = match effect.record_id {
            0 => self.row.cost_currency,
            id => id,
        };
        let mut rewards = self.mission.rewards.iter();
        rewards
            .any(|reward| reward.currency_id == Some(currency))
            .then_some(currency)
    }

    fn currency_multipliers(&self, active: &[&AbilityEffect]) -> BTreeMap<u32, f64> {
        let mut multipliers = BTreeMap::new();
        for effect in active.iter().filter(|effect| effect.action == CURRENCY) {
            if let Some(currency) = self.changed_currency(effect) {
                *multipliers.entry(currency).or_insert(1.0) *= effect.value;
            }
        }
        multipliers
    }

    fn chance(&self, active: &[&AbilityEffect]) -> u32 {
        let base = f64::from(self.row.base_chance);
        let flat: f64 = active.iter().map(|effect| flat_chance(effect)).sum();
        let factor: f64 = active.iter().map(|effect| chance_factor(effect)).product();
        let share = self.contribution_share(active);
        let chance = (base + (100.0 - base) * share + flat) * factor;
        let cap = if self.follower_type.flags & ABOVE_CAPS != 0 {
            200.0
        } else {
            100.0
        };
        chance.round().clamp(0.0, cap) as u32
    }

    /// S as a part of one: what the followers bring of all that the mission wants.
    fn contribution_share(&self, active: &[&AbilityEffect]) -> f64 {
        let factors: f64 = self.mechanics().map(|mechanic| mechanic.factor).sum();
        let wanted = factors + FOLLOWER_WEIGHT * f64::from(self.max_followers());
        let followers = self.followers.iter();
        let from_levels: f64 = followers
            .map(|(of, own)| FOLLOWER_WEIGHT * (1.0 + self.bias(*of, own).value().min(0.0)))
            .sum();
        let from_counters: f64 = self
            .mechanics()
            .map(|mechanic| {
                self.counter_weight(mechanic.mechanic_type)
                    .min(mechanic.factor)
            })
            .sum();
        let from_traits: f64 = active
            .iter()
            .filter(|effect| effect.action == SUCCESS && effect.value == 0.0)
            .map(|effect| effect.base_weight)
            .sum();
        ((from_levels + from_counters + from_traits) / wanted.max(1.0)).min(1.0)
    }

    pub fn counter_weight(&self, mechanic_type: u32) -> f64 {
        let followers = self.followers.iter();
        let weights = followers.flat_map(|(of, own)| {
            let bias = self.bias(*of, own).value();
            let effects = own.abilities.iter().flat_map(|id| effects_of(*id));
            effects
                .filter(move |effect| counters_mechanic(effect, mechanic_type))
                .map(move |effect| weight_at(effect, bias))
        });
        weights.sum()
    }
}

pub(super) fn counters_mechanic(effect: &AbilityEffect, mechanic_type: u32) -> bool {
    effect.action == COUNTER && effect.mechanic_id == mechanic_type
}

pub(super) fn weight_at(effect: &AbilityEffect, bias: f64) -> f64 {
    if bias < 0.0 {
        effect.base_weight * (1.0 + bias)
    } else {
        effect.base_weight + (effect.max_weight - effect.base_weight) * bias
    }
}

/// The product of the effects with this action. A value of zero changes nothing.
fn factor<'a>(effects: impl IntoIterator<Item = &'a &'static AbilityEffect>, action: u32) -> f64 {
    let of_action = effects.into_iter().filter(|effect| effect.action == action);
    let values = of_action.map(|effect| effect.value);
    values.filter(|value| *value > 0.0).product()
}

fn scaled(value: u32, factor: f64) -> i64 {
    (f64::from(value) * factor).round() as i64
}

/// Percent points that a success effect adds.
fn flat_chance(effect: &AbilityEffect) -> f64 {
    match effect.action {
        SUCCESS | SUCCESS_AGAINST_MECHANIC if effect.value >= 1.0 => effect.value,
        _ => 0.0,
    }
}

/// A success effect with a value below one lowers the chance by that factor.
fn chance_factor(effect: &AbilityEffect) -> f64 {
    let lowers = effect.action == SUCCESS && effect.value > 0.0 && effect.value < 1.0;
    if lowers { effect.value } else { 1.0 }
}
