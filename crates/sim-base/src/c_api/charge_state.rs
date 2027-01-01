use crate::lua_api::SimState;
use crate::spell_recovery::{ChargeRecovery, charge_category_spells, charge_recovery};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpellChargeState {
    pub current_charges: u32,
    pub max_charges: u32,
    pub recharge_start: f64,
    pub recharge_duration: f64,
    pub charge_mod_rate: f64,
}

impl SpellChargeState {
    /// The values of an action whose spell has no charge category. VERIFIED on Retail, Mists and
    /// Forever (clean room answer 158, item 2).
    pub const NONE: Self = Self {
        current_charges: 0,
        max_charges: 0,
        recharge_start: 0.0,
        recharge_duration: 0.0,
        charge_mod_rate: 1.0,
    };

    /// With all charges, the start is 0 and the duration is that of one recovery. VERIFIED on
    /// Retail and Mists (clean room answer 156, item 3).
    fn full(row: ChargeRecovery) -> Self {
        Self {
            current_charges: row.max_charges,
            max_charges: row.max_charges,
            recharge_start: 0.0,
            recharge_duration: row.seconds,
            charge_mod_rate: 1.0,
        }
    }

    /// The real time of one recovery, if one runs. `recharge_duration` is real time already:
    /// the rate does not scale it (answer 222 B). A rate of 0 runs; negative rates do not.
    fn running_seconds(&self) -> Option<f64> {
        let is_running = self.current_charges < self.max_charges
            && self.recharge_start > 0.0
            && self.recharge_duration > 0.0
            && self.charge_mod_rate >= 0.0;
        is_running.then_some(self.recharge_duration)
    }

    /// The state after the recoveries that ended until `now`. They run one after the other.
    pub fn at(self, now: f64) -> Self {
        /// A recovery that ends now is over, also after rounding.
        const ROUNDING_SECONDS: f64 = 1e-6;

        let Some(seconds) = self.running_seconds() else {
            return self;
        };
        let recovered = ((now - self.recharge_start + ROUNDING_SECONDS) / seconds).floor();
        if recovered < 1.0 {
            return self;
        }
        if recovered >= f64::from(self.max_charges - self.current_charges) {
            return Self {
                current_charges: self.max_charges,
                recharge_start: 0.0,
                ..self
            };
        }
        Self {
            current_charges: self.current_charges + recovered as u32,
            recharge_start: self.recharge_start + recovered * seconds,
            ..self
        }
    }

    /// A recovery that runs goes on.
    pub fn spend(self, now: f64) -> Self {
        let recharge_start = match self.running_seconds() {
            Some(_) => self.recharge_start,
            None => now,
        };
        Self {
            current_charges: self.current_charges.saturating_sub(1),
            recharge_start,
            ..self
        }
    }

    /// The number of `GetSpellDisplayCount` and `GetActionDisplayCount`: only with a maximum of
    /// more than 1. VERIFIED on Retail and Mists (item 4).
    pub fn displayed_count(&self) -> Option<u32> {
        (self.max_charges > 1).then_some(self.current_charges)
    }
}

/// The charges of the spell now. A spell without a state has all charges of the client table;
/// a spell without a charge category has none.
pub fn read_charge_state(sim: &SimState, spell_id: Option<u32>) -> Option<SpellChargeState> {
    charge_state_at(sim, spell_id?, sim.clock_elapsed().as_secs_f64())
}

fn charge_state_at(sim: &SimState, spell_id: u32, now: f64) -> Option<SpellChargeState> {
    match sim.spell_charges.get(&spell_id) {
        Some(state) => (state.max_charges > 0).then(|| state.at(now)),
        None => charge_recovery(spell_id).map(SpellChargeState::full),
    }
}

/// Give all charges of the charge category back.
pub fn restore_charges(sim: &mut SimState, spell_id: u32) {
    for member in charge_category_spells(spell_id) {
        sim.spell_charges.remove(&member);
    }
}

/// The seconds until the next charge, more than 0, and the charge rate. One clock read serves
/// both: with a second one the recovery can end in between.
pub(crate) fn time_to_next_charge(sim: &SimState, spell_id: u32) -> Option<(f64, f64)> {
    let now = sim.clock_elapsed().as_secs_f64();
    let state = charge_state_at(sim, spell_id, now)?;
    let left = state.recharge_start + state.running_seconds()? - now;
    (left > 0.0).then_some((left, state.charge_mod_rate))
}

/// The recovery of the next charge while no charge is left.
pub(crate) fn spent_charge_recovery(sim: &SimState, spell_id: u32) -> Option<(f64, f64)> {
    let state =
        read_charge_state(sim, Some(spell_id)).filter(|state| state.current_charges == 0)?;
    Some((state.recharge_start, state.running_seconds()?))
}
