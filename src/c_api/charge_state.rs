//! The charges of a spell: spent by casts or supplied by the host, and given back by time.
//! See `docs/specs/spell-recovery.md`.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::globals::lua_duration_object::{
    hide_duration_timing, push_timed_duration_object_with_rate,
};
use crate::lua_api::methods::{borrow_state, create_table_with_capacity, table_set_static};
use crate::spell_recovery::{ChargeRecovery, charge_category_spells, charge_recovery};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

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
    const NONE: Self = Self {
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
    fn at(self, now: f64) -> Self {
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
    fn spend(self, now: f64) -> Self {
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
    pub(crate) fn displayed_count(&self) -> Option<u32> {
        (self.max_charges > 1).then_some(self.current_charges)
    }
}

/// The charges of the spell now. A spell without a state has all charges of the client table;
/// a spell without a charge category has none.
pub(crate) fn read_charge_state(sim: &SimState, spell_id: Option<u32>) -> Option<SpellChargeState> {
    charge_state_at(sim, spell_id?, sim.clock_elapsed().as_secs_f64())
}

fn charge_state_at(sim: &SimState, spell_id: u32, now: f64) -> Option<SpellChargeState> {
    match sim.spell_charges.get(&spell_id) {
        Some(state) => (state.max_charges > 0).then(|| state.at(now)),
        None => charge_recovery(spell_id).map(SpellChargeState::full),
    }
}

/// Spend a charge on all spells of the charge category. Gives false for a spell without charges.
pub(crate) fn spend_charge(sim: &mut SimState, spell_id: u32) -> bool {
    let Some(state) = read_charge_state(sim, Some(spell_id)) else {
        return false;
    };
    let spent = state.spend(sim.clock_elapsed().as_secs_f64());
    sim.spell_charges.insert(spell_id, spent);
    for member in charge_category_spells(spell_id) {
        sim.spell_charges.insert(member, spent);
    }
    true
}

/// Give all charges of the charge category back.
pub(crate) fn restore_charges(sim: &mut SimState, spell_id: u32) {
    for member in charge_category_spells(spell_id) {
        sim.spell_charges.remove(&member);
    }
}

/// Store the charges that came back until now. Gives true if there are any.
pub(crate) fn store_recovered_charges(sim: &mut SimState) -> bool {
    let now = sim.clock_elapsed().as_secs_f64();
    let mut recovered = false;
    for state in sim.spell_charges.values_mut() {
        let current = state.at(now);
        recovered |= current != *state;
        *state = current;
    }
    recovered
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

pub(crate) fn cooldowns_are_restricted(sim: &SimState) -> bool {
    cfg!(modern_retail_api) && sim.cooldowns_restricted
}

/// `SecretWhenCooldownsRestricted`: the flag of the spell goes before the restriction.
pub(crate) fn cooldown_is_secret(sim: &SimState, spell_id: Option<u32>) -> bool {
    #[cfg(modern_retail_api)]
    if let Some(spell_id) = spell_id {
        use super::c_secrets::{ALWAYS_SECRET, NEVER_SECRET, classify_cooldown_secrecy};
        match classify_cooldown_secrecy(spell_id) {
            ALWAYS_SECRET => return true,
            NEVER_SECRET => return false,
            _ => {}
        }
    }
    #[cfg(not(modern_retail_api))]
    let _ = spell_id;
    cooldowns_are_restricted(sim)
}

/// Charge action/book selectors use AllowedWhenUntainted, not output policy.
/// Public values remain accessible to tainted callers; secret values use the VM guard.
#[cfg(any(
    all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ),
    feature = "client-wowforever"
))]
pub(crate) fn read_charge_selector_number(state: &LuaState, index: i32) -> LuaResult<Option<f64>> {
    let value =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, index))?;
    Ok(match value {
        Val::Num(number) => Some(number),
        _ => None,
    })
}

/// The table of `C_Spell.GetSpellCharges`. VERIFIED on Retail and Mists (item 1): no value for a
/// spell without charges.
pub(crate) fn push_charge_info(state: &mut LuaState, spell_id: Option<u32>) -> LuaResult<u32> {
    let charge = read_charge_state(&*borrow_state(state)?, spell_id);
    match charge {
        Some(charge) => push_charge_table(state, spell_id, charge),
        None => Ok(0),
    }
}

/// The table of `C_ActionBar.GetActionCharges`: zeros for a spell without charges. VERIFIED on
/// Retail, Mists and Forever (answer 158, item 2), INFERRED on the other clients. An action
/// without a spell gives the same table (VERIFIED on Retail, answer 159).
pub(crate) fn push_action_charge_info(
    state: &mut LuaState,
    spell_id: Option<u32>,
) -> LuaResult<u32> {
    let charge = read_charge_state(&*borrow_state(state)?, spell_id);
    push_charge_table(state, spell_id, charge.unwrap_or(SpellChargeState::NONE))
}

