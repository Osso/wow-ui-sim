//! Real engine tick -> library countdown text consumer, not API-only coverage.
//! Clock/modRate, attachment lifetime, gates, and output policy are simulator guesses.

use super::{cooldown_countdown_text, cooldown_remaining_seconds};
use std::time::{Duration, Instant};
use wow_ui_sim::lua_api::WowLuaEnv;

// A start of 0 sets nothing, so the cooldowns start at 1 and the clock is shifted.
const START: f64 = 1.0;

fn setup(code: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec("cooldown = CreateFrame('Cooldown', 'FormatterRenderCooldown'); cooldown:GetCountdownFontString()")
        .expect("real Cooldown with countdown child");
    env.exec(code)
        .expect("configure real formatter and cooldown");
    env
}

fn tick_at(env: &WowLuaEnv, seconds: f64) -> Option<String> {
    env.state().borrow_mut().start_time = Instant::now() - Duration::from_secs_f64(START + seconds);
    env.fire_on_update(0.125).expect("real engine tick");
    rendered_text(env, "FormatterRenderCooldown")
}

fn rendered_text(env: &WowLuaEnv, name: &str) -> Option<String> {
    let sim = env.state().borrow();
    let id = sim.widgets.get_id_by_name(name).unwrap();
    let cooldown = sim.widgets.get(id).unwrap();
    let remaining = cooldown_remaining_seconds(cooldown, sim.start_time.elapsed().as_secs_f64())?;
    cooldown_countdown_text(cooldown, remaining)
}

// Exact boundary assertions use a supplied clock, not wall-clock setup latency.
fn rendered_text_at(env: &WowLuaEnv, elapsed_seconds: f64) -> Option<String> {
    let sim = env.state().borrow();
    let id = sim
        .widgets
        .get_id_by_name("FormatterRenderCooldown")
        .unwrap();
    let cooldown = sim.widgets.get(id).unwrap();
    let remaining = cooldown_remaining_seconds(cooldown, START + elapsed_seconds)?;
    cooldown_countdown_text(cooldown, remaining)
}

#[test]
fn countdown_abbreviation_strictly_below_threshold_uses_minutes_seconds() {
    let env = setup("cooldown:SetCooldown(1, 91); cooldown:SetCountdownAbbrevThreshold(92)");
    assert_eq!(rendered_text_at(&env, 0.0).as_deref(), Some("1:31"));
}

#[test]
fn countdown_abbreviation_at_threshold_retains_default_whole_seconds() {
    let env = setup("cooldown:SetCooldown(1, 91); cooldown:SetCountdownAbbrevThreshold(91)");
    assert_eq!(rendered_text_at(&env, 0.0).as_deref(), Some("91"));
}

#[test]
fn countdown_abbreviation_above_threshold_retains_default_whole_seconds() {
    let env = setup("cooldown:SetCooldown(1, 91); cooldown:SetCountdownAbbrevThreshold(90)");
    assert_eq!(rendered_text_at(&env, 0.0).as_deref(), Some("91"));
}

#[test]
fn countdown_abbreviation_threshold_below_one_minute_disables_abbreviation() {
    let env = setup("cooldown:SetCooldown(1, 91); cooldown:SetCountdownAbbrevThreshold(59)");
    assert_eq!(rendered_text_at(&env, 0.0).as_deref(), Some("91"));
}

#[test]
fn countdown_abbreviation_threshold_above_one_hour_disables_abbreviation() {
    let env = setup("cooldown:SetCountdownAbbrevThreshold(3601); cooldown:SetCooldown(1, 91)");
    assert_eq!(rendered_text_at(&env, 0.0).as_deref(), Some("91"));
    env.exec("cooldown:SetCooldown(1, 4000)").unwrap();
    assert_eq!(rendered_text_at(&env, 0.0).as_deref(), Some("4000"));
}

