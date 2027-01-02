//! Shared LuaState-level OnUpdate bridge for host and manual-clock ticks.
use super::methods::borrow_state_mut;
use rilua::LuaApiMut;
use rilua::vm::state::LuaState;
pub use sim_frames::lua_api::on_update::OnUpdateStageTimings;
use sim_frames::lua_api::on_update::fire_layout_size_changes;
use sim_frames::lua_api::on_update::fire_on_post_update_handlers;
use sim_frames::lua_api::on_update::gc_budget_after_tick;
use sim_frames::lua_api::on_update::publish_recipe_list_update;
pub(crate) use sim_frames::lua_api::on_update::register;
use std::time::Instant;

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
    let frame_ids = super::script_helpers::settle_on_update_frames(state)?;
    let mut timings = dispatch_tick_handlers(state, &frame_ids, elapsed)?;
    #[cfg(community_api)]
    super::frame::methods::widgets::tick_countdown_formatters(state)?;
    super::frame::methods::widgets::tick_cooldowns(state)?;
    crate::c_api::c_encounter_timeline::end_tick(state)?;
    crate::c_api::action_usability::refresh_usability(state)?;
    let started = Instant::now();
    super::env_runtime::finalize_frame_metrics_state(state, elapsed * 1000.0);
    timings.finalize_metrics = started.elapsed();
    let started = Instant::now();
    let gc_budget = gc_budget_after_tick(state, gc_bytes_before_tick);
    LuaApiMut::gc_step(state, gc_budget)?;
    timings.gc_step = started.elapsed();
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
    #[cfg(not(feature = "client-wrath"))]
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
    #[cfg(modern_retail_api)]
    crate::c_api::class_talent_load::publish_applied_load(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    crate::c_api::class_talent_configs::publish_created_loadout(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    crate::c_api::class_talent_save::publish_saved_loadout(state)?;
    #[cfg(modern_retail_api)]
    super::globals::real::essence::tick(state, elapsed)?;
    super::globals::real::vehicle_seats::pitch::tick(state, elapsed)?;
    super::channeling::tick(state)?;
    crate::c_api::c_encounter_timeline::begin_tick(state, elapsed)?;
    {
        let mut sim = borrow_state_mut(state)?;
        super::message_frame::update_wrath_message_frames(&mut sim, elapsed);
    }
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

fn process_quest_special_item_cache_updates(state: &mut LuaState) -> crate::Result<()> {
    let mut sim = borrow_state_mut(state)?;
    crate::c_api::quest_special_item::process_host_cache_updates(&mut sim);
    Ok(())
}

/// `OnUpdate` of each frame; an edit box sends its own events directly after its `OnUpdate`
/// (VERIFIED, clean-room answer 332). A box without `OnUpdate` sends them after the loop.
fn update_frames(state: &mut LuaState, ids: &[u64], elapsed: f64) -> crate::Result<()> {
    let boxes = super::editbox_update::boxes_in_walk(state, ids)?;
    let mut rest = ids;
    for &edit_box in &boxes {
        let end = rest.iter().take_while(|&&id| id != edit_box).count() + 1;
        let (walked, later) = rest.split_at(end);
        super::script_helpers::dispatch_on_update(state, walked, elapsed)?;
        super::editbox_update::flush_box(state, edit_box)?;
        rest = later;
    }
    super::script_helpers::dispatch_on_update(state, rest, elapsed)?;
    super::editbox_update::flush_others(state, &boxes)
}

fn dispatch_tick_handlers(
    state: &mut LuaState,
    ids: &[u64],
    elapsed: f64,
) -> crate::Result<OnUpdateStageTimings> {
    let mut timings = OnUpdateStageTimings::default();
    let started = Instant::now();
    update_frames(state, ids, elapsed)?;
    super::frame::methods::widgets::tick_statusbar_fills(state, elapsed)?;
    super::frame::methods::widgets::tick_drawn_tiles(state)?;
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
