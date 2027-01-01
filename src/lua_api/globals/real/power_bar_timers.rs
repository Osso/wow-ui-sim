//! The alternate power bars that an aura shows as a timer. VERIFIED on Retail and Mists (clean room answer
//! 656, Q8); INFERRED on the other clients. See `docs/specs/unit-alternate-power-catalog.md`.

use crate::lua_api::game_data::AuraInfo;
use crate::lua_api::globals::auras::collect_all_unit_auras;
use crate::lua_api::globals::unit_misc::read_existing_unit;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `SpellEffect` with aura type 369: the spell and its bar, in the order of the effects.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const TIMER_BARS: &[(i32, u32)] = &[
    (101871, 84),
    (102178, 86),
    (110230, 83),
    (113735, 141),
    (225323, 384),
    (229995, 387),
    (230010, 387),
    (230049, 84),
    (253540, 414),
    (254039, 417),
    (254048, 84),
    (264699, 432),
    (267021, 84),
    (267022, 84),
    (283371, 417),
    (451000, 698),
    (472262, 724),
    (1220967, 745),
];
#[cfg(feature = "client-mists")]
const TIMER_BARS: &[(i32, u32)] = &[
    (57827, 84),
    (101871, 84),
    (102178, 86),
    (106594, 105),
    (110230, 83),
    (113735, 141),
];
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
)))]
const TIMER_BARS: &[(i32, u32)] = &[];

/// The timer with the index, which starts at 1: its aura and its bar.
pub(crate) fn timer_at(state: &mut LuaState, unit: &str, index: u32) -> Option<(AuraInfo, u32)> {
    let skipped = usize::try_from(index.checked_sub(1)?).ok()?;
    let auras = collect_all_unit_auras(state, unit);
    let mut timers = auras.iter().flat_map(|aura| {
        let bars = TIMER_BARS
            .iter()
            .filter(|(spell, _)| *spell == aura.spell_id);
        bars.map(move |&(_, bar)| (aura.clone(), bar))
    });
    timers.nth(skipped)
}

/// `UnitPowerBarTimerInfo(unit [, index])`: duration, expiration, bar and spell, or no value.
pub(crate) fn unit_power_bar_timer_info(state: &mut LuaState) -> LuaResult<u32> {
    String::from_stack(state, 1)?;
    let index = Option::<u32>::from_stack(state, 2)?.unwrap_or(1);
    let Some(unit) = read_existing_unit(state)? else {
        return Ok(0);
    };
    let Some((aura, bar)) = timer_at(state, &unit, index) else {
        return Ok(0);
    };
    state.push(Val::Num(aura.duration));
    state.push(Val::Num(aura.expiration_time));
    state.push(Val::Num(f64::from(bar)));
    state.push(Val::Num(f64::from(aura.spell_id)));
    Ok(4)
}
