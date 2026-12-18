//! Duration timing and bounded secret-access policy; native-unverified choices are in the spec.
use super::install_method;
use crate::lua_api::methods::{borrow_state, create_table, table_get, table_set};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::table_security::{is_secret_value, unwrap_secret, wrap_secret};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

// Negative slots leave the existing identity at slot zero and custom fields intact.
const START: i64 = -1;
const BASE_DURATION: i64 = -2;
const RATE: i64 = -3;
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
    start: f64,
    base: f64,
    rate: f64,
}

impl Timing {
    fn span(self) -> f64 {
        self.base / self.rate
    }

    fn end(self) -> f64 {
        self.start + self.span()
    }
}

fn read_slot(state: &LuaState, object: Val, slot: i64) -> Val {
    slots_get(state, object, slot)
}

fn read_slots(state: &LuaState, object: Val) -> [Val; 3] {
    [START, BASE_DURATION, RATE].map(|slot| read_slot(state, object, slot))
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

fn read_timing(state: &LuaState, object: Val) -> LuaResult<Timing> {
    Ok(Timing {
        start: read_number(state, object, START)?,
        base: read_number(state, object, BASE_DURATION)?,
        rate: read_number(state, object, RATE)?,
    })
}

/// Read timing for a Rust widget sink, never for return to Lua.
pub(super) fn read_widget_timing(state: &LuaState, object: Val) -> LuaResult<[f64; 3]> {
    let read_number = |slot| match read_slot(state, object, slot) {
        Val::Num(value) => Ok(value),
        secret => rilua::table_security::inspect_host_secret_number(state, secret, Ok),
    };
    let rate = read_number(RATE)?;
    let span = read_number(BASE_DURATION)? / rate;
    Ok([read_number(START)?, span, rate])
}

fn write_slots(state: &mut LuaState, object: Val, values: [Val; 3]) -> LuaResult<()> {
    let slots =
        slots_ref(state, object).ok_or_else(|| rilua::runtime_error("invalid duration object"))?;
    let table = state
        .gc
        .tables
        .get_mut(slots)
        .ok_or_else(|| rilua::runtime_error("duration object has been collected"))?;
    for (slot, value) in [START, BASE_DURATION, RATE].into_iter().zip(values) {
        table.raw_set(Val::Num(slot as f64), value, &state.gc.string_arena)?;
    }
    state.gc.barrier_back(slots);
    Ok(())
}

fn write_protected_slots(
    state: &mut LuaState,
    object: Val,
    mut values: [Val; 3],
    secret: bool,
) -> LuaResult<()> {
    let previous_top = state.top;
    if secret {
        for value in &mut values {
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
    let values = [timing.start, timing.base, timing.rate].map(Val::Num);
    write_protected_slots(state, object, values, secret)
}

pub(super) fn initialize(state: &mut LuaState, object: Val) {
    write_timing(
        state,
        object,
        Timing {
            start: 0.0,
            base: 0.0,
            rate: 1.0,
        },
        false,
    )
    .expect("new duration table accepts its numeric timing slots");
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
    let duration_is_valid = timing.base.is_finite() && timing.base >= 0.0;
    let rate_is_valid = timing.rate.is_finite() && timing.rate > 0.0;
    if !duration_is_valid || !rate_is_valid {
        return Err(rilua::runtime_error(
            "duration must be nonnegative and rate must be positive and finite",
        ));
    }
    let endpoints_are_finite =
        timing.start.is_finite() && timing.span().is_finite() && timing.end().is_finite();
    if !endpoints_are_finite {
        return Err(rilua::runtime_error("duration endpoints must be finite"));
    }
    Ok(timing)
}

fn set_time(state: &mut LuaState, from_end: bool) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    require_secret_access(state, object)?;
    let endpoint = finite_arg(state, 2, None)?;
    let base = finite_arg(state, 3, None)?;
    let rate = finite_arg(state, 4, Some(1.0))?;
    let start = if from_end {
        endpoint - base / rate
    } else {
        endpoint
    };
    let timing = validate(Timing { start, base, rate })?;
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
        start,
        base: end - start,
        rate: 1.0,
    })?;
    let secret = configuration_is_secret(state, object, 3);
    write_timing(state, object, timing, secret)?;
    Ok(0)
}