#[test]
fn countdown_abbreviation_threshold_endpoints_enable_subminute_remaining() {
    let env = setup("cooldown:SetCooldown(1, 59); cooldown:SetCountdownAbbrevThreshold(60)");
    // The documented range applies to configuration, not remaining time.
    assert_eq!(rendered_text_at(&env, 0.0).as_deref(), Some("0:59"));
    env.exec("cooldown:SetCooldown(1, 3599); cooldown:SetCountdownAbbrevThreshold(3600)")
        .unwrap();
    assert_eq!(rendered_text_at(&env, 0.0).as_deref(), Some("59:59"));
}

#[test]
fn countdown_abbreviation_uses_existing_ceil_rounding_policy() {
    let env = setup("cooldown:SetCooldown(1, 90.25); cooldown:SetCountdownAbbrevThreshold(100)");
    // Inference: retain ceil, including carry into the next minute.
    assert_eq!(rendered_text_at(&env, 0.0).as_deref(), Some("1:31"));
    env.exec("cooldown:SetCooldown(1, 59.25)").unwrap();
    assert_eq!(rendered_text_at(&env, 0.0).as_deref(), Some("1:00"));
}

#[test]
fn countdown_abbreviation_observes_live_threshold_changes() {
    let env = setup("cooldown:SetCooldown(1, 91)");
    for (threshold, expected) in [
        (92, "1:31"),
        (91, "91"),
        (90, "91"),
        (59, "91"),
        (92, "1:31"),
        (3601, "91"),
        (0, "91"),
    ] {
        env.exec(&format!(
            "cooldown:SetCountdownAbbrevThreshold({threshold})"
        ))
        .unwrap();
        assert_eq!(
            rendered_text_at(&env, 0.0).as_deref(),
            Some(expected),
            "threshold {threshold}"
        );
    }
}

#[test]
fn countdown_threshold_controls_preserve_default_outputs() {
    let env = setup("cooldown:SetCooldown(1, 91); cooldown:SetCountdownMillisecondsThreshold(3)");
    assert_eq!(rendered_text_at(&env, 0.0).as_deref(), Some("91"));
    assert_eq!(rendered_text_at(&env, 88.6).as_deref(), Some("2.4"));
}

#[test]
fn countdown_abbreviation_custom_formatter_takes_precedence_until_clear() {
    let env = setup(
        r#"
        formatter = C_StringUtil.CreateAbbreviatedNumberFormatter()
        formatter:SetBreakpoints({{
            breakpoint = 1000, abbreviation = ' charges', abbreviationIsGlobal = false,
            significandDivisor = 100, fractionDivisor = 10,
        }})
        cooldown:SetCountdownFormatter(formatter)
        cooldown:SetCountdownAbbrevThreshold(2000)
        cooldown:SetCooldown(1, 1234.5)
        "#,
    );
    assert_eq!(tick_at(&env, 0.25).as_deref(), Some("1.2 charges"));
    env.exec("cooldown:SetCountdownAbbrevThreshold(60)")
        .unwrap();
    assert_eq!(tick_at(&env, 0.25).as_deref(), Some("1.2 charges"));
    env.exec("cooldown:SetCountdownAbbrevThreshold(2000); cooldown:SetCountdownFormatter(nil)")
        .unwrap();
    assert_eq!(rendered_text_at(&env, 0.25).as_deref(), Some("20:35"));
}

#[test]
fn countdown_minimum_duration_fractional_boundary_uses_total_milliseconds() {
    let env = setup("cooldown:SetCooldown(1, 91)");
    // VERIFIED (clean-room answer 221): the duration must be longer than the minimum.
    for (minimum_ms, expected) in [(90999.5, Some("91")), (91000.0, None), (91000.5, None)] {
        env.exec(&format!(
            "cooldown:SetMinimumCountdownDuration({minimum_ms})"
        ))
        .unwrap();
        assert_eq!(
            rendered_text_at(&env, 0.0).as_deref(),
            expected,
            "minimum {minimum_ms} ms"
        );
    }
}

