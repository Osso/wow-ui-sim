use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::table_get;
use rilua::table_security::is_secret_value;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

// Negative slots leave the existing identity at slot zero and custom fields intact.
// Timing is stored unscaled: the configured endpoint (the start, or the end of an end-set
// object), the duration, the rate and which endpoint it is.
pub const ENDPOINT: i64 = -1;
pub const DURATION: i64 = -2;
pub const RATE: i64 = -3;
const FROM_END: i64 = -4;
pub const TIMING_SLOTS: [i64; 4] = [ENDPOINT, DURATION, RATE, FROM_END];
/// Clients that stop the start of an end-set object at 0. VERIFIED on Retail, PTR and Forever;
/// Mists has no limit (answer 222 A2). INFERRED: the other Classic clients follow Mists.
const CLAMPS_END_SET_START: bool = matches!(
    ACTIVE,
    ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
);
/// Clients where the elapsed fraction of a zero span is 1. VERIFIED on Retail, PTR, Forever and
/// Mists (answer 222 A2). The other Classic clients keep the simulator's 0.
pub const ZERO_SPAN_IS_ELAPSED: bool = !matches!(
    ACTIVE,
    ClientProfile::Wrath | ClientProfile::Era | ClientProfile::Anniversary
);
// Private env key for the internal timing table; Lua cannot construct this key.
pub const SLOTS_KEY: usize = 0x5A17_D07A_7100_0001;

pub fn slots_ref(state: &LuaState, object: Val) -> Option<GcRef<Table>> {
    let env = crate::c_api::luaobject::object_env(state, object)?;
    match state
        .gc
        .tables
        .get(env)?
        .get(Val::LightUserdata(SLOTS_KEY), &state.gc.string_arena)
    {
        Val::Table(reference) => Some(reference),
        _ => None,
    }
}

pub fn slots_value(state: &LuaState, object: Val) -> Val {
    slots_ref(state, object).map(Val::Table).unwrap_or(Val::Nil)
}

fn slots_get(state: &LuaState, object: Val, slot: i64) -> Val {
    slots_ref(state, object)
        .and_then(|slots| state.gc.tables.get(slots))
        .map(|table| table.get_int(slot))
        .unwrap_or(Val::Nil)
}

#[derive(Clone, Copy)]
pub struct Timing {
    pub endpoint: f64,
    pub duration: f64,
    pub rate: f64,
    pub from_end: bool,
}

/// The interval that one duration time modifier reads.
#[derive(Clone, Copy)]
pub struct Span {
    pub start: f64,
    pub total: f64,
    pub end: f64,
}

impl Span {
    pub fn remaining(self, now: f64) -> f64 {
        if now >= self.end {
            0.0
        } else {
            self.total.min(self.end - now)
        }
    }
}

impl Timing {
    pub const UNSET: Self = Self {
        endpoint: 0.0,
        duration: 0.0,
        rate: 1.0,
        from_end: false,
    };

    pub fn span(self, modifier: i32) -> LuaResult<Span> {
        match modifier {
            0 => Ok(self.real_span()),
            1 => Ok(self.base_span()),
            _ => Err(rilua::runtime_error("unknown DurationTimeModifier")),
        }
    }

    /// The `RealTime` start as configured: below 0 for an end less than the duration.
    fn unlimited_start(self) -> f64 {
        if self.from_end {
            self.endpoint - self.duration
        } else {
            self.endpoint
        }
    }

    /// `RealTime`: the stored duration, independent of the rate.
    pub fn real_span(self) -> Span {
        self.span_over(self.duration)
    }

    /// `BaseTime`: the duration divided by the rate. A stored rate of 0 counts as 1.
    pub fn base_span(self) -> Span {
        let divisor = if self.rate == 0.0 { 1.0 } else { self.rate };
        self.span_over(self.duration / divisor)
    }

    fn span_over(self, total: f64) -> Span {
        if !self.from_end {
            let (start, end) = (self.endpoint, self.endpoint + total);
            return Span { start, total, end };
        }
        // Only the start has the limit; the end stays as configured (answer 223).
        let start = if CLAMPS_END_SET_START {
            (self.endpoint - total).max(0.0)
        } else {
            self.endpoint - total
        };
        let end = self.endpoint;
        Span { start, total, end }
    }
}

pub fn read_slot(state: &LuaState, object: Val, slot: i64) -> Val {
    slots_get(state, object, slot)
}

pub fn read_slots(state: &LuaState, object: Val) -> [Val; 4] {
    TIMING_SLOTS.map(|slot| read_slot(state, object, slot))
}

pub fn has_secret_values(state: &LuaState, object: Val) -> bool {
    read_slots(state, object)
        .into_iter()
        .any(|value| is_secret_value(state, value))
}

pub fn read_from_end(state: &LuaState, object: Val) -> bool {
    read_slot(state, object, FROM_END) == Val::Bool(true)
}

/// The timing without an access check: a caller never returns it to Lua without a secret wrapper.
pub fn inspect_timing(state: &LuaState, object: Val) -> LuaResult<Timing> {
    let read_number = |slot| match read_slot(state, object, slot) {
        Val::Num(value) => Ok(value),
        secret => rilua::table_security::inspect_host_secret_number(state, secret, Ok),
    };
    Ok(Timing {
        endpoint: read_number(ENDPOINT)?,
        duration: read_number(DURATION)?,
        rate: read_number(RATE)?,
        from_end: read_from_end(state, object),
    })
}

/// The elapsed `RealTime` fraction, 0 to 1, for a Rust widget sink, never for return to Lua.
pub(super) fn read_widget_elapsed_fraction(state: &mut LuaState, object: Val) -> LuaResult<f64> {
    let now = clock_time(state, object)?;
    let [start, duration, _] = read_widget_timing(state, object)?;
    if duration <= 0.0 {
        return Ok(if ZERO_SPAN_IS_ELAPSED { 1.0 } else { 0.0 });
    }
    Ok(((now - start) / duration).clamp(0.0, 1.0))
}

/// Read `RealTime` timing into a Rust widget sink, never for return to Lua. The start of an
/// end-set object has no limit here: the widget applies its own and keeps the end (answer 222 A3).
pub(super) fn read_widget_timing(state: &LuaState, object: Val) -> LuaResult<[f64; 3]> {
    let timing = inspect_timing(state, object)?;
    Ok([timing.unlimited_start(), timing.duration, timing.rate])
}

pub fn current_time(state: &LuaState) -> LuaResult<f64> {
    Ok(borrow_state(state)?.clock_elapsed().as_secs_f64())
}

pub fn clock_time(state: &mut LuaState, object: Val) -> LuaResult<f64> {
    match table_get(state, slots_value(state, object), "clock") {
        Val::Nil => current_time(state),
        clock => match read_clock_time(state, clock)? {
            Val::Num(time) if time.is_finite() => Ok(time),
            _ => Err(rilua::runtime_error(
                "duration clock must contain finite time",
            )),
        },
    }
}

fn read_clock_time(state: &mut LuaState, clock: Val) -> LuaResult<Val> {
    if let Some(time) = crate::c_api::duration_clock::manual_time(state, clock) {
        return Ok(Val::Num(time));
    }
    let key = state.gc.intern_string(b"time");
    state.gettable(clock, Val::Str(key))
}