fn reset(state: &mut LuaState, defaults: bool) -> LuaResult<u32> {
    let object = stack_val(state, 1);
    require_secret_access(state, object)?;
    let secret = !defaults && has_secret_values(state, object);
    write_timing(
        state,
        object,
        Timing {
            start: 0.0,
            base: 0.0,
            rate: 1.0,
        },
        secret,
    )?;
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

fn time_scale(timing: Timing, modifier: i32) -> LuaResult<f64> {
    match modifier {
        0 => Ok(1.0),
        1 => Ok(timing.rate),
        _ => Err(rilua::runtime_error("unknown DurationTimeModifier")),
    }
}

fn duration_value(
    state: &mut LuaState,
    object: Val,
    timing: Timing,
    query: Query,
    modifier: i32,
) -> LuaResult<f64> {
    let scale = time_scale(timing, modifier)?;
    let span = timing.span();
    if matches!(query, Query::Total) {
        return Ok(span * scale);
    }
    let elapsed = (clock_time(state, object)? - timing.start).clamp(0.0, span);
    let duration = if matches!(query, Query::Elapsed | Query::ElapsedPercent) {
        elapsed
    } else {
        span - elapsed
    };
    if matches!(query, Query::ElapsedPercent | Query::RemainingPercent) {
        let zero_elapsed =
            cfg!(feature = "retail-12-0-5") && matches!(query, Query::ElapsedPercent);
        return Ok(if span > 0.0 {
            duration / span
        } else if zero_elapsed {
            1.0
        } else {
            0.0
        });
    }
    Ok(duration * scale)
}

fn authenticate_activity_modifier(state: &LuaState) -> LuaResult<()> {
    crate::c_api::duration_clock::authenticate_arguments(state)?;
    let modifier = unwrap_secret(state, stack_val(state, 2))?;
    // INFERRED: nil acts as omitted/default RealTime; the cache declares nonnil with a default.
    match modifier {
        Val::Nil | Val::Num(0.0) | Val::Num(1.0) => Ok(()),
        _ => Err(rilua::runtime_error("unknown DurationTimeModifier")),
    }
}

fn query(state: &mut LuaState, kind: Query) -> LuaResult<u32> {
    if matches!(kind, Query::Started | Query::Active)
        || (cfg!(feature = "retail-12-0-7") && matches!(kind, Query::Expired))
    {
        authenticate_activity_modifier(state)?;
    }
    let object = stack_val(state, 1);
    let modifier = match kind {
        Query::Total
        | Query::Elapsed
        | Query::Remaining
        | Query::ElapsedPercent
        | Query::RemainingPercent => Option::<i32>::from_stack(state, 2)?.unwrap_or(0),
        _ => 0,
    };
    let value = read_query_value(state, object, kind, modifier)?;
    state.push(value);
    Ok(1)
}

/// Read timing and the bound clock without resolving replaceable Lua methods.
pub(crate) fn read_query_value(
    state: &mut LuaState,
    object: Val,
    kind: Query,
    modifier: i32,
) -> LuaResult<Val> {
    let timing = read_timing(state, object)?;
    let value = match kind {
        Query::Start => Val::Num(timing.start),
        Query::End => Val::Num(timing.end()),
        Query::Rate => Val::Num(timing.rate),
        Query::Clock => Val::Num(clock_time(state, object)?),
        Query::Zero => Val::Bool(timing.base == 0.0),
        Query::Started => {
            Val::Bool(timing.base > 0.0 && clock_time(state, object)? >= timing.start)
        }
        Query::Expired => {
            let expired = if timing.base == 0.0 {
                // INFERRED: zero span is fully elapsed on Retail 12.0.5+, independent of clock/start.
                cfg!(feature = "retail-12-0-5")
            } else {
                clock_time(state, object)? >= timing.end()
            };
            Val::Bool(expired)
        }
        Query::Active => {
            let now = clock_time(state, object)?;
            Val::Bool(timing.base > 0.0 && now >= timing.start && now < timing.end())
        }
        _ => Val::Num(duration_value(state, object, timing, kind, modifier)?),
    };
    Ok(value)
}

fn evaluate_with_curve(state: &mut LuaState, getter: &str) -> LuaResult<u32> {
    use crate::lua_api::methods::{call_function_state, create_string};
    let object = super::require_duration(state, 1)?;
    let curve = stack_val(state, 2);
    let modifier = stack_val(state, 3);
    let key = create_string(state, getter);
    let method = state.gettable(object, key)?;
    let value = call_function_state(state, method, &[object, modifier])?;
    let Val::Num(value) = value else {
        return Err(rilua::runtime_error("duration query must return a number"));
    };
    let result = crate::c_api::c_curve_util::evaluate_curve_value(state, curve, value)?;
    state.push(result);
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
            evaluate_with_curve(s, "GetElapsedDuration")
        }),
        ("EvaluateRemainingDuration", |s| {
            evaluate_with_curve(s, "GetRemainingDuration")
        }),
        ("EvaluateTotalDuration", |s| {
            evaluate_with_curve(s, "GetTotalDuration")
        }),
        ("EvaluateElapsedPercent", |s| {
            evaluate_with_curve(s, "GetElapsedPercent")
        }),
        ("EvaluateRemainingPercent", |s| {
            evaluate_with_curve(s, "GetRemainingPercent")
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
        assert_slot_values(&env, "d", [20.0, 30.0, 1.0], true);
        assert_slot_values(&env, "copy", [20.0, 30.0, 1.0], true);
        assert_slot_values(&env, "assigned", [20.0, 30.0, 1.0], true);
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
        assert_slot_values(&env, "copy", [20.0, 30.0, 1.0], true);
        assert_slot_values(&env, "assigned", [20.0, 30.0, 1.0], true);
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
            "d:SetTimeFromStart(secretwrap(10, 20, 0))",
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
            "assert(d:GetStartTime() == 20 and d:GetTotalDuration() == 15 and d:GetModRate() == 2)",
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
            "assert(d:GetStartTime() == 20 and d:GetTotalDuration() == 15)",
        );
    }
}
