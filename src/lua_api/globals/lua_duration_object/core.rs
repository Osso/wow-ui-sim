//! Duration timing and bounded secret-access policy; native-unverified choices are in the spec.
use super::install_method;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::unit_secret_predicates::{hide_result, secret_copy};
use crate::lua_api::methods::{borrow_state, create_table, table_get, table_set};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::table_security::{is_secret_value, unwrap_secret, wrap_secret};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

// Negative slots leave the existing identity at slot zero and custom fields intact.
// Timing is stored unscaled: the configured endpoint (the start, or the end of an end-set
// object), the duration, the rate and which endpoint it is.
const ENDPOINT: i64 = -1;
const DURATION: i64 = -2;
const RATE: i64 = -3;
const FROM_END: i64 = -4;
const TIMING_SLOTS: [i64; 4] = [ENDPOINT, DURATION, RATE, FROM_END];
/// The leading numeric slots can be secret. `FROM_END` is a plain boolean.
const SECRET_SLOTS: usize = 3;
/// Clients that stop the start of an end-set object at 0. VERIFIED on Retail, PTR and Forever;
/// Mists has no limit (answer 222 A2). INFERRED: the other Classic clients follow Mists.
const CLAMPS_END_SET_START: bool = matches!(
    ACTIVE,
    ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
);
/// Clients where the elapsed fraction of a zero span is 1. VERIFIED on Retail, PTR, Forever and
/// Mists (answer 222 A2). The other Classic clients keep the simulator's 0.
const ZERO_SPAN_IS_ELAPSED: bool = !matches!(
    ACTIVE,
    ClientProfile::Wrath | ClientProfile::Era | ClientProfile::Anniversary
);
// Private env key for the internal timing table; Lua cannot construct this key.
const SLOTS_KEY: usize = 0x5A17_D07A_7100_0001;