/// VERIFIED (clean-room answer 221): 10 s at rate 2 counts from 5, one step each 2 s.
#[test]
fn countdown_number_and_minimum_duration_are_divided_by_the_mod_rate() {
    let env = setup("cooldown:SetCooldown(1, 10, 2)");
    for (elapsed, expected) in [
        (0.0, Some("5")),
        (1.9, Some("5")),
        (2.1, Some("4")),
        (9.9, Some("1")),
        (10.0, None),
    ] {
        let text = rendered_text_at(&env, elapsed);
        assert_eq!(text.as_deref(), expected, "after {elapsed} s");
    }
    env.exec("cooldown:SetCooldown(1, 4, 2)").unwrap();
    assert_eq!(rendered_text_at(&env, 0.0), None);
    env.exec("cooldown:SetCooldown(1, 4.5, 2)").unwrap();
    assert_eq!(rendered_text_at(&env, 0.0).as_deref(), Some("3"));
}

/// VERIFIED for Retail and Mists (clean-room answer 221), INFERRED for the others.
#[test]
fn countdown_shows_no_number_for_two_seconds_or_less_by_default() {
    let env = setup("cooldown:SetCooldown(1, 2)");
    assert_eq!(rendered_text_at(&env, 0.0), None);
    env.exec("cooldown:SetCooldown(1, 2.1)").unwrap();
    assert_eq!(rendered_text_at(&env, 0.0).as_deref(), Some("3"));
    env.exec("cooldown:SetCooldown(1, 2); cooldown:SetMinimumCountdownDuration(0)")
        .unwrap();
    assert_eq!(rendered_text_at(&env, 0.0).as_deref(), Some("2"));
}

#[test]
fn countdown_minimum_duration_eligibility_survives_remaining_time_ticks() {
    let env = setup("cooldown:SetCooldown(1, 91); cooldown:SetMinimumCountdownDuration(90999)");
    assert_eq!(tick_at(&env, 0.25).as_deref(), Some("91"));
    assert_eq!(tick_at(&env, 60.25).as_deref(), Some("31"));
    assert_eq!(tick_at(&env, 90.25).as_deref(), Some("1"));
    env.exec("cooldown:SetMinimumCountdownDuration(91000.5)")
        .unwrap();
    assert_eq!(tick_at(&env, 0.25), None);
    assert_eq!(tick_at(&env, 60.25), None);
    env.exec("cooldown:SetMinimumCountdownDuration(90999.5)")
        .unwrap();
    assert_eq!(tick_at(&env, 60.25).as_deref(), Some("31"));
    assert_eq!(tick_at(&env, 92.0), None);
}

#[test]
fn configured_renderer_curve_replaces_another_attachment_during_collection() {
    let env = setup(
        r#"
        other = CreateFrame('Cooldown', 'OtherFormatterRenderCooldown')
        other:GetCountdownFontString()
        local mutated = false
        local function replacement_curve(target)
            return function()
                if not mutated then
                    mutated = true
                    replacedName = target:GetName()
                    local replacement = C_StringUtil.CreateSecondsFormatter()
                    replacement:SetDesiredUnitCount(2)
                    replacement:SetDefaultAbbreviation(2)
                    target:SetCountdownFormatter(replacement)
                    replacement = nil
                    collectgarbage('collect')
                end
                return 3
            end
        end
        for _, pair in ipairs({{cooldown, other}, {other, cooldown}}) do
            local formatter = C_StringUtil.CreateSecondsFormatter()
            formatter:SetDesiredUnitCount(1)
            formatter:SetDefaultAbbreviation(2)
            formatter:SetMaxIntervalCurve({Evaluate = replacement_curve(pair[2])})
            pair[1]:SetCountdownFormatter(formatter)
            pair[1]:SetCooldown(1, 1234.5)
        end
        "#,
    );
    let _ = tick_at(&env, 0.25);
    let replaced: String = env
        .eval("return replacedName")
        .expect("curve replaced peer attachment");
    assert_eq!(rendered_text(&env, &replaced).as_deref(), Some("20m 34s"));
    assert!(
        env.state().borrow().lua_errors.is_empty(),
        "replaced attachment must not dispatch a stale collected formatter: {:?}",
        env.state().borrow().lua_errors
    );
}

