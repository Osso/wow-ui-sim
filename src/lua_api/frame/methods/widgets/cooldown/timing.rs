//! Native cooldown timing: the rules that all setters share, and the end of a
//! cooldown. See `docs/specs/toy-cooldown-visibility.md`.

use super::{UPDATE_COOLDOWN_VISIBILITY, clear_cooldown_timing};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::env_events::fire_script_handler_state;
use crate::lua_api::frame::methods::core_state;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::widget::Frame;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The bling is a cooldown of this length: it runs for `BLING_SECONDS * mod_rate`.
pub(super) const BLING_SECONDS: f64 = 1.0;
/// 2^-22. A rate below it, also 0 or a negative one, counts as 1.
const SMALLEST_MOD_RATE: f64 = 1.0 / 4_194_304.0;
const SMALLEST_START: f64 = 0.001;
const CLAMP_EXPIRATION_START: bool = matches!(
    ACTIVE,
    ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
);

#[derive(Clone, Copy)]
pub(super) struct Timing {
    pub start: f64,
    pub duration: f64,
    pub mod_rate: f64,
    pub secret: bool,
    /// `start` is Unix time.
    pub unix: bool,
}

impl Timing {
    fn has_start(&self) -> bool {
        if self.unix {
            return self.start != 0.0;
        }
        self.start.abs() >= SMALLEST_START
    }

    /// The duration that the widget stores: divided by the rate, in whole
    /// milliseconds, or in whole seconds for Unix time.
    fn stored_duration(&self) -> f64 {
        if self.unix {
            return (self.duration / self.mod_rate).round();
        }
        // The client uses 32-bit floats; f64 noise must not lose a millisecond.
        let milliseconds = f64::from((self.duration * 1000.0) as f32).trunc();
        (milliseconds / self.mod_rate).round() / 1000.0
    }
}

fn normalize_mod_rate(rate: f64) -> f64 {
    if rate >= SMALLEST_MOD_RATE { rate } else { 1.0 }
}

/// The start of a cooldown that was given by its end. Retail keeps the start
/// above 0 and the end unchanged.
pub(super) fn clamp_start(mut timing: Timing) -> Timing {
    if CLAMP_EXPIRATION_START && timing.duration > 0.0 && timing.start <= 0.0 {
        timing.duration += timing.start - SMALLEST_START;
        timing.start = SMALLEST_START;
    }
    timing
}

/// The start of a cooldown that starts now. 0 means "no start", so keep above it.
pub(super) fn start_now(state: &LuaState) -> LuaResult<f64> {
    let now = borrow_state(state)?.clock_elapsed().as_secs_f64();
    Ok(now.max(SMALLEST_START))
}

/// Apply one set. A duration of 0 or less ends the cooldown; a start that is 0
/// in whole milliseconds does nothing with a duration (answer 221). The widget
/// is at stack index 1.
pub(super) fn set_timing(state: &mut LuaState, id: u64, mut timing: Timing) -> LuaResult<()> {
    timing.mod_rate = normalize_mod_rate(timing.mod_rate);
    if timing.stored_duration() <= 0.0 {
        finish_by_setter(state, id, timing.secret)
    } else if timing.has_start() {
        start_cooldown(state, id, timing)
    } else {
        keep_secret_mark(state, id, timing.secret)
    }
}

/// A set that does nothing still marks a secret input: public times would tell
/// that the secret value was 0.
pub(super) fn keep_secret_mark(state: &LuaState, id: u64, secret: bool) -> LuaResult<()> {
    if secret && let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(id) {
        frame.secret_timing = true;
    }
    Ok(())
}

/// Show in the call, also when the time is already over.
fn start_cooldown(state: &mut LuaState, id: u64, timing: Timing) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.secret_timing = timing.secret;
        frame.cooldown_bling_end = None;
        frame.cooldown_unix = timing.unix;
        frame.cooldown_start = timing.start;
        frame.cooldown_duration = timing.stored_duration();
        frame.cooldown_mod_rate = timing.mod_rate;
        let shown_seconds = if timing.unix {
            frame.cooldown_duration
        } else {
            timing.duration
        };
        frame.cooldown_display_duration_ms = shown_seconds * 1000.0;
    }
    super::ensure_edge_region(&mut sim, id);
    if UPDATE_COOLDOWN_VISIBILITY {
        sim.widgets.arm_cooldown(id);
        drop(sim);
        core_state::show(state)?;
    }
    Ok(())
}

/// The values go to 0 now; the next update hides the widget.
fn finish_by_setter(state: &mut LuaState, id: u64, secret: bool) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let now = sim.clock_elapsed().as_secs_f64();
    let Some(frame) = sim.widgets.get_mut_visual(id) else {
        return Ok(());
    };
    if frame.cooldown_bling_end.is_some() {
        return Ok(());
    }
    // The Wrath Lua hides the widget itself, so nothing would end a bling there.
    let was_active = UPDATE_COOLDOWN_VISIBILITY && frame.cooldown_duration != 0.0;
    end_timing(frame, was_active.then_some(now));
    frame.secret_timing = secret;
    if UPDATE_COOLDOWN_VISIBILITY {
        sim.widgets.arm_cooldown(id);
    }
    Ok(())
}

