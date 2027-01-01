use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub mod multi_cast;

#[derive(Debug, Clone)]
pub struct Totem {
    pub name: String,
    pub start_time: f64,
    pub duration: f64,
    pub icon: u32,
    pub mod_rate: f64,
    pub spell_id: u32,
}

impl Totem {
    pub fn is_active_at(&self, now: f64) -> bool {
        self.duration > 0.0 && now < self.start_time + self.duration
    }
}

/// The live totem in a 1-based slot; expired and empty slots read as `None`.
pub fn active_totem(state: &LuaState, slot: usize) -> LuaResult<Option<Totem>> {
    let sim = borrow_state(state)?;
    let totem = slot
        .checked_sub(1)
        .and_then(|slot| sim.totem_slots.get(slot))
        .and_then(|slot| slot.as_ref());
    let now = sim.clock_elapsed().as_secs_f64();
    Ok(totem.filter(|totem| totem.is_active_at(now)).cloned())
}

// VERIFIED R88h227: Forever icon and tooltip share the occupied-slot timer.
// VERIFIED R88h227: the Forever time-left getter uses (raw end - now) / rate.
// Millisecond conversion and rounding below remain INFERRED.
pub fn remaining_milliseconds(totem: &Totem, now_ms: u32) -> LuaResult<u32> {
    let rate = totem.mod_rate as f32;
    if !rate.is_finite() || rate <= 0.0 {
        return Err(rilua::runtime_error(
            "GetTotem: supplied mod_rate must be finite and positive; native invalid-rate behavior is unknown",
        ));
    }
    // Host state exposes seconds; native storage is unsigned milliseconds.
    let start = emulated_nearest_even_milliseconds(totem.start_time * 1000.0)?;
    let duration = emulated_nearest_even_milliseconds(totem.duration * 1000.0)?;
    let end = start.wrapping_add(duration);
    if end == 0 || now_ms.wrapping_sub(end) as i32 >= 0 {
        return Ok(0);
    }
    let remaining = end.wrapping_sub(now_ms) as f32 / rate;
    emulated_nearest_even_milliseconds(f64::from(remaining))
}

/// EMULATED: nearest-even is the inferred default FP control, not live-state proof.
/// Also converts host-supplied seconds to the native millisecond storage domain.
/// Unsupported host inputs fail explicitly rather than clamp or become expiry.
fn emulated_nearest_even_milliseconds(value: f64) -> LuaResult<u32> {
    let rounded = value.round_ties_even();
    if !value.is_finite() || value < 0.0 || rounded > f64::from(u32::MAX) {
        return Err(rilua::runtime_error(
            "GetTotem: supplied time is outside the modeled unsigned millisecond domain",
        ));
    }
    Ok(rounded as u32)
}
