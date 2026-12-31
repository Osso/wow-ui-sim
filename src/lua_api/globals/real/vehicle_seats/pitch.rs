//! Vehicle pitch from supplied Vehicle row observations and elapsed time.

use super::{VehiclePitch, VehicleSeatState};
#[cfg(modern_retail_api)]
use crate::c_api::helpers::{checked, push_false, usage_number};
use crate::lua_api::globals::real::admin_fields as fields;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, table_get};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

const ENTER_API: &str = "A_Admin.EnterVehicle";
// VERIFIED (R88h229, Retail 70688): mask 64 of the Vehicle row selects row limits.
const USE_ROW_PITCH_LIMITS: u32 = 1 << 6;
const FIXED_PITCH_LIMIT: f64 = std::f32::consts::FRAC_PI_2 as f64;
const DEFAULT_STEP: f32 = 0.1;

impl VehiclePitch {
    fn limits(&self) -> (f64, f64) {
        if self.vehicle_flags & USE_ROW_PITCH_LIMITS != 0 {
            (self.row_minimum_radians, self.row_maximum_radians)
        } else {
            (-FIXED_PITCH_LIMIT, FIXED_PITCH_LIMIT)
        }
    }

    fn offset(&mut self, signed_radians: f64) -> Option<[Val; 2]> {
        let (minimum, maximum) = self.limits();
        let next = (self.radians + signed_radians).clamp(minimum, maximum);
        if next == self.radians {
            return None;
        }
        self.radians = next;
        let normalized = (next - minimum) / (maximum - minimum);
        Some([Val::Num(normalized), Val::Num(next)])
    }
}

pub(super) fn read_pitch(state: &mut LuaState, entry: Val) -> LuaResult<Option<VehiclePitch>> {
    let row = table_get(state, entry, "pitch");
    match row {
        Val::Nil => return Ok(None),
        Val::Table(_) => {}
        _ => return Err(runtime_error("A_Admin.EnterVehicle pitch must be a table")),
    }
    let pitch = VehiclePitch {
        radians: fields::finite(state, row, ENTER_API, "radians")?,
        vehicle_flags: fields::unsigned(state, row, ENTER_API, "flags")?,
        row_minimum_radians: fields::finite(state, row, ENTER_API, "minRadians")?,
        row_maximum_radians: fields::finite(state, row, ENTER_API, "maxRadians")?,
        radians_per_second: fields::positive(state, row, ENTER_API, "radiansPerSecond")?,
    };
    let (minimum, maximum) = pitch.limits();
    if minimum >= maximum || !(minimum..=maximum).contains(&pitch.radians) {
        return Err(runtime_error(
            "A_Admin.EnterVehicle pitch must be within ordered angle limits",
        ));
    }
    Ok(Some(pitch))
}

pub(super) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::vm::closure::RustFn;
    let bindings: [(&str, RustFn); 6] = [
        ("VehicleAimIncrement", |state| apply_step(state, 1.0)),
        ("VehicleAimDecrement", |state| apply_step(state, -1.0)),
        ("VehicleAimUpStart", |state| {
            set_held(state, |seats| seats.aim_up_held = true)
        }),
        ("VehicleAimUpStop", |state| {
            set_held(state, |seats| seats.aim_up_held = false)
        }),
        ("VehicleAimDownStart", |state| {
            set_held(state, |seats| seats.aim_down_held = true)
        }),
        ("VehicleAimDownStop", |state| {
            set_held(state, |seats| seats.aim_down_held = false)
        }),
    ];
    for (name, handler) in bindings {
        LuaApiMut::register_function(lua, name, handler)?;
    }
    #[cfg(not(vanilla_client_api))]
    LuaApiMut::register_function(lua, "IsVehicleAimAngleAdjustable", is_aim_angle_adjustable)?;
    #[cfg(modern_retail_api)]
    {
        LuaApiMut::register_function(lua, "VehicleAimRequestAngle", request_angle)?;
        // The modeled vehicles have no aim power: no value can be set, and it reads as 0 (INFERRED).
        LuaApiMut::register_function(lua, "IsVehicleAimPowerAdjustable", push_false::<()>)?;
        LuaApiMut::register_function(lua, "VehicleAimSetNormPower", checked::<()>)?;
        LuaApiMut::register_function(lua, "VehicleAimGetNormPower", |state| {
            state.push(Val::Num(0.0));
            Ok(1)
        })?;
    }
    #[cfg(feature = "client-wrath")]
    LuaApiMut::register_function(lua, "VehicleAimRequestNormAngle", request_normalized_angle)?;
    Ok(())
}

