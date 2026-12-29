//! Shared LuaState-level OnUpdate bridge for host and manual-clock ticks.
use super::methods::{borrow_state, borrow_state_mut};
use super::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, Val};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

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

fn gc_budget_after_tick(state: &LuaState, before_bytes: usize) -> i64 {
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

pub(crate) fn register<T>(_lua: &T, _state: &Rc<RefCell<SimState>>) -> crate::Result<()> {
    Ok(())
}

pub(crate) fn fire(
    env: &super::env::WowLuaEnv,
    elapsed: f64,
) -> crate::Result<OnUpdateStageTimings> {
    fire_state(env.rilua_mut().state_mut(), elapsed)
}

pub(crate) fn fire_state(
    state: &mut LuaState,
    elapsed: f64,
) -> crate::Result<OnUpdateStageTimings> {
    crate::lua_api::warnings::drain_pending_warnings_state(state)?;
    #[cfg(feature = "retail-12-0-7")]
    crate::c_api::c_party_info::solo_1207::tick(state)?;
    publish_host_deadlines(state)?;
    let total_started = Instant::now();
    LuaApiMut::gc_stop(state);
    let gc_bytes_before_tick = state.gc.gc_state.total_bytes;
    let result = run_tick_body(state, elapsed, gc_bytes_before_tick, total_started);
    if result.is_err() {
        // gc_stop leaves gc_threshold at usize::MAX; a failed tick never
        // reaches gc_step, so restart explicitly or auto-GC stays off.
        LuaApiMut::gc_restart(state);
    }
    result
}

fn run_tick_body(
    state: &mut LuaState,
    elapsed: f64,
    gc_bytes_before_tick: usize,
    total_started: Instant,
) -> crate::Result<OnUpdateStageTimings> {
    begin_tick(state, elapsed)?;
    let frame_ids = on_update_frame_ids(state)?;
    let mut timings = dispatch_tick_handlers(state, &frame_ids, elapsed)?;
    #[cfg(feature = "retail-12-0-5")]
    super::frame::methods::widgets::tick_countdown_formatters(state)?;
    super::frame::methods::widgets::tick_cooldowns(state)?;
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    crate::c_api::c_encounter_timeline::end_tick(state)?;
    crate::c_api::action_usability::refresh_usability(state)?;
    let started = Instant::now();
    super::env_runtime::finalize_frame_metrics_state(state, elapsed * 1000.0);
    timings.finalize_metrics = started.elapsed();
    let started = Instant::now();
    let gc_budget = gc_budget_after_tick(state, gc_bytes_before_tick);
    LuaApiMut::gc_step(state, gc_budget)?;
    timings.gc_step = started.elapsed();
    super::editbox_update::flush_state_at_host_boundary(state)?;
    timings.total = total_started.elapsed();
    Ok(timings)
}

fn publish_host_deadlines(state: &mut LuaState) -> crate::Result<()> {
    #[cfg(feature = "client-wowforever")]
    super::globals::auras::expire_player_auras(state)?;
    super::globals::group_verbs::expire_ready_check(state)?;
    super::globals::real::totems::expire_totems(state)?;
    crate::c_api::c_pvp::pvp_flag::end_countdown(state)?;
    #[cfg(classic_client_api)]
    crate::c_api::classic_loot_history::release_waiting(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    super::globals::admin_encounter::expire_loot_rolls(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    super::globals::real::runes::expire_runes(state)?;
    Ok(())
}

fn begin_tick(state: &mut LuaState, elapsed: f64) -> crate::Result<()> {
    crate::c_api::c_trade_skill_favorites::drain_pending(state)?;
    process_quest_special_item_cache_updates(state)?;
    publish_recipe_list_update(state)?;
    super::globals::real::shapeshift::publish_bonus_bar(state)?;
    crate::c_api::mount_summon::publish_mount_aura(state)?;
    crate::c_api::c_trade_skill_profession_info::advance_data_source_change(state)?;
    super::globals::real::loot_specialization::apply_pending(state)?;
    #[cfg(not(feature = "client-wrath"))]
    super::globals::real::quest_giver::answer_decline(state)?;
    #[cfg(not(feature = "client-wrath"))]
    check_ranges(state)?;
    crate::c_api::class_talent_load::publish_applied_load(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    crate::c_api::class_talent_configs::publish_created_loadout(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    crate::c_api::class_talent_save::publish_saved_loadout(state)?;
    #[cfg(feature = "retail-12-1-5")]
    super::globals::real::essence::tick(state, elapsed)?;
    #[cfg(feature = "vehicle-seats")]
    super::globals::real::vehicle_seats::pitch::tick(state, elapsed)?;
    super::channeling::tick(state)?;
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    crate::c_api::c_encounter_timeline::begin_tick(state, elapsed)?;
    {
        let mut sim = borrow_state_mut(state)?;
        super::message_frame::update_wrath_message_frames(&mut sim, elapsed);
    }
    super::editbox_update::flush_state(state)?;
    super::mouseover::tick(state)?;
    super::script_helpers::reconcile_on_update_runtime_cache_if_dirty(state);
    Ok(())
}

/// The range events of the enabled actions, then those of the enabled spells.
#[cfg(not(feature = "client-wrath"))]
fn check_ranges(state: &mut LuaState) -> crate::Result<()> {
    crate::c_api::action_range_check::tick(state)?;
    crate::c_api::c_spell::range_check::tick(state)?;
    Ok(())
}

fn publish_recipe_list_update(state: &mut LuaState) -> crate::Result<()> {
    if take_recipe_list_update(state)? {
        super::script_helpers::fire_named_event_state(state, "TRADE_SKILL_LIST_UPDATE", &[]);
    }
    Ok(())
}

fn take_recipe_list_update(state: &LuaState) -> crate::Result<bool> {
    let mut sim = borrow_state_mut(state)?;
    let filter = std::mem::take(&mut sim.crafting.recipe_filter_update_pending);
    let bag = std::mem::take(&mut sim.crafting.recipe_bag_update_pending);
    // Only the existing Retail filter notification clears the rank tooltip cache.
    if filter && crate::client_profile::ACTIVE.uses_retail_model() {
        sim.recipe_rank_tooltip_cache.clear();
    }
    Ok(filter || bag)
}

fn process_quest_special_item_cache_updates(state: &mut LuaState) -> crate::Result<()> {
    let mut sim = borrow_state_mut(state)?;
    crate::c_api::quest_special_item::process_host_cache_updates(&mut sim);
    Ok(())
}

fn on_update_frame_ids(state: &LuaState) -> crate::Result<Vec<u64>> {
    let sim = borrow_state(state)?;
    let mut ids = sim.on_update_frames.iter().copied().collect::<Vec<_>>();
    ids.sort_unstable();
    Ok(ids)
}

fn dispatch_tick_handlers(
    state: &mut LuaState,
    ids: &[u64],
    elapsed: f64,
) -> crate::Result<OnUpdateStageTimings> {
    let mut timings = OnUpdateStageTimings::default();
    let started = Instant::now();
    super::script_helpers::dispatch_on_update(state, ids, elapsed)?;
    super::frame::methods::widgets::tick_statusbar_fills(state, elapsed)?;
    timings.dispatch_handlers = started.elapsed();
    crate::c_api::duration_text_binding::tick(state, elapsed)?;
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    crate::c_api::private_aura_sounds::playback::tick(state);
    let started = Instant::now();
    super::frame::methods::button_anchor_hierarchy::advance_animation_groups_state(state, elapsed)?;
    timings.animation_groups = started.elapsed();
    super::frame::methods::widgets::tick_scroll_range_updates(state)?;
    fire_layout_size_changes(state)?;
    let started = Instant::now();
    fire_on_post_update_handlers(state, ids, elapsed)?;
    timings.on_post_update = started.elapsed();
    Ok(timings)
}

/// Resolve dirty rectangles before dispatch; handler changes report next tick.
fn fire_layout_size_changes(state: &mut LuaState) -> crate::Result<()> {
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

fn fire_on_post_update_handlers(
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
