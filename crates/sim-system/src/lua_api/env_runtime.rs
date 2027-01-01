use super::env_init::update_threshold_counters;
use super::state::AddonInfo;
use super::state::AppFrameMetrics;
use super::state::SimState;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::frame::methods::text_attribute_event::refresh_text_after_display_change;
use crate::lua_api::methods::{borrow_state, registry_get};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;
pub use sim_base::lua_api::env_runtime::UI_REFERENCE_HEIGHT;
#[cfg(not(feature = "client-wrath"))]
use std::collections::VecDeque;
use std::time::Duration;

const RECENT_FRAME_WINDOW_SIZE: usize = 60;

pub struct TimerReplySnapshot {
    pub raid_info_replies: usize,
    #[cfg(not(feature = "client-wrath"))]
    pub owned_house_replies: VecDeque<Vec<crate::c_api::c_housing::current_house::HouseInfo>>,
    #[cfg(not(feature = "client-wrath"))]
    pub house_finder_replies: VecDeque<crate::c_api::c_housing::house_finder::HouseFinderReply>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub pending_completions: usize,
}
pub const PIXEL_CONVERSION_LUA: &str = r#"
local physicalScreenSize = GetPhysicalScreenSize
function ConvertPixelsToUI(pixels, scale)
    local _, physicalHeight = physicalScreenSize()
    return pixels * {UI_REFERENCE_HEIGHT} / (physicalHeight * scale)
end
"#;

#[cfg(feature = "timed-signal-maps")]
pub fn next_timer_or_signal_delay(
    timer_delay: Option<Duration>,
    state: &SimState,
) -> Option<Duration> {
    match (
        timer_delay,
        crate::c_api::timed_signal_map::next_signal_delay(state),
    ) {
        (Some(timer), Some(signal)) => Some(timer.min(signal)),
        (Some(delay), None) | (None, Some(delay)) => Some(delay),
        (None, None) => None,
    }
}

#[cfg(not(feature = "timed-signal-maps"))]
pub fn next_timer_or_signal_delay(
    timer_delay: Option<Duration>,
    _state: &SimState,
) -> Option<Duration> {
    timer_delay
}

fn drain_addon_timing(state: &mut rilua::vm::state::LuaState) {
    let timing = registry_get(state, "__addon_timing");
    let Val::Table(timing_ref) = timing else {
        return;
    };
    let entries = state
        .gc
        .tables
        .get(timing_ref)
        .map(|table| table.hash_entries())
        .unwrap_or_default();
    let mut consumed_keys = Vec::new();
    {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)
            .expect("frame metrics require simulator state");
        for (key, value) in entries {
            let Val::Num(idx) = key else {
                continue;
            };
            let Val::Num(ms) = value else {
                continue;
            };
            consumed_keys.push(idx);
            if let Some(addon) = sim.addons.get_mut(idx as usize) {
                addon.runtime.current_frame_ms += ms;
            }
        }
    }
    for idx in consumed_keys {
        if let Some(table) = state.gc.tables.get_mut(timing_ref) {
            let _ = table.raw_set(Val::Num(idx), Val::Nil, &state.gc.string_arena);
        }
    }
}

pub fn finalize_frame_metrics_state(state: &mut rilua::vm::state::LuaState, frame_elapsed_ms: f64) {
    let retail = crate::client_profile::ACTIVE.uses_retail_model();
    if !retail {
        drain_addon_timing(state);
    }
    let mut state = crate::lua_api::methods::borrow_state_mut(state)
        .expect("frame metrics require simulator state");
    if crate::c_api::c_addon_profiler::uses_wall_clock_samples() {
        record_wall_profiler_sample(&mut state);
    } else {
        update_app_frame_metrics(&mut state.app_frame_metrics, frame_elapsed_ms);
    }
    let app = &state.app_frame_metrics;
    let retail_counts = retail.then_some((app.recent_frame_ms.len(), app.session_frame_count));
    update_addon_frame_metrics(&mut state.addons, retail_counts);
}

pub fn update_screen_dimensions(state: &mut SimState, canvas: (f32, f32), physical: (f32, f32)) {
    let (width, height) = canvas;
    state.screen_width = width;
    state.screen_height = height;
    state.physical_screen_width = physical.0;
    state.physical_screen_height = physical.1;
    state.invalidate_strata_buckets();
    state.widgets.set_layout_physical_height(physical.1);
    state.widgets.set_layout_canvas_size(width, height);
    update_screen_widgets_for_dimensions(state, width, height);
}

/// INFERRED: a requested resolution updates simulator display state and emits its display event.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn set_display_size_from_lua(
    lua_state: &mut rilua::vm::state::LuaState,
    width: f32,
    height: f32,
) -> LuaResult<()> {
    if ![width, height]
        .into_iter()
        .all(|value| value.is_finite() && value > 0.0)
    {
        return Err(rilua::runtime_error(
            "window dimensions must be finite and positive",
        ));
    }
    let canvas = (width / height * UI_REFERENCE_HEIGHT, UI_REFERENCE_HEIGHT);
    if !canvas.0.is_finite() {
        return Err(rilua::runtime_error(
            "window aspect ratio exceeds UI canvas range",
        ));
    }
    let mut model = crate::lua_api::methods::borrow_state_mut(lua_state)?;
    update_screen_dimensions(&mut model, canvas, (width, height));
    drop(model);
    refresh_text_after_display_change(lua_state);
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        lua_state,
        "DISPLAY_SIZE_CHANGED",
        &[],
    )?;
    Ok(())
}

