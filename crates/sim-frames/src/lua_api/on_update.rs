//! Shared LuaState-level OnUpdate bridge for host and manual-clock ticks.
use super::methods::{borrow_state, borrow_state_mut};
use super::state::SimState;
use rilua::Val;
use rilua::vm::state::LuaState;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

/// Incremental collector work units, not simulation time.
const ON_UPDATE_GC_BUDGET_MIN: i64 = 1024;

/// End-of-tick budget paced from this tick's allocation delta only:
/// outstanding `gc_debt` is charged once by `gc_step` itself, so adding
/// it here would re-charge the same debt on successive ticks. Step
/// multiplier 0 means unlimited work until the cycle completes, exactly
/// as rilua's `gc_auto_step_budget` treats it.
fn on_update_gc_budget(allocated_this_tick: i64, gc_stepmul: u32) -> i64 {
    let stepmul = i64::from(gc_stepmul);
    if stepmul == 0 {
        return i64::MAX / 2;
    }
    let proportional = allocated_this_tick.saturating_mul(stepmul) / 100;
    ON_UPDATE_GC_BUDGET_MIN.max(proportional)
}

pub fn gc_budget_after_tick(state: &LuaState, before_bytes: usize) -> i64 {
    let gc = &state.gc.gc_state;
    let allocated = (gc.total_bytes as i64 - before_bytes as i64).max(0);
    on_update_gc_budget(allocated, gc.gc_stepmul)
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct OnUpdateStageTimings {
    pub total: Duration,
    pub dispatch_handlers: Duration,
    pub animation_groups: Duration,
    pub on_post_update: Duration,
    pub finalize_metrics: Duration,
    pub gc_step: Duration,
}

pub fn register<T>(_lua: &T, _state: &Rc<RefCell<SimState>>) -> crate::Result<()> {
    Ok(())
}

pub fn publish_recipe_list_update(state: &mut LuaState) -> crate::Result<()> {
    if let Some(event) = take_recipe_list_update(state)? {
        super::script_helpers::fire_named_event_state(state, event, &[]);
    }
    Ok(())
}

/// The event of the changes since the last tick.
fn take_recipe_list_update(state: &LuaState) -> crate::Result<Option<&'static str>> {
    let mut sim = borrow_state_mut(state)?;
    let filter = std::mem::take(&mut sim.crafting.recipe_filter_update_pending);
    let bag = std::mem::take(&mut sim.crafting.recipe_bag_update_pending);
    // Only the existing Retail filter notification clears the rank tooltip cache.
    if filter && crate::client_profile::ACTIVE.uses_retail_model() {
        sim.recipe_rank_tooltip_cache.clear();
    }
    let is_classic_window = !crate::client_profile::ACTIVE.shares_retail_12_api();
    Ok(match (filter, bag) {
        (false, true) if is_classic_window => Some("TRADE_SKILL_UPDATE"),
        (false, false) => None,
        _ => Some("TRADE_SKILL_LIST_UPDATE"),
    })
}

/// Resolve dirty rectangles before dispatch; handler changes report next tick.
pub fn fire_layout_size_changes(state: &mut LuaState) -> crate::Result<()> {
    let changes = {
        let mut sim = borrow_state_mut(state)?;
        sim.ensure_heartbeat_layout_rects();
        sim.widgets.drain_size_changes()
    };
    for (id, (width, height)) in changes {
        // INFERRED (R88h125): layout is queryable while hidden, but its
        // size callback must not run before the frame's ancestors are shown.
        if !borrow_state(state)?.widgets.is_ancestor_visible(id) {
            continue;
        }
        super::env_events::fire_script_handler_state(
            state,
            id,
            "OnSizeChanged",
            vec![Val::Num(width as f64), Val::Num(height as f64)],
        )?;
    }
    Ok(())
}

pub fn fire_on_post_update_handlers(
    state: &mut LuaState,
    ids: &[u64],
    elapsed: f64,
) -> crate::Result<()> {
    let ids = super::script_helpers::frames_with_on_post_update(state, ids);
    for id in ids {
        super::env_events::fire_script_handler_state(
            state,
            id,
            "OnPostUpdate",
            vec![Val::Num(elapsed)],
        )?;
    }
    Ok(())
}