fn slots_ref(state: &LuaState, object: Val) -> Option<GcRef<Table>> {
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

fn slots_value(state: &LuaState, object: Val) -> Val {
    slots_ref(state, object).map(Val::Table).unwrap_or(Val::Nil)
}

pub(super) fn attach_slots(state: &mut LuaState, object: Val) -> LuaResult<Val> {
    let slots = create_table(state);
    let env = crate::c_api::luaobject::object_env(state, object)
        .ok_or_else(|| rilua::runtime_error("duration object has no fields table"))?;
    if let Some(table) = state.gc.tables.get_mut(env) {
        table.raw_set(Val::LightUserdata(SLOTS_KEY), slots, &state.gc.string_arena)?;
    }
    state.gc.barrier_back(env);
    Ok(slots)
}

fn slots_get(state: &LuaState, object: Val, slot: i64) -> Val {
    slots_ref(state, object)
        .and_then(|slots| state.gc.tables.get(slots))
        .map(|table| table.get_int(slot))
        .unwrap_or(Val::Nil)
}

#[derive(Clone, Copy)]
struct Timing {
    endpoint: f64,
    duration: f64,
    rate: f64,
    from_end: bool,
}

/// The interval that one duration time modifier reads.
#[derive(Clone, Copy)]
struct Span {
    start: f64,
    total: f64,
    end: f64,
}

impl Span {
    fn remaining(self, now: f64) -> f64 {
        if now >= self.end {
            0.0
        } else {
            self.total.min(self.end - now)
        }
    }
}

impl Timing {
    const UNSET: Self = Self {
        endpoint: 0.0,
        duration: 0.0,
        rate: 1.0,
        from_end: false,
    };

    fn span(self, modifier: i32) -> LuaResult<Span> {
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
    fn real_span(self) -> Span {
        self.span_over(self.duration)
    }

    /// `BaseTime`: the duration divided by the rate. A stored rate of 0 counts as 1.
    fn base_span(self) -> Span {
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

fn read_slot(state: &LuaState, object: Val, slot: i64) -> Val {
    slots_get(state, object, slot)
}

fn read_slots(state: &LuaState, object: Val) -> [Val; 4] {
    TIMING_SLOTS.map(|slot| read_slot(state, object, slot))
}

pub(super) fn has_secret_values(state: &LuaState, object: Val) -> bool {
    read_slots(state, object)
        .into_iter()
        .any(|value| is_secret_value(state, value))
}

pub(super) fn require_secret_access(state: &LuaState, object: Val) -> LuaResult<()> {
    for value in read_slots(state, object) {
        unwrap_secret(state, value)?;
    }
    Ok(())
}

fn read_number(state: &LuaState, object: Val, slot: i64) -> LuaResult<f64> {
    match unwrap_secret(state, read_slot(state, object, slot))? {
        Val::Num(value) => Ok(value),
        _ => Ok(0.0),
    }
}

fn read_from_end(state: &LuaState, object: Val) -> bool {
    read_slot(state, object, FROM_END) == Val::Bool(true)
}

fn read_timing(state: &LuaState, object: Val) -> LuaResult<Timing> {
    Ok(Timing {
        endpoint: read_number(state, object, ENDPOINT)?,
        duration: read_number(state, object, DURATION)?,
        rate: read_number(state, object, RATE)?,
        from_end: read_from_end(state, object),
    })
}

/// The timing without an access check: a caller never returns it to Lua without a secret wrapper.
fn inspect_timing(state: &LuaState, object: Val) -> LuaResult<Timing> {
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

fn write_slots(state: &mut LuaState, object: Val, values: [Val; 4]) -> LuaResult<()> {
    let slots =
        slots_ref(state, object).ok_or_else(|| rilua::runtime_error("invalid duration object"))?;
    let table = state
        .gc
        .tables
        .get_mut(slots)
        .ok_or_else(|| rilua::runtime_error("duration object has been collected"))?;
    for (slot, value) in TIMING_SLOTS.into_iter().zip(values) {
        table.raw_set(Val::Num(slot as f64), value, &state.gc.string_arena)?;
    }
    state.gc.barrier_back(slots);
    Ok(())
}

fn write_protected_slots(
    state: &mut LuaState,
    object: Val,
    mut values: [Val; 4],
    secret: bool,
) -> LuaResult<()> {
    let previous_top = state.top;
    if secret {
        for value in &mut values[..SECRET_SLOTS] {
            *value = wrap_secret(state, *value)?;
            // Root each allocation before wrapping the next timing component.
            state.push(*value);
        }
    }
    let result = write_slots(state, object, values);
    state.top = previous_top;
    result
}

fn write_timing(state: &mut LuaState, object: Val, timing: Timing, secret: bool) -> LuaResult<()> {
    let values = [
        Val::Num(timing.endpoint),
        Val::Num(timing.duration),
        Val::Num(timing.rate),
        Val::Bool(timing.from_end),
    ];
    write_protected_slots(state, object, values, secret)
}

pub(super) fn initialize(state: &mut LuaState, object: Val) {
    write_timing(state, object, Timing::UNSET, false)
        .expect("new duration table accepts its timing slots");
}

pub(super) fn read_clock_binding(state: &mut LuaState, object: Val) -> Val {
    table_get(state, slots_value(state, object), "clock")
}

pub(super) fn write_clock_binding(state: &mut LuaState, object: Val, clock: Val) {
    table_set(state, slots_value(state, object), "clock", clock);
}

pub(super) fn copy_state(state: &mut LuaState, source: Val, target: Val) -> LuaResult<()> {
    let values = read_slots(state, source);
    let source_slots = slots_value(state, source);
    let clock = table_get(state, source_slots, "clock");
    write_slots(state, target, values)?;
    table_set(state, slots_value(state, target), "clock", clock);
    Ok(())
}

pub(super) fn assign_state(state: &mut LuaState, source: Val, target: Val) -> LuaResult<()> {
    require_secret_access(state, source)?;
    require_secret_access(state, target)?;
    let secret = has_secret_values(state, source) || has_secret_values(state, target);
    let values = read_slots(state, source);
    let source_slots = slots_value(state, source);
    let clock = table_get(state, source_slots, "clock");
    write_protected_slots(state, target, values, secret)?;
    table_set(state, slots_value(state, target), "clock", clock);
    Ok(())
}

pub(super) fn current_time(state: &LuaState) -> LuaResult<f64> {
    Ok(borrow_state(state)?.clock_elapsed().as_secs_f64())
}

fn clock_time(state: &mut LuaState, object: Val) -> LuaResult<f64> {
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

fn finite_arg(state: &LuaState, index: i32, default: Option<f64>) -> LuaResult<f64> {
    let value = unwrap_secret(state, stack_val(state, index))?;
    let number = match (value, default) {
        (Val::Num(number), _) => number,
        (Val::Nil, Some(default)) => default,
        _ => {
            return Err(rilua::runtime_error(format!(
                "expected number, got {} at argument {index}",
                value.type_name()
            )));
        }
    };
    if !number.is_finite() {
        return Err(rilua::runtime_error("duration argument must be finite"));
    }
    Ok(number)
}

fn configuration_is_secret(state: &LuaState, object: Val, last_argument: i32) -> bool {
    has_secret_values(state, object)
        || (2..=last_argument).any(|index| is_secret_value(state, stack_val(state, index)))
}

fn validate(timing: Timing) -> LuaResult<Timing> {
    let duration_is_valid = timing.duration.is_finite() && timing.duration >= 0.0;
    // A rate of 0 is stored (answer 222 A1). Native negative rates are unknown.
    let rate_is_valid = timing.rate.is_finite() && timing.rate >= 0.0;
    if !duration_is_valid || !rate_is_valid {
        return Err(rilua::runtime_error(
            "duration and rate must be nonnegative and finite",
        ));
    }
    let endpoints_are_finite = [timing.real_span(), timing.base_span()]
        .iter()
        .all(|span| span.start.is_finite() && span.total.is_finite() && span.end.is_finite());
    if !endpoints_are_finite {
        return Err(rilua::runtime_error("duration endpoints must be finite"));
    }
    Ok(timing)
}

fn set_time(state: &mut LuaState, from_end: bool) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    require_secret_access(state, object)?;
    let endpoint = finite_arg(state, 2, None)?;
    let duration = finite_arg(state, 3, None)?;
    let rate = finite_arg(state, 4, Some(1.0))?;
    let timing = validate(Timing {
        endpoint,
        duration,
        rate,
        from_end,
    })?;
    let secret = configuration_is_secret(state, object, 4);
    write_timing(state, object, timing, secret)?;
    Ok(0)
}

fn set_span(state: &mut LuaState) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    require_secret_access(state, object)?;
    let start = finite_arg(state, 2, None)?;
    let end = finite_arg(state, 3, None)?;
    let timing = validate(Timing {
        endpoint: start,
        duration: end - start,
        rate: 1.0,
        from_end: false,
    })?;
    let secret = configuration_is_secret(state, object, 3);
    write_timing(state, object, timing, secret)?;
    Ok(0)
}

fn reset(state: &mut LuaState, defaults: bool) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    require_secret_access(state, object)?;
    let secret = !defaults && has_secret_values(state, object);
    write_timing(state, object, Timing::UNSET, secret)?;
    if defaults {
        table_set(state, slots_value(state, object), "clock", Val::Nil);
    }
    Ok(0)
}

#[derive(Clone, Copy)]
pub(crate) enum Query {
    Start,
    End,
    Total,
    Elapsed,
    Remaining,
    ElapsedPercent,
    RemainingPercent,
    Rate,
    Clock,
    Zero,
    Started,
    Expired,
    Active,
}

fn duration_value(
    state: &mut LuaState,
    object: Val,
    timing: Timing,
    query: Query,
    modifier: i32,
) -> LuaResult<f64> {
    let span = timing.span(modifier)?;
    if matches!(query, Query::Total) {
        return Ok(span.total);
    }
    let remaining = span.remaining(clock_time(state, object)?);
    let value = if matches!(query, Query::Elapsed | Query::ElapsedPercent) {
        span.total - remaining
    } else {
        remaining
    };
    if !matches!(query, Query::ElapsedPercent | Query::RemainingPercent) {
        return Ok(value);
    }
    if span.total > 0.0 {
        return Ok(value / span.total);
    }
    let is_elapsed = ZERO_SPAN_IS_ELAPSED && matches!(query, Query::ElapsedPercent);
    Ok(if is_elapsed { 1.0 } else { 0.0 })
}

/// `HasStarted`, `HasExpired` and `IsActive` compare with the span of their own modifier.
fn predicate_value(
    state: &mut LuaState,
    object: Val,
    timing: Timing,
    query: Query,
    modifier: i32,
) -> LuaResult<bool> {
    let span = timing.span(modifier)?;
    let has_span = timing.duration > 0.0;
    Ok(match query {
        Query::Started => has_span && clock_time(state, object)? >= span.start,
        // INFERRED: zero span is fully elapsed on Retail 12.0.5+, independent of clock/start.
        Query::Expired if !has_span => cfg!(feature = "retail-12-0-5"),
        Query::Expired => clock_time(state, object)? >= span.end,
        _ => {
            let now = clock_time(state, object)?;
            has_span && now >= span.start && now < span.end
        }
    })
}

fn read_activity_modifier(state: &LuaState) -> LuaResult<i32> {
    crate::c_api::duration_clock::authenticate_arguments(state)?;
    let modifier = unwrap_secret(state, stack_val(state, 2))?;
    // INFERRED: nil acts as omitted/default RealTime; the cache declares nonnil with a default.
    match modifier {
        Val::Nil | Val::Num(0.0) => Ok(0),
        Val::Num(1.0) => Ok(1),
        _ => Err(rilua::runtime_error("unknown DurationTimeModifier")),
    }
}

fn query(state: &mut LuaState, kind: Query) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    let modifier = match kind {
        Query::Started | Query::Active | Query::Expired => read_activity_modifier(state)?,
        Query::Start
        | Query::End
        | Query::Total
        | Query::Elapsed
        | Query::Remaining
        | Query::ElapsedPercent
        | Query::RemainingPercent => Option::<i32>::from_stack(state, 2)?.unwrap_or(0),
        _ => 0,
    };
    let timing = inspect_timing(state, object)?;
    let value = timing_value(state, object, timing, kind, modifier)?;
    let value = if hides_timing(state, object) {
        secret_copy(state, value)
    } else {
        value
    };
    state.push(value);
    Ok(1)
}

#[cfg(feature = "player-cast-durations")]
pub(super) fn hide_timing(state: &mut LuaState, object: Val) -> LuaResult<()> {
    let timing = inspect_timing(state, object)?;
    write_timing(state, object, timing, true)
}

/// A caller that may not read secrets gets secret results (Blizzard's notes to 12.0.0, December 10).
fn hides_timing(state: &LuaState, object: Val) -> bool {
    has_secret_values(state, object) && !rilua::table_security::can_access_secrets(state)
}

/// Read timing and the bound clock without resolving replaceable Lua methods.
pub(crate) fn read_query_value(
    state: &mut LuaState,
    object: Val,
    kind: Query,
    modifier: i32,
) -> LuaResult<Val> {
    let timing = read_timing(state, object)?;
    timing_value(state, object, timing, kind, modifier)
}

/// A duration for `Evaluate*` and `Format*`, which hide their own result.
pub(super) fn inspect_duration(
    state: &mut LuaState,
    object: Val,
    kind: Query,
    modifier: i32,
) -> LuaResult<f64> {
    let timing = inspect_timing(state, object)?;
    duration_value(state, object, timing, kind, modifier)
}

fn timing_value(
    state: &mut LuaState,
    object: Val,
    timing: Timing,
    kind: Query,
    modifier: i32,
) -> LuaResult<Val> {
    let value = match kind {
        Query::Start => Val::Num(timing.span(modifier)?.start),
        Query::End => Val::Num(timing.span(modifier)?.end),
        Query::Rate => Val::Num(timing.rate),
        Query::Clock => Val::Num(clock_time(state, object)?),
        Query::Zero => Val::Bool(timing.duration == 0.0),
        Query::Started | Query::Expired | Query::Active => {
            Val::Bool(predicate_value(state, object, timing, kind, modifier)?)
        }
        _ => Val::Num(duration_value(state, object, timing, kind, modifier)?),
    };
    Ok(value)
}

fn evaluate_with_curve(state: &mut LuaState, kind: Query) -> LuaResult<u32> {
    let object = super::require_duration(state, 1)?;
    let curve = stack_val(state, 2);
    let modifier = Option::<i32>::from_stack(state, 3)?.unwrap_or(0);
    let value = inspect_duration(state, object, kind, modifier)?;
    let result = crate::c_api::c_curve_util::evaluate_curve_value(state, curve, value)?;
    state.push(result);
    if hides_timing(state, object) {
        hide_result(state, state.top - 1);
    }
    Ok(1)
}

pub(super) fn register(state: &mut LuaState, methods: Val) {
    let methods_to_install: &[(&str, rilua::RustFn)] = &[
        ("SetTimeFromStart", |s| set_time(s, false)),
        ("SetTimeFromEnd", |s| set_time(s, true)),
        ("SetTimeSpan", set_span),
        ("Reset", |s| reset(s, false)),
        ("SetToDefaults", |s| reset(s, true)),
        ("GetStartTime", |s| query(s, Query::Start)),
        ("GetEndTime", |s| query(s, Query::End)),
        ("GetTotalDuration", |s| query(s, Query::Total)),
        ("GetElapsedDuration", |s| query(s, Query::Elapsed)),
        ("GetRemainingDuration", |s| query(s, Query::Remaining)),
        ("GetElapsedPercent", |s| query(s, Query::ElapsedPercent)),
        ("GetRemainingPercent", |s| query(s, Query::RemainingPercent)),
        ("EvaluateElapsedDuration", |s| {
            evaluate_with_curve(s, Query::Elapsed)
        }),
        ("EvaluateRemainingDuration", |s| {
            evaluate_with_curve(s, Query::Remaining)
        }),
        ("EvaluateTotalDuration", |s| {
            evaluate_with_curve(s, Query::Total)
        }),
        ("EvaluateElapsedPercent", |s| {
            evaluate_with_curve(s, Query::ElapsedPercent)
        }),
        ("EvaluateRemainingPercent", |s| {
            evaluate_with_curve(s, Query::RemainingPercent)
        }),
        ("GetModRate", |s| query(s, Query::Rate)),
        ("GetClockTime", |s| query(s, Query::Clock)),
        ("IsZero", |s| query(s, Query::Zero)),
        ("HasStarted", |s| query(s, Query::Started)),
        ("HasExpired", |s| query(s, Query::Expired)),
        ("IsActive", |s| query(s, Query::Active)),
    ];
    for &(name, function) in methods_to_install {
        install_method(state, methods, name, name, function);
    }
}

#[cfg(all(test, feature = "client-wowforever"))]
mod tests {
    use super::read_slots;
    use crate::lua_api::WowLuaEnv;
    use rilua::table_security::{is_secret_value, unwrap_secret};
    use rilua::{LuaApiMut, Val};

    fn run(env: &WowLuaEnv, code: &str) {
        env.exec(code).unwrap();
    }

    fn assert_slot_values(env: &WowLuaEnv, name: &str, expected: [f64; 3], secret: bool) {
        let mut lua = env.lua.borrow_mut();
        let state = lua.state_mut();
        let duration = crate::c_api::global_val(state, name);
        let slots = read_slots(state, duration);
        for (slot, expected) in slots.into_iter().zip(expected) {
            assert_eq!(is_secret_value(state, slot), secret, "{name}: secrecy");
            let Ok(Val::Num(value)) = unwrap_secret(state, slot) else {
                panic!("{name}: expected numeric timing slot");
            };
            assert_eq!(value, expected, "{name}: timing value");
        }
    }

    #[test]
    fn duration_secret_timing_protects_each_slot() {
        let env = WowLuaEnv::new().unwrap();
        run(
            &env,
            "d = C_DurationUtil.CreateDuration(); d:SetTimeFromStart(secretwrap(20), 30, 1)",
        );
        assert_slot_values(&env, "d", [20.0, 30.0, 1.0], true);
    }

    #[test]
    fn duration_secret_timing_protects_each_slot_through_lifecycle() {
        let env = WowLuaEnv::new().unwrap();
        run(
            &env,
            "d = C_DurationUtil.CreateDuration(); d:SetClock(C_DurationUtil.CreateManualClock(25))",
        );
        run(&env, "d:SetTimeFromEnd(secretwrap(50, 30, nil))");
        run(
            &env,
            "copy = d:Copy(); assigned = C_DurationUtil.CreateDuration(); assigned:Assign(d)",
        );
        assert_slot_values(&env, "d", [50.0, 30.0, 1.0], true);
        assert_slot_values(&env, "copy", [50.0, 30.0, 1.0], true);
        assert_slot_values(&env, "assigned", [50.0, 30.0, 1.0], true);
        run(&env, "d:SetTimeFromStart(10, 20, 2)");
        assert_slot_values(&env, "d", [10.0, 20.0, 2.0], true);
        run(&env, "d:SetTimeSpan(secretwrap(12), 18)");
        assert_slot_values(&env, "d", [12.0, 6.0, 1.0], true);
        run(&env, "d:Reset()");
        assert_slot_values(&env, "d", [0.0, 0.0, 1.0], true);
        run(
            &env,
            "plain = C_DurationUtil.CreateDuration(); plain:SetTimeFromStart(3, 4); d:Assign(plain)",
        );
        assert_slot_values(&env, "d", [3.0, 4.0, 1.0], true);
        run(&env, "d:SetToDefaults()");
        assert_slot_values(&env, "d", [0.0, 0.0, 1.0], false);
        assert_slot_values(&env, "copy", [50.0, 30.0, 1.0], true);
        assert_slot_values(&env, "assigned", [50.0, 30.0, 1.0], true);
    }

    #[test]
    fn duration_secret_invalid_arguments_leave_each_slot_unchanged() {
        let env = WowLuaEnv::new().unwrap();
        run(
            &env,
            "d = C_DurationUtil.CreateDuration(); d:SetTimeFromStart(secretwrap(20, 30, 2))",
        );
        let invalid = [
            "d:SetTimeFromStart(newproxy(true), 2)",
            "d:SetTimeFromEnd(secretwrap(40, -1, 1))",
            "d:SetTimeFromStart(secretwrap(10, 20, -1))",
            "d:SetTimeFromStart(secretwrap(10, 20, math.huge))",
            "d:SetTimeFromEnd(secretwrap(0 / 0, 2, 1))",
            "d:SetTimeSpan(secretwrap(5, 4))",
            "d:SetTimeFromStart(10, 20, newproxy(true))",
        ];
        for expression in invalid {
            run(
                &env,
                &format!("assert(not pcall(function() {expression} end))"),
            );
            assert_slot_values(&env, "d", [20.0, 30.0, 2.0], true);
        }
        run(
            &env,
            "assert(d:GetStartTime() == 20 and d:GetTotalDuration() == 30 and d:GetModRate() == 2)",
        );
    }

    const TAINTED_REJECTIONS: &str = r#"
        plain = C_DurationUtil.CreateDuration()
        plain:SetTimeFromStart(2, 3)
        local wrapped = secretwrap(12)
        local function tainted()
            assert(not issecure())
            for _, mutate in ipairs({
                function() d:SetTimeFromStart(1, 2) end,
                function() d:SetTimeFromEnd(9, 2) end,
                function() d:SetTimeSpan(1, 2) end,
                function() plain:SetTimeFromStart(wrapped, 2) end,
                function() plain:Assign(d) end,
                function() d:Assign(plain) end,
                function() d:Reset() end,
                function() d:SetToDefaults() end,
                function() d:SetClock({time=30}) end,
            }) do
                assert(not pcall(mutate))
            end
            assert(not plain:HasSecretValues() and plain:GetStartTime() == 2)
        end
        debug.setobjecttaint(tainted, 'DurationCoreProbe')
        tainted()
    "#;

    #[test]
    fn duration_secret_tainted_rejections_leave_each_slot_unchanged() {
        let env = WowLuaEnv::new().unwrap();
        run(
            &env,
            "d = C_DurationUtil.CreateDuration(); d:SetTimeFromStart(secretwrap(20, 30, 2))",
        );
        run(&env, TAINTED_REJECTIONS);
        assert_slot_values(&env, "d", [20.0, 30.0, 2.0], true);
        assert_slot_values(&env, "plain", [2.0, 3.0, 1.0], false);
        run(
            &env,
            "assert(d:GetStartTime() == 20 and d:GetTotalDuration() == 30)",
        );
    }
}