#[cfg(feature = "numeric-rule-formatters")]
#[test]
fn configured_numeric_rule_renderer_ticks_mod_rate_and_live_rules() {
    let env = setup(
        r#"
        formatter = C_StringUtil.CreateNumericRuleFormatter()
        formatter:SetBreakpoints({{threshold = 0, format = '%.0f ticks'}})
        cooldown:SetCountdownFormatter(formatter)
        cooldown:SetCooldown(1, 10, 2)
    "#,
    );
    assert_eq!(tick_at(&env, 1.1).as_deref(), Some("4 ticks"));
    assert_eq!(tick_at(&env, 4.1).as_deref(), Some("3 ticks"));
    env.exec(
        r#"
        cooldown:SetScript('OnUpdate', function(self)
            formatter:SetBreakpoints({{threshold = 0, format = '%.0f turns'}})
            self:SetScript('OnUpdate', nil)
        end)
    "#,
    )
    .unwrap();
    assert_eq!(tick_at(&env, 4.1).as_deref(), Some("3 turns"));
}

#[test]
fn configured_abbreviated_renderer_uses_live_breakpoints() {
    let env = setup(
        r#"
        formatter = C_StringUtil.CreateAbbreviatedNumberFormatter()
        formatter:SetBreakpoints({{
            breakpoint = 1000, abbreviation = ' charges', abbreviationIsGlobal = false,
            significandDivisor = 100, fractionDivisor = 10,
        }})
        cooldown:SetCountdownFormatter(formatter)
        cooldown:SetCooldown(1, 1234.5)
    "#,
    );
    assert_eq!(tick_at(&env, 0.25).as_deref(), Some("1.2 charges"));
    env.exec(
        r#"
        formatter:SetBreakpoints({{
            breakpoint = 1000, abbreviation = ' stacks', abbreviationIsGlobal = false,
            significandDivisor = 100, fractionDivisor = 10,
        }})
    "#,
    )
    .unwrap();
    assert_eq!(tick_at(&env, 0.25).as_deref(), Some("1.2 stacks"));
}

#[test]
fn configured_native_seconds_renderer_ticks_and_live_unit_configuration() {
    let env = setup(
        r#"
        formatter = C_StringUtil.CreateSecondsFormatter()
        formatter:SetDesiredUnitCount(2)
        formatter:SetDefaultAbbreviation(2)
        cooldown:SetCountdownFormatter(formatter)
        cooldown:SetCooldown(1, 1234.5)
    "#,
    );
    assert_eq!(tick_at(&env, 0.25).as_deref(), Some("20m 34s"));
    assert_eq!(tick_at(&env, 60.25).as_deref(), Some("19m 34s"));
    env.exec("formatter:SetDesiredUnitCount(1)").unwrap();
    assert_eq!(tick_at(&env, 60.25).as_deref(), Some("19m"));
}

#[test]
fn configured_renderer_clear_restores_existing_default_thresholds() {
    let env = setup(
        r#"
        formatter = C_StringUtil.CreateSecondsFormatter()
        formatter:SetDefaultAbbreviation(2)
        cooldown:SetCountdownFormatter(formatter)
        cooldown:SetCountdownAbbrevThreshold(5)
        cooldown:SetCountdownMillisecondsThreshold(3)
        cooldown:SetCooldown(1, 10)
    "#,
    );
    assert_eq!(tick_at(&env, 1.25).as_deref(), Some("8s"));
    env.exec("cooldown:SetCountdownFormatter(nil)").unwrap();
    // A configured threshold below 60 seconds disables abbreviation.
    assert_eq!(tick_at(&env, 1.25).as_deref(), Some("9"));
    assert_eq!(tick_at(&env, 7.6).as_deref(), Some("2.4"));
    env.exec("cooldown:SetCountdownFormatter(formatter)")
        .unwrap();
    assert_eq!(tick_at(&env, 1.25).as_deref(), Some("8s"));
}