fn push_charge_table(
    state: &mut LuaState,
    spell_id: Option<u32>,
    charge: SpellChargeState,
) -> LuaResult<u32> {
    let restricted = cooldown_is_secret(&*borrow_state(state)?, spell_id);
    let info = create_table_with_capacity(state, 6);
    // Keep the result reachable while host-secret wrappers allocate.
    state.push(info);
    table_set_static(
        state,
        info,
        "maxCharges",
        Val::Num(charge.max_charges as f64),
    );
    for (name, number) in [
        ("currentCharges", charge.current_charges as f64),
        ("cooldownStartTime", charge.recharge_start),
        ("cooldownDuration", charge.recharge_duration),
        ("chargeModRate", charge.charge_mod_rate),
    ] {
        let value = if restricted {
            rilua::table_security::wrap_host_secret_number(state, number)
        } else {
            Val::Num(number)
        };
        table_set_static(state, info, name, value);
    }
    if HAS_ACTIVE_FIELD {
        table_set_static(state, info, "isActive", Val::Bool(charge_is_active(charge)));
    }
    Ok(1)
}

/// `isActive` is in the documentation of these clients. VERIFIED for the values on Retail and Mists
/// (item 2).
const HAS_ACTIVE_FIELD: bool = cfg!(feature = "retail-12-0-5")
    || matches!(
        ACTIVE,
        ClientProfile::WowForever
            | ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
    );

fn charge_is_active(charge: SpellChargeState) -> bool {
    let recharging = charge.max_charges > 1 && charge.current_charges < charge.max_charges;
    let has_interval = charge.recharge_start > 0.0 && charge.recharge_duration > 0.0;
    recharging && has_interval
}

fn select_recharge_times(charge: SpellChargeState, now: f64) -> Option<(f64, f64, f64)> {
    let active = if cfg!(feature = "retail-12-0-5") || super::c_spell::uses_r17_duration_behavior()
    {
        charge_is_active(charge)
    } else {
        charge.current_charges < charge.max_charges
    };
    if active {
        return Some((
            charge.recharge_start,
            charge.recharge_duration,
            charge.charge_mod_rate,
        ));
    }
    // Forever SpellDocumentation.lua:274 and SpellBookDocumentation.lua:198;
    // R17 confirms supported inactive charge systems return a zero duration object.
    (cfg!(feature = "retail-12-0-5") || super::c_spell::uses_r17_duration_behavior()).then_some((
        now,
        0.0,
        charge.charge_mod_rate,
    ))
}

pub(crate) fn push_charge_duration(state: &mut LuaState, spell_id: Option<u32>) -> LuaResult<u32> {
    let timing = {
        let sim = borrow_state(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        read_charge_state(&sim, spell_id).and_then(|charge| select_recharge_times(charge, now))
    };
    let Some((start, seconds, rate)) = timing else {
        if super::c_spell::uses_r17_duration_behavior() {
            return Ok(0);
        }
        state.push(Val::Nil);
        return Ok(1);
    };
    push_timed_duration_object_with_rate(state, start, seconds, rate)?;
    finish_cooldown_duration(state, spell_id)
}

/// The object on the top of the stack is secret when the cooldown of its spell is. VERIFIED: the
/// client asks the classifier of `C_Secrets.ShouldSpellCooldownBeSecret` (12.1.7 clean-room files).
pub(crate) fn finish_cooldown_duration(
    state: &mut LuaState,
    spell_id: Option<u32>,
) -> LuaResult<u32> {
    if cooldown_is_secret(&*borrow_state(state)?, spell_id) {
        hide_duration_timing(state)?;
    }
    Ok(1)
}

/// The global `GetSpellCharges` of the Classic clients: five numbers of `C_Spell.GetSpellCharges`,
/// and no value without charges. VERIFIED on Mists (items 1 and 2); INFERRED on Era and Anniversary.
pub(crate) fn push_legacy_charges(state: &mut LuaState, spell_id: Option<u32>) -> LuaResult<u32> {
    let charge = read_charge_state(&*borrow_state(state)?, spell_id);
    let Some(charge) = charge else {
        return Ok(0);
    };
    for number in [
        f64::from(charge.current_charges),
        f64::from(charge.max_charges),
        legacy_recharge_start(charge),
        charge.recharge_duration,
        charge.charge_mod_rate,
    ] {
        state.push(Val::Num(number));
    }
    Ok(5)
}

/// VERIFIED on Mists (item 3): with all charges, the global takes one recovery from an end time of
/// 0 in unsigned 32-bit milliseconds. The result is no time of a recovery.
fn legacy_recharge_start(charge: SpellChargeState) -> f64 {
    if ACTIVE != ClientProfile::Mists || charge.current_charges < charge.max_charges {
        return charge.recharge_start;
    }
    let recovery_ms = (charge.recharge_duration * 1000.0).round() as u32;
    f64::from(0_u32.wrapping_sub(recovery_ms)) * 0.001
}