fn update_screen_widgets_for_dimensions(state: &mut SimState, width: f32, height: f32) {
    for name in &["UIParent", "WorldFrame"] {
        if let Some(id) = state.widgets.get_id_by_name(name)
            && let Some(frame) = state.widgets.get_mut_visual(id)
        {
            frame.width = width;
            frame.height = height;
        }
    }
}

/// Registered during bootstrap, before the globals are copied into the secure
/// environment: Blizzard_SimpleCheckout reads the physical size from there.
pub fn register_screen_dimensions(state: &mut LuaState) {
    let dimensions: [(&str, RustFn); 3] = [
        ("GetScreenWidth", ui_dimension::<true>),
        ("GetScreenHeight", ui_dimension::<false>),
        ("GetPhysicalScreenSize", physical_screen_size),
    ];
    for (name, query) in dimensions {
        table_set_rust_fn_static(state, state.global, name, query)
            .expect("register screen dimension query");
    }
}

fn ui_dimension<const WIDTH: bool>(state: &mut LuaState) -> LuaResult<u32> {
    let model = borrow_state(state)?;
    let scale = model
        .widgets
        .get_id_by_name("UIParent")
        .and_then(|id| model.widgets.get(id))
        .map_or(1.0, |frame| frame.effective_scale);
    let dimension = if WIDTH {
        model.screen_width
    } else {
        model.screen_height
    };
    drop(model);
    state.push(Val::Num(f64::from(dimension) / f64::from(scale)));
    Ok(1)
}

fn physical_screen_size(state: &mut LuaState) -> LuaResult<u32> {
    let model = borrow_state(state)?;
    let (width, height) = (model.physical_screen_width, model.physical_screen_height);
    drop(model);
    state.push(Val::Num(f64::from(width)));
    state.push(Val::Num(f64::from(height)));
    Ok(2)
}

// INFERRED (R88h121 and Retail visible UI audit 8): measure the same wall-time
// interval as the addon timers. Simulation elapsed is not measured work.
fn record_wall_profiler_sample(state: &mut SimState) {
    let now = std::time::Instant::now();
    let elapsed = state
        .app_frame_metrics
        .profile_sample_started
        .replace(now)
        .map_or(0.0, |started| {
            now.duration_since(started).as_secs_f64() * 1000.0
        });
    let total_addon_ms = state
        .addons
        .iter()
        .filter(|addon| addon.folder_name != "__BuiltIn")
        .map(|addon| addon.runtime.current_frame_ms)
        .sum::<f64>();
    let metrics = &mut state.app_frame_metrics;
    metrics.overall_addon_peak_ms = metrics.overall_addon_peak_ms.max(total_addon_ms);
    metrics.attributed_spans.clear();
    update_app_frame_metrics(metrics, elapsed);
}

fn update_app_frame_metrics(metrics: &mut AppFrameMetrics, frame_elapsed_ms: f64) {
    metrics.recent_frame_ms.push_back(frame_elapsed_ms);
    if metrics.recent_frame_ms.len() > RECENT_FRAME_WINDOW_SIZE {
        metrics.recent_frame_ms.pop_front();
    }
    if frame_elapsed_ms > metrics.peak_ms {
        metrics.peak_ms = frame_elapsed_ms;
    }
    metrics.session_total_ms += frame_elapsed_ms;
    metrics.session_frame_count += 1;
}

fn update_addon_frame_metrics(addons: &mut [AddonInfo], retail_counts: Option<(usize, u64)>) {
    let include_idle = crate::c_api::c_addon_profiler::uses_wall_clock_samples();
    for addon in addons {
        let runtime = &mut addon.runtime;
        let ms = std::mem::take(&mut runtime.current_frame_ms);
        if let Some((recent, session)) = retail_counts {
            // A newly loaded addon contributed zero to earlier app samples.
            while runtime.recent_frames.len() < recent - 1 {
                runtime.recent_frames.push_front(0.0);
            }
            runtime.session_frame_count = session - 1;
        }
        if ms > 0.0 || include_idle {
            record_addon_sample(runtime, ms);
        }
    }
}

fn record_addon_sample(runtime: &mut super::state::AddonRuntimeMetrics, ms: f64) {
    runtime.recent_frames.push_back(ms);
    if runtime.recent_frames.len() > RECENT_FRAME_WINDOW_SIZE {
        runtime.recent_frames.pop_front();
    }
    runtime.peak_ms = runtime.peak_ms.max(ms);
    runtime.session_total_ms += ms;
    runtime.session_frame_count += 1;
    update_threshold_counters(runtime, ms);
}
