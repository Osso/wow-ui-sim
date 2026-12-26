//! `C_ActionBar.EnableActionRangeCheck` and `ACTION_RANGE_CHECK_UPDATE` (clean room answers 326, A
//! and 328, C).
//! See `docs/specs/action-range-check.md`.
use crate::c_api::action_slot::ACTION_SLOT_COUNT;
use crate::c_api::action_spell_range::action_range;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeMap;

/// PTR and Forever check at the enable call too. VERIFIED on PTR for each call; INFERRED on Forever
/// for a repeated one. On the other clients the next tick makes the first check: VERIFIED on Retail
/// and Mists, INFERRED on Era and Anniversary.
const CHECKS_AT_ENABLE: bool = matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever);

/// The entries by absolute action slot. A slot keeps its entry when its content changes.
pub type ActionRangeChecks = BTreeMap<u32, RangeCheck>;

#[derive(Debug, Default)]
pub struct RangeCheck {
    /// +1 for each enable and -1 for each disable. Negative after a disable too many; the sweep
    /// checks such an entry too (VERIFIED on Retail, Mists, PTR and Forever).
    count: i32,
    /// What the last event said.
    sent: Option<RangeState>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RangeState {
    in_range: bool,
    checks_range: bool,
}

impl RangeCheck {
    /// Record a check. The result is the state to send: that of the first check, of a changed one
    /// and of a forced one. Without a check, `in_range` keeps its old value.
    fn update(&mut self, in_range: Option<bool>, forced: bool) -> Option<RangeState> {
        let old = self.sent;
        let next = RangeState {
            in_range: in_range.unwrap_or(old.is_some_and(|old| old.in_range)),
            checks_range: in_range.is_some(),
        };
        self.sent = Some(next);
        (forced || old != Some(next)).then_some(next)
    }
}

/// `C_ActionBar.EnableActionRangeCheck(actionID, enable)`.
pub(crate) fn enable_action_range_check(state: &mut LuaState) -> LuaResult<u32> {
    let slot = match stack_val(state, 1) {
        Val::Num(slot) if (1.0..=f64::from(ACTION_SLOT_COUNT)).contains(&slot) => slot as u32,
        _ => return Ok(0),
    };
    let enable = bool::from_stack(state, 2)?;
    count_call(
        &mut borrow_state_mut(state)?.action_range_checks,
        slot,
        enable,
    );
    if enable && CHECKS_AT_ENABLE {
        check(state, slot, true)?;
    }
    Ok(0)
}

/// The entry goes away when its count is exactly 0, also from -1. That enable call has no check and no
/// event: VERIFIED on Retail and Mists. PTR and Forever have no defined result there.
fn count_call(checks: &mut ActionRangeChecks, slot: u32, enable: bool) {
    let entry = checks.entry(slot).or_default();
    entry.count += if enable { 1 } else { -1 };
    if entry.count == 0 {
        checks.remove(&slot);
    }
}

/// One check of each enabled slot in each world update.
pub(crate) fn tick(state: &mut LuaState) -> LuaResult<()> {
    let slots: Vec<u32> = borrow_state(state)?
        .action_range_checks
        .keys()
        .copied()
        .collect();
    for slot in slots {
        check(state, slot, false)?;
    }
    Ok(())
}

/// An event of this sweep or the enable call can remove the entry.
fn check(state: &mut LuaState, slot: u32, forced: bool) -> LuaResult<()> {
    if !borrow_state(state)?.action_range_checks.contains_key(&slot) {
        return Ok(());
    }
    let in_range = action_range(state, slot, None)?;
    let update = borrow_state_mut(state)?
        .action_range_checks
        .get_mut(&slot)
        .and_then(|entry| entry.update(in_range, forced));
    let Some(update) = update else {
        return Ok(());
    };
    let payload = [
        Val::Num(slot.into()),
        Val::Bool(update.in_range),
        Val::Bool(update.checks_range),
    ];
    dispatch_event_now(state, "ACTION_RANGE_CHECK_UPDATE", &payload)
}