/// Zero the values. `bling_from` is the time when an active cooldown ended; a
/// bling starts then, with the rate of that cooldown.
fn end_timing(frame: &mut Frame, bling_from: Option<f64>) {
    let (secret, mod_rate) = (frame.secret_timing, frame.cooldown_mod_rate);
    clear_cooldown_timing(frame);
    frame.secret_timing = secret;
    if let Some(now) = bling_from
        && frame.cooldown_draw_bling
        && frame.cooldown_bling.source.is_some()
    {
        frame.cooldown_start = now;
        frame.cooldown_mod_rate = mod_rate;
        frame.cooldown_bling_end = Some(now + BLING_SECONDS * mod_rate);
    }
}

/// `Clear`: zero and hide in the call, without `OnCooldownDone`.
pub(super) fn clear_widget(state: &mut LuaState, id: u64) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        if let Some(frame) = sim.widgets.get_mut_visual(id) {
            clear_cooldown_timing(frame);
        }
        sim.widgets.disarm_cooldown(id);
    }
    if UPDATE_COOLDOWN_VISIBILITY {
        core_state::hide(state)?;
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Due {
    /// The time of a running cooldown is over.
    Expired,
    /// A set without duration, or a finished bling, waits to hide.
    Ended,
}

/// Update the cooldowns that run or wait to hide. Idle cooldowns are not in
/// that set.
pub(crate) fn tick_cooldowns(state: &mut LuaState) -> LuaResult<()> {
    for id in due_cooldowns(state)? {
        // A handler that ran earlier in this tick can restart or hide this one.
        match due_now(state, id)? {
            Some(Due::Expired) => expire(state, id)?,
            Some(Due::Ended) => hide_ended(state, id)?,
            None => {}
        }
    }
    Ok(())
}

/// What a widget waits for now. Only visible widgets expire.
fn due_now(state: &LuaState, id: u64) -> LuaResult<Option<Due>> {
    let sim = borrow_state(state)?;
    let now = sim.clock_elapsed().as_secs_f64();
    let due = sim.widgets.get(id).and_then(|frame| due_of(frame, now));
    Ok(due.filter(|_| sim.widgets.is_ancestor_visible(id)))
}

fn due_of(frame: &Frame, now: f64) -> Option<Due> {
    if let Some(bling_end) = frame.cooldown_bling_end {
        return (now >= bling_end).then_some(Due::Ended);
    }
    if frame.cooldown_duration <= 0.0 {
        return Some(Due::Ended);
    }
    let elapsed = frame.cooldown_elapsed_since_start(now);
    (!frame.cooldown_paused && elapsed >= frame.cooldown_duration).then_some(Due::Expired)
}

/// The visible widgets that are due. A hidden widget that only waits to hide
/// leaves the set.
fn due_cooldowns(state: &mut LuaState) -> LuaResult<Vec<u64>> {
    let mut sim = borrow_state_mut(state)?;
    let now = sim.clock_elapsed().as_secs_f64();
    let (mut due, mut idle) = (Vec::new(), Vec::new());
    for id in sim.widgets.armed_cooldown_ids() {
        let Some(frame) = sim.widgets.get(id) else {
            idle.push(id);
            continue;
        };
        match due_of(frame, now) {
            Some(_) if sim.widgets.is_ancestor_visible(id) => due.push(id),
            Some(Due::Ended) if !frame.visible => idle.push(id),
            _ => {}
        }
    }
    for id in idle {
        sim.widgets.disarm_cooldown(id);
    }
    Ok(due)
}

/// `OnCooldownDone` comes first, then the hide (and `OnHide`).
fn expire(state: &mut LuaState, id: u64) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        if let Some(frame) = sim.widgets.get_mut_visual(id) {
            end_timing(frame, Some(now));
        }
    }
    fire_script_handler_state(state, id, "OnCooldownDone", Vec::new())
        .map_err(|error| rilua::runtime_error(error.to_string()))?;
    hide_ended(state, id)
}

/// Keep the widget shown while a new cooldown or the bling runs. A cooldown
/// that `OnCooldownDone` set and that is already over is cleared.
fn hide_ended(state: &mut LuaState, id: u64) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        match sim.widgets.get(id).map(|frame| due_of(frame, now)) {
            Some(None) => return Ok(()),
            Some(Some(Due::Expired)) => {
                if let Some(frame) = sim.widgets.get_mut_visual(id) {
                    end_timing(frame, None);
                }
            }
            Some(Some(Due::Ended)) | None => {}
        }
        sim.widgets.disarm_cooldown(id);
    }
    core_state::visibility::show_or_hide(state, id, false)
}
