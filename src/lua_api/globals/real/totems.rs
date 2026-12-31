//! Host-supplied totem slots share one snapshot across info and duration queries.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::texture_result::push_texture;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

mod lifecycle;
pub(crate) mod multi_cast;
#[cfg(modern_retail_api)]
pub(crate) use lifecycle::active_totem_argument;
pub(crate) use lifecycle::{admin_set_totem, expire_totems};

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
    fn is_active_at(&self, now: f64) -> bool {
        self.duration > 0.0 && now < self.start_time + self.duration
    }
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetTotemInfo", get_totem_info)?;
    if cfg!(feature = "retail-12-0-5") || ACTIVE == ClientProfile::WowForever {
        LuaApiMut::register_function(lua, "GetNumTotemSlots", get_num_totem_slots)?;
    }
    #[cfg(feature = "totem-duration")]
    LuaApiMut::register_function(lua, "GetTotemDuration", get_totem_duration)?;
    multi_cast::register(lua)?;
    lifecycle::register(lua)
}

fn read_totem(state: &LuaState) -> LuaResult<Option<Totem>> {
    let slot = u32::from_stack(state, 1)? as usize;
    active_totem(state, slot)
}

/// The live totem in a 1-based slot; expired and empty slots read as `None`.
pub(crate) fn active_totem(state: &LuaState, slot: usize) -> LuaResult<Option<Totem>> {
    let sim = borrow_state(state)?;
    let totem = slot
        .checked_sub(1)
        .and_then(|slot| sim.totem_slots.get(slot))
        .and_then(|slot| slot.as_ref());
    let now = sim.clock_elapsed().as_secs_f64();
    Ok(totem.filter(|totem| totem.is_active_at(now)).cloned())
}

fn get_totem_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(totem) = read_totem(state)? else {
        state.push(Val::Bool(false));
        state.push(Val::Nil);
        state.push(Val::Num(0.0));
        state.push(Val::Num(0.0));
        state.push(Val::Nil);
        return Ok(5);
    };

    state.push(Val::Bool(true));
    let name = create_string(state, &totem.name);
    state.push(name);
    state.push(Val::Num(totem.start_time));
    state.push(Val::Num(totem.duration));
    push_texture(state, totem.icon);
    if ACTIVE == ClientProfile::WowForever {
        state.push(Val::Num(totem.mod_rate));
        state.push(Val::Num(f64::from(totem.spell_id)));
        return Ok(7);
    }
    Ok(5)
}

fn get_num_totem_slots(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.totem_slots.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

#[cfg(feature = "totem-duration")]
fn get_totem_duration(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: inactive/out-of-range slots have an empty duration object.
    let (start, duration, rate) = read_totem(state)?.map_or((0.0, 0.0, 1.0), |totem| {
        // VERIFIED R88h227: the Forever configuration forwards the raw times and rate.
        let rate = if ACTIVE == ClientProfile::WowForever {
            totem.mod_rate
        } else {
            1.0
        };
        (totem.start_time, totem.duration, rate)
    });
    crate::lua_api::globals::lua_duration_object::push_timed_duration_object_with_rate(
        state, start, duration, rate,
    )
}

// VERIFIED R88h227: Forever icon and tooltip share the occupied-slot timer.
// VERIFIED R88h227: the Forever time-left getter uses (raw end - now) / rate.
// Millisecond conversion and rounding below remain INFERRED.
pub(crate) fn remaining_milliseconds(totem: &Totem, now_ms: u32) -> LuaResult<u32> {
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