#[test]
fn configured_renderer_preserves_hide_minimum_and_expiry_gates() {
    let env = setup(
        r#"
        formatter = C_StringUtil.CreateSecondsFormatter()
        formatter:SetDefaultAbbreviation(2)
        cooldown:SetCountdownFormatter(formatter)
        cooldown:SetCooldown(1, 10)
    "#,
    );
    assert_eq!(tick_at(&env, 1.25).as_deref(), Some("8s"));
    env.exec("cooldown:SetHideCountdownNumbers(true)").unwrap();
    assert_eq!(tick_at(&env, 1.25), None);
    env.exec(
        "cooldown:SetHideCountdownNumbers(false); cooldown:SetMinimumCountdownDuration(11000)",
    )
    .unwrap();
    assert_eq!(tick_at(&env, 1.25), None);
    env.exec("cooldown:SetMinimumCountdownDuration(0)").unwrap();
    assert_eq!(tick_at(&env, 1.25).as_deref(), Some("8s"));
    assert_eq!(tick_at(&env, 11.0), None);
    env.exec("cooldown:Clear()").unwrap();
    assert_eq!(tick_at(&env, 1.25), None);
}

#[test]
fn configured_renderer_roots_handle_after_caller_release_and_collection() {
    let env = setup(
        r#"
        local formatter = C_StringUtil.CreateSecondsFormatter()
        formatter:SetDesiredUnitCount(2)
        formatter:SetDefaultAbbreviation(2)
        cooldown:SetCountdownFormatter(formatter)
        cooldown:SetCooldown(1, 1234.5)
        formatter = nil
        collectgarbage('collect')
        assert(cooldown:GetCountdownFormatter():FormatNumber(1234) == '20m 34s')
    "#,
    );
    assert_eq!(tick_at(&env, 0.25).as_deref(), Some("20m 34s"));
    env.exec("cooldown:GetCountdownFormatter():SetDesiredUnitCount(1); collectgarbage('collect')")
        .unwrap();
    assert_eq!(tick_at(&env, 0.25).as_deref(), Some("20m"));
}

#[test]
fn configured_renderer_ignores_public_frame_formatter_callbacks_for_secret_timing() {
    let env = setup(
        r#"
        formatter = C_StringUtil.CreateSecondsFormatter()
        formatter:SetDefaultAbbreviation(2)
        cooldown:SetCountdownFormatter(formatter)
        observed = nil
        local function curve(_, seconds)
            observed = seconds
            assert(issecretvalue(seconds), 'configured curve received decoded cooldown timing')
            assert(not issecure(), 'engine must not clear configured curve taint')
            assert(not pcall(secretunwrap, seconds), 'tainted curve must not decode timing')
            return 0
        end
        debug.setobjecttaint(curve, 'CooldownCurveProbe')
        formatter:SetMaxIntervalCurve({Evaluate = curve})
        local duration = C_DurationUtil.CreateDuration()
        duration:SetTimeFromStart(secretwrap(1), secretwrap(10))
        cooldown:SetCooldownFromDurationObject(duration)
        calls = 0
        local impostor = {FormatNumber = function(_, value)
            calls = calls + 1
            error('addon callback received countdown input')
        end}
        cooldown.formatter = impostor
        cooldown.__countdown_formatter = impostor
        cooldown.GetCountdownFormatter = function() return impostor end
        assert(issecure())
    "#,
    );
    assert_eq!(tick_at(&env, 1.25).as_deref(), Some("8s"));
    env.exec(
        r#"
        assert(issecure(), 'fresh host entry must be secure before reading callback observations')
        assert(calls == 0 and issecretvalue(observed))
        assert(not issecure(), 'reading callback-written observation must retain addon taint')
        assert(cooldown:GetCountdownFontString():GetText() == nil)
        "#,
    )
    .unwrap();
}