/// The client captures have this name except on Era. The Wrath MainMenuBar.lua shows the pitch
/// slider of the vehicle bar with it and calculates with the value (`VehicleMenuBar.lua:630`), so
/// Wrath gives 1 or nil.
#[cfg(not(vanilla_client_api))]
fn is_aim_angle_adjustable(state: &mut LuaState) -> LuaResult<u32> {
    let adjustable = borrow_state(state)?.vehicle_seats.pitch.is_some();
    state.push(match (cfg!(feature = "client-wrath"), adjustable) {
        (true, true) => Val::Num(1.0),
        (true, false) => Val::Nil,
        (false, _) => Val::Bool(adjustable),
    });
    Ok(1)
}

/// `VehicleAimRequestAngle(radians)`. VERIFIED (clean-room answer 651i): the vehicle comes before the
/// argument, so nothing is checked without one. INFERRED: the angle is that of the pitch.
#[cfg(modern_retail_api)]
fn request_angle(state: &mut LuaState) -> LuaResult<u32> {
    if borrow_state(state)?.vehicle_seats.pitch.is_none() {
        return Ok(0);
    }
    let radians = usage_number(state, 1, "Usage: VehicleAimRequestAngle(angle)")?;
    if radians.is_finite() {
        update_angle(state, |pitch| radians - pitch.radians)?;
    }
    Ok(0)
}

/// The pitch slider of the Wrath vehicle bar: 0 is the lowest angle and 1 the highest, as in the
/// first value of `VEHICLE_ANGLE_UPDATE`.
#[cfg(feature = "client-wrath")]
fn request_normalized_angle(state: &mut LuaState) -> LuaResult<u32> {
    let normalized = f64::from_stack(state, 1)?;
    if !normalized.is_finite() {
        return Err(runtime_error("vehicle pitch must be finite"));
    }
    update_angle(state, |pitch| {
        let (minimum, maximum) = pitch.limits();
        minimum + normalized * (maximum - minimum) - pitch.radians
    })?;
    Ok(0)
}

fn apply_step(state: &mut LuaState, sign: f64) -> LuaResult<u32> {
    let step = Option::<f32>::from_stack(state, 1)?.unwrap_or(DEFAULT_STEP);
    if !step.is_finite() {
        return Err(runtime_error("vehicle pitch step must be finite"));
    }
    update_angle(state, |_| f64::from(step) * sign)?;
    Ok(0)
}

fn set_held(state: &mut LuaState, change: impl FnOnce(&mut VehicleSeatState)) -> LuaResult<u32> {
    // Clean-room 2026-12-20 item 14: held VehicleAim verbs report their live Lua name. Mists
    // refuses an addon too (VERIFIED, answer 458); Era and Anniversary do not (wowless lists).
    if !cfg!(vanilla_client_api)
        && crate::lua_api::globals::real::protected_globals::refuse_tainted_caller(state)?
    {
        return Ok(0);
    }
    change(&mut borrow_state_mut(state)?.vehicle_seats);
    Ok(0)
}

fn update_angle(state: &mut LuaState, offset: impl FnOnce(&VehiclePitch) -> f64) -> LuaResult<()> {
    let update = borrow_state_mut(state)?
        .vehicle_seats
        .pitch
        .as_mut()
        .and_then(|pitch| {
            let radians = offset(pitch);
            pitch.offset(radians)
        });
    if let Some(args) = update {
        dispatch_event_now(state, "VEHICLE_ANGLE_UPDATE", &args)?;
    }
    Ok(())
}

pub(crate) fn tick(state: &mut LuaState, elapsed: f64) -> LuaResult<()> {
    let direction = {
        let sim = borrow_state(state)?;
        let seats = &sim.vehicle_seats;
        i32::from(seats.aim_up_held) - i32::from(seats.aim_down_held)
    };
    update_angle(state, |pitch| {
        f64::from(direction) * pitch.radians_per_second * elapsed
    })
}
