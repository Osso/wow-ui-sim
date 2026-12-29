//! Integration tests for `src/lua_api/globals/cooldown_probes.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::SpellCooldownState;

#[cfg(feature = "retail-12-0-5")]
#[path = "cooldown_probes/charge_duration.rs"]
mod charge_duration;

#[cfg(feature = "retail-12-0-5")]
#[path = "cooldown_probes/ignore_gcd.rs"]
mod ignore_gcd;

#[cfg(feature = "client-wowforever")]
#[path = "cooldown_probes/forever_duration.rs"]
mod forever_duration;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    // Fixtures subtract up to 40 seconds; valid live cooldowns need positive starts.
    env.state().borrow_mut().start_time -= std::time::Duration::from_secs(100);
    env
}

// Forever SpellDocumentation.lua:274 and SpellBookDocumentation.lua:198 declare
// charge duration queries; R17 verifies their native Game registration.
#[cfg(not(any(feature = "retail-12-0-5", feature = "client-wowforever")))]
#[test]
fn charge_duration_earlier_profiles_preserve_spell_book_publication_boundaries() {
    // SpellDocumentation.lua of Mists, Era and Anniversary declares the spell query; their
    // SpellBookDocumentation.lua does not declare the book query. Wrath has neither.
    let spell_query = if cfg!(feature = "client-wrath") {
        "assert(not (C_Spell and C_Spell.GetSpellChargeDuration))"
    } else {
        "assert(C_Spell.GetSpellChargeDuration(19750) == nil)"
    };
    let env = env();
    env.exec(spell_query).expect("spell query without charges");
    env.exec(
        r#"
        assert(not (C_SpellBook and C_SpellBook.GetSpellBookItemChargeDuration))
        assert(C_ActionBar.GetActionChargeDuration(99) == nil)
        "#,
    )
    .expect("no book query, and an action query without data");
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {actual} to be close to {expected}"
    );
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn cooldown_set_paused_updates_is_paused() {
    env()
        .eval::<()>(
            r#"
        local cooldown = CreateFrame("Cooldown")
        cooldown:Resume()
        assert(cooldown:IsPaused() == false)
        cooldown:SetPaused(true)
        assert(cooldown:IsPaused() == true)
        cooldown:SetPaused(false)
        assert(cooldown:IsPaused() == false)
        cooldown:Pause()
        assert(cooldown:IsPaused() == true)
        cooldown:SetPaused(false)
        assert(cooldown:IsPaused() == false)
    "#,
        )
        .unwrap();
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn cooldown_set_paused_returns_zero_values() {
    env()
        .eval::<()>(
            r#"
        local cooldown = CreateFrame("Cooldown")
        assert(select('#', cooldown:SetPaused(true)) == 0)
        assert(select('#', cooldown:SetPaused(false)) == 0)
    "#,
        )
        .unwrap();
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn cooldown_set_paused_isolates_instances() {
    env()
        .eval::<()>(
            r#"
        local first, second = CreateFrame("Cooldown"), CreateFrame("Cooldown")
        first:Resume()
        second:Resume()
        first:SetPaused(true)
        assert(first:IsPaused() == true)
        assert(second:IsPaused() == false)
        second:SetPaused(true)
        first:SetPaused(false)
        assert(first:IsPaused() == false)
        assert(second:IsPaused() == true)
    "#,
        )
        .unwrap();
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn cooldown_set_paused_preserves_model_scene_pause_state() {
    let env = env();
    env.exec(
        r#"
        PauseCooldown = CreateFrame("Cooldown")
        PauseCooldown:Resume()
        CreateFrame("ModelScene", "PauseScene")
    "#,
    )
    .unwrap();
    for (call, expected) in [
        ("PauseScene:SetPaused(true)", (true, false)),
        ("PauseScene:SetPaused(false)", (false, false)),
        ("PauseCooldown:SetPaused(true)", (false, true)),
        ("PauseScene:SetPaused(true)", (true, true)),
        ("PauseCooldown:SetPaused(false)", (true, false)),
        ("PauseScene:SetPaused(false)", (false, false)),
    ] {
        env.exec(call).unwrap();
        let cooldown: bool = env.eval("return PauseCooldown:IsPaused()").unwrap();
        assert_eq!((model_scene_paused(&env), cooldown), expected, "{call}");
    }
}

/// ModelScene has `SetPaused` but no getter.
#[cfg(feature = "retail-12-0-0")]
fn model_scene_paused(env: &WowLuaEnv) -> bool {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("PauseScene").unwrap();
    let scene = state.widgets.get(id).unwrap();
    scene.model_state().model_scene_state.paused
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn cooldown_set_paused_preserves_immediate_cooldown_times() {
    env()
        .eval::<()>(
            r#"
        local cooldown = CreateFrame("Cooldown")
        local start = GetTime()
        cooldown:SetCooldown(start, 60)
        local beforeStart, beforeDuration = cooldown:GetCooldownTimes()
        assert(beforeDuration > 0, 'active cooldown must have a duration')
        cooldown:SetPaused(true)
        local pausedStart, pausedDuration = cooldown:GetCooldownTimes()
        assert(pausedStart == beforeStart and pausedDuration == beforeDuration)
        cooldown:SetPaused(false)
        local resumedStart, resumedDuration = cooldown:GetCooldownTimes()
        assert(resumedStart == beforeStart and resumedDuration == beforeDuration)
    "#,
        )
        .unwrap();
}

// ── GetSpellCooldown ──────────────────────────────────────────────────────────

#[test]
fn get_spell_cooldown_zero_when_no_cooldown() {
    let env = env();
    let (start, duration, enabled, mod_rate): (f64, f64, bool, f64) = env
        .eval("local info = C_Spell.GetSpellCooldown(3); return info.startTime, info.duration, info.isEnabled, info.modRate")
        .unwrap();
    assert_eq!(start, 0.0);
    assert_eq!(duration, 0.0);
    assert!(enabled);
    assert_eq!(mod_rate, 1.0);
}

#[test]
fn get_spell_cooldown_reads_spell_cooldowns_entry() {
    let env = env();
    let now = env.state().borrow().start_time.elapsed().as_secs_f64();
    env.state().borrow_mut().spell_cooldowns.insert(
        12345,
        SpellCooldownState {
            start: now,
            duration: 30.0,
        },
    );
    let (start, duration, enabled, active): (f64, f64, bool, bool) = env
        .eval("local info = C_Spell.GetSpellCooldown(12345); return info.startTime, info.duration, info.isEnabled, info.isActive")
        .unwrap();
    assert!(enabled && active);
    assert!(
        (start - now).abs() < 0.5,
        "start should match the seeded cooldown"
    );
    assert_close(duration, 30.0);
}

// ── C_Spell.GetSpellCooldownDuration ──────────────────────────────────────────

#[cfg(feature = "retail-12-0-0")]
#[test]
fn get_spell_cooldown_duration_reads_active_spell_and_runtime_clock() {
    let env = env();
    let start = {
        let mut state = env.state().borrow_mut();
        let start = state.start_time.elapsed().as_secs_f64() - 5.0;
        state.gcd = None;
        state.spell_cooldowns.insert(
            12345,
            SpellCooldownState {
                start,
                duration: 30.0,
            },
        );
        start
    };
    let (actual_start, total, end, rate): (f64, f64, f64, f64) = env
        .eval(
            r#"
            local duration = C_Spell.GetSpellCooldownDuration(12345)
            local info = C_Spell.GetSpellCooldown(12345)
            assert(duration ~= nil, 'active spell returns a duration object')
            assert(math.abs(duration:GetStartTime() - info.startTime) < 1e-9)
            assert(math.abs(duration:GetTotalDuration() - info.duration) < 1e-9)
            assert(duration:GetModRate() == info.modRate)
            local before = GetTime()
            local elapsed = duration:GetElapsedDuration()
            local remaining = duration:GetRemainingDuration()
            local after = GetTime()
            local start, finish = duration:GetStartTime(), duration:GetEndTime()
            local epsilon = 1e-6
            assert(elapsed >= math.min(30, math.max(0, before - start)) - epsilon)
            assert(elapsed <= math.min(30, math.max(0, after - start)) + epsilon)
            assert(remaining >= math.min(30, math.max(0, finish - after)) - epsilon)
            assert(remaining <= math.min(30, math.max(0, finish - before)) + epsilon)
            return start, duration:GetTotalDuration(), finish, duration:GetModRate()
            "#,
        )
        .expect("spell duration matches modeled cooldown state and runtime clock");
    assert_close(actual_start, start);
    assert_close(total, 30.0);
    assert_close(end, start + 30.0);
    assert_close(rate, 1.0);
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn get_spell_cooldown_duration_resolves_name_and_snapshots_state() {
    let env = env();
    crate::common::named_spells::name_spell(&env, 12345, "Test Spell");
    let start = {
        let mut state = env.state().borrow_mut();
        let start = state.start_time.elapsed().as_secs_f64() - 5.0;
        state.gcd = None;
        state.spell_cooldowns.insert(
            12345,
            SpellCooldownState {
                start,
                duration: 30.0,
            },
        );
        start
    };
    env.exec(
        r#"
        oldSpellDuration = C_Spell.GetSpellCooldownDuration('TeSt SpElL')
        local lower = C_Spell.GetSpellCooldownDuration('test spell')
        assert(oldSpellDuration:GetStartTime() == lower:GetStartTime())
        assert(oldSpellDuration:GetTotalDuration() == 30)
        assert(lower:GetTotalDuration() == 30)
        "#,
    )
    .expect("a known spell name resolves case variants");
    {
        let mut state = env.state().borrow_mut();
        state.spell_cooldowns.insert(
            12345,
            SpellCooldownState {
                start,
                duration: 45.0,
            },
        );
        state.spell_cooldowns.insert(
            54321,
            SpellCooldownState {
                start: start + 1.0,
                duration: 60.0,
            },
        );
    }
    crate::common::named_spells::name_spell(&env, 54321, "Test Spell");
    let (old_start, old_total, new_start, new_total, numeric_total): (f64, f64, f64, f64, f64) =
        env.eval(
            r#"
            local current = C_Spell.GetSpellCooldownDuration('TEST SPELL')
            local numeric = C_Spell.GetSpellCooldownDuration(12345)
            return oldSpellDuration:GetStartTime(), oldSpellDuration:GetTotalDuration(),
                current:GetStartTime(), current:GetTotalDuration(), numeric:GetTotalDuration()
            "#,
        )
        .expect("new queries reflect changed name and cooldown state");
    assert_close(old_start, start);
    assert_close(old_total, 30.0);
    assert_close(new_start, start + 1.0);
    assert_close(new_total, 60.0);
    assert_close(numeric_total, 45.0);
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn get_spell_cooldown_duration_selects_later_ending_gcd() {
    let env = env();
    let gcd_start = {
        let mut state = env.state().borrow_mut();
        let now = state.start_time.elapsed().as_secs_f64();
        state.spell_cooldowns.insert(
            853,
            SpellCooldownState {
                start: now - 5.0,
                duration: 30.0,
            },
        );
        state.gcd = Some((now - 2.0, 60.0));
        now - 2.0
    };
    let (start, total, end, rate): (f64, f64, f64, f64) = env
        .eval(
            r#"
            local duration = C_Spell.GetSpellCooldownDuration(853)
            local info = C_Spell.GetSpellCooldown(853)
            assert(math.abs(duration:GetStartTime() - info.startTime) < 1e-9)
            assert(math.abs(duration:GetTotalDuration() - info.duration) < 1e-9)
            return duration:GetStartTime(), duration:GetTotalDuration(),
                duration:GetEndTime(), duration:GetModRate()
            "#,
        )
        .expect("spell duration follows the modeled later-ending GCD");
    assert_close(start, gcd_start);
    assert_close(total, 60.0);
    assert_close(end, gcd_start + 60.0);
    assert_close(rate, 1.0);
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn get_spell_cooldown_duration_inactive_numeric_and_unresolved_name() {
    let env = env();
    let spell_id: u32 = if cfg!(feature = "retail-12-1-5") {
        19750
    } else {
        12345
    };
    {
        let mut state = env.state().borrow_mut();
        state.gcd = None;
        state.spell_cooldowns.insert(
            spell_id,
            SpellCooldownState {
                start: 0.0,
                duration: 0.0,
            },
        );
    }
    env.exec(&format!(
        r#"
        -- A supplied cooldown row identifies older-profile simulator fixtures.
        local duration = C_Spell.GetSpellCooldownDuration({spell_id})
        assert(duration ~= nil)
        assert(duration:GetStartTime() == 0)
        assert(duration:GetTotalDuration() == 0)
        assert(duration:GetEndTime() == 0)
        assert(duration:GetModRate() == 1)
        assert(duration:GetElapsedDuration() == 0)
        assert(duration:GetRemainingDuration() == 0)
        assert(C_Spell.GetSpellCooldownDuration('unresolved test spell') == nil)
        "#
    ))
    .expect("inactive supported identifiers yield zero timing and unresolved names yield nil");

    if cfg!(feature = "retail-12-1-5") {
        env.exec(&format!(
            r#"
            local query = C_Spell.GetSpellCooldownDuration
            assert(select('#', query(2147483647)) == 0)
            assert(select('#', query('unresolved R17 spell name')) == 0)
            assert(not pcall(query) and not pcall(query, nil))
            assert(not pcall(query, true) and not pcall(query, {{}}))
            assert(not pcall(query, {spell_id}, {{}}))
            local fractional = query({spell_id}.9)
            local numericString = query('{spell_id}')
            local ignoredGCD = query({spell_id}, true)
            assert(fractional:IsZero() and numericString:IsZero())
            assert(select('#', query({spell_id}, true)) == 1 and ignoredGCD:IsZero())
            "#
        ))
        .expect("R17 validates selectors and distinguishes unknown lookups from zero duration");
    }
}

// Forever SpellDocumentation.lua:327 declares the modeled duration query;
// R17 verifies native Game registration, so the older nil control does not apply.
#[cfg(feature = "client-wrath")]
#[test]
fn get_spell_cooldown_duration_is_absent_on_wrath() {
    env()
        .exec("assert(not (C_Spell and C_Spell.GetSpellCooldownDuration))")
        .expect("Wrath does not declare the duration query");
}

/// SpellDocumentation.lua of Mists, Era and Anniversary declares `GetSpellCooldownDuration`
/// with a `LuaDurationObject` result.
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn get_spell_cooldown_duration_gives_the_running_cooldown_on_classic() {
    let env = env();
    let now = env.state().borrow().start_time.elapsed().as_secs_f64();
    env.state().borrow_mut().spell_cooldowns.insert(
        12345,
        SpellCooldownState {
            start: now,
            duration: 30.0,
        },
    );
    let (start, total): (f64, f64) = env
        .eval(
            r#"
            local duration = C_Spell.GetSpellCooldownDuration(12345)
            return duration:GetStartTime(), duration:GetTotalDuration()
            "#,
        )
        .unwrap();
    assert_close(start, now);
    assert_close(total, 30.0);
}

// ── GetActionCooldown ─────────────────────────────────────────────────────────

#[test]
fn get_action_cooldown_resolves_bar_slot_through_spell() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.action_bars.insert(1, 12345);
        let now = st.start_time.elapsed().as_secs_f64();
        st.spell_cooldowns.insert(
            12345,
            SpellCooldownState {
                start: now,
                duration: 15.0,
            },
        );
    }
    let (_start, duration, enable, mod_rate): (f64, f64, i32, f64) =
        env.eval("return GetActionCooldown(1)").unwrap();
    assert_close(duration, 15.0);
    assert_eq!(enable, 1);
    assert_eq!(mod_rate, 1.0);
}

#[test]
fn get_action_cooldown_empty_slot_returns_zero() {
    let env = env();
    let (start, duration, enable, _mod): (f64, f64, i32, f64) =
        env.eval("return GetActionCooldown(99)").unwrap();
    assert_eq!(start, 0.0);
    assert_eq!(duration, 0.0);
    assert_eq!(enable, 1);
}

fn assert_action_cooldown_active(env: &WowLuaEnv, active: bool) {
    use wow_ui_sim::client_profile::{ACTIVE, ACTIVE_INTERFACE_VERSION, ClientProfile};

    let has_active_field = match ACTIVE {
        // `ActionBarFrameDocumentation.lua` of these clients returns `SpellCooldownInfo`.
        ClientProfile::WowForever
        | ClientProfile::Mists
        | ClientProfile::Era
        | ClientProfile::Anniversary => true,
        ClientProfile::Retail | ClientProfile::Ptr => ACTIVE_INTERFACE_VERSION >= 120100,
        ClientProfile::Wrath => false,
    };
    let expected = if has_active_field {
        active.to_string()
    } else {
        "nil".to_owned()
    };
    env.exec(&format!(
        "assert(C_ActionBar.GetActionCooldown(1).isActive == {expected}, \
         'action cooldown active field must match the profile contract')"
    ))
    .unwrap();
}

#[test]
fn get_action_cooldown_active_tracks_admin_spell_assignment_and_clear() {
    let env = env();
    env.state().borrow_mut().gcd = None;
    env.exec(
        r#"
        A_Admin.SetActionSlot(1, 19750)
        A_Admin.SetSpellCooldown(19750, 5)
        local kind, spellID = GetActionInfo(1)
        assert(kind == 'spell' and spellID == 19750)
        local action = C_ActionBar.GetActionCooldown(1)
        local spell = C_Spell.GetSpellCooldown(19750)
        assert(action.startTime > 0 and action.startTime == spell.startTime)
        assert(action.duration == 5 and action.duration == spell.duration)
        assert(action.isEnabled == true and action.modRate == 1)
        assert(spell.isActive == true)
        "#,
    )
    .unwrap();
    assert_action_cooldown_active(&env, true);

    env.exec(
        r#"
        A_Admin.SetSpellCooldown(19750, 0)
        local action = C_ActionBar.GetActionCooldown(1)
        assert(action.startTime == 0 and action.duration == 0)
        assert(action.isEnabled == true and action.modRate == 1)
        assert(C_Spell.GetSpellCooldown(19750).isActive == false)
        local kind, spellID = GetActionInfo(1)
        assert(kind == 'spell' and spellID == 19750)
        "#,
    )
    .unwrap();
    assert_action_cooldown_active(&env, false);
}

#[test]
fn get_action_cooldown_active_is_false_after_expiration() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.start_time = std::time::Instant::now() - std::time::Duration::from_secs(30);
        state.gcd = None;
        state.action_bars.insert(1, 19750);
        state.spell_cooldowns.insert(
            19750,
            SpellCooldownState {
                start: 20.0,
                duration: 5.0,
            },
        );
    }
    env.exec(
        r#"
        local action = C_ActionBar.GetActionCooldown(1)
        assert(action.startTime == 0 and action.duration == 0)
        assert(action.isEnabled == true and action.modRate == 1)
        "#,
    )
    .unwrap();
    assert_action_cooldown_active(&env, false);
}

#[test]
fn get_action_cooldown_active_is_false_for_zero_start() {
    let env = env();
    env.exec(if cfg!(feature = "retail-12-0-5") {
        "InactiveIntervalIsZero = true"
    } else {
        "InactiveIntervalIsZero = false"
    })
    .unwrap();
    {
        let mut state = env.state().borrow_mut();
        state.start_time = std::time::Instant::now() - std::time::Duration::from_secs(1);
        state.gcd = None;
        state.action_bars.insert(1, 19750);
        state.spell_cooldowns.insert(
            19750,
            SpellCooldownState {
                start: 0.0,
                duration: 5.0,
            },
        );
    }
    env.exec(
        r#"
        local action = C_ActionBar.GetActionCooldown(1)
        assert(action.startTime == 0)
        local expectedDuration = InactiveIntervalIsZero and 0 or 5
        assert(action.duration == expectedDuration)
        assert(action.isEnabled == true and action.modRate == 1)
        "#,
    )
    .unwrap();
    assert_action_cooldown_active(&env, false);
}

// ── C_ActionBar.GetActionCooldownDuration ──────────────────────────────────────

#[test]
fn get_action_cooldown_duration_reads_active_slot_and_runtime_clock() {
    let env = env();
    let start = {
        let mut state = env.state().borrow_mut();
        let start = state.start_time.elapsed().as_secs_f64() - 5.0;
        state.gcd = None;
        state.action_bars.insert(1, 12345);
        state.spell_cooldowns.insert(
            12345,
            SpellCooldownState {
                start,
                duration: 30.0,
            },
        );
        start
    };
    let (actual_start, total, end, rate): (f64, f64, f64, f64) = env
        .eval(
            r#"
            local duration = C_ActionBar.GetActionCooldownDuration(1)
            local info = C_ActionBar.GetActionCooldown(1)
            assert(duration ~= nil, 'active slot returns a duration object')
            assert(math.abs(duration:GetStartTime() - info.startTime) < 1e-9,
                'duration start must match the action cooldown')
            assert(math.abs(duration:GetTotalDuration() - info.duration) < 1e-9,
                'duration total must match the action cooldown')
            assert(duration:GetModRate() == info.modRate)
            local before = GetTime()
            local elapsed = duration:GetElapsedDuration()
            local remaining = duration:GetRemainingDuration()
            local after = GetTime()
            local start, finish = duration:GetStartTime(), duration:GetEndTime()
            local epsilon = 1e-6
            assert(elapsed >= math.min(30, math.max(0, before - start)) - epsilon)
            assert(elapsed <= math.min(30, math.max(0, after - start)) + epsilon)
            assert(remaining >= math.min(30, math.max(0, finish - after)) - epsilon)
            assert(remaining <= math.min(30, math.max(0, finish - before)) + epsilon)
            return start, duration:GetTotalDuration(), finish, duration:GetModRate()
            "#,
        )
        .expect("active action duration matches cooldown state and the runtime clock");
    assert_close(actual_start, start);
    assert_close(total, 30.0);
    assert_close(end, start + 30.0);
    assert_close(rate, 1.0);
}

/// `ActionBarFrameDocumentation.lua` of Mists, Era and Anniversary declares `ignoreGCD`.
#[cfg(classic_client_api)]
#[test]
fn get_action_cooldown_duration_ignores_the_global_cooldown_on_request() {
    let env = env();
    env.exec("A_Admin.SetManualClock(1000)").unwrap();
    {
        let mut state = env.state().borrow_mut();
        let now = state.clock_elapsed().as_secs_f64();
        state.action_bars.insert(1, 853);
        state.spell_cooldowns.clear();
        state.gcd = Some((now, 30.0));
    }
    let totals: (f64, f64, f64) = env
        .eval(
            r#"
            local function total(...)
                return C_ActionBar.GetActionCooldownDuration(1, ...):GetTotalDuration()
            end
            return total(), total(false), total(true)
            "#,
        )
        .unwrap();
    assert_eq!(totals, (30.0, 30.0, 0.0));
}

#[test]
fn get_action_cooldown_duration_snapshots_slot_and_spell_state() {
    let env = env();
    let start = {
        let mut state = env.state().borrow_mut();
        let start = state.start_time.elapsed().as_secs_f64() - 5.0;
        state.gcd = None;
        state.action_bars.insert(1, 12345);
        state.spell_cooldowns.insert(
            12345,
            SpellCooldownState {
                start,
                duration: 30.0,
            },
        );
        start
    };
    env.exec("oldActionDuration = C_ActionBar.GetActionCooldownDuration(1)")
        .unwrap();
    {
        let mut state = env.state().borrow_mut();
        state.spell_cooldowns.insert(
            12345,
            SpellCooldownState {
                start,
                duration: 45.0,
            },
        );
        state.action_bars.insert(1, 54321);
        state.spell_cooldowns.insert(
            54321,
            SpellCooldownState {
                start: start + 1.0,
                duration: 60.0,
            },
        );
    }
    let (old_start, old_total, new_start, new_total): (f64, f64, f64, f64) = env
        .eval(
            r#"
            local current = C_ActionBar.GetActionCooldownDuration(1)
            return oldActionDuration:GetStartTime(), oldActionDuration:GetTotalDuration(),
                current:GetStartTime(), current:GetTotalDuration()
            "#,
        )
        .unwrap();
    assert_close(old_start, start);
    assert_close(old_total, 30.0);
    assert_close(new_start, start + 1.0);
    assert_close(new_total, 60.0);
}

#[test]
fn get_action_cooldown_duration_selects_later_ending_gcd() {
    let env = env();
    let gcd_start = {
        let mut state = env.state().borrow_mut();
        let now = state.start_time.elapsed().as_secs_f64();
        state.action_bars.insert(1, 853);
        state.spell_cooldowns.insert(
            853,
            SpellCooldownState {
                start: now - 5.0,
                duration: 30.0,
            },
        );
        state.gcd = Some((now - 2.0, 60.0));
        now - 2.0
    };
    let (start, total, end, rate): (f64, f64, f64, f64) = env
        .eval(
            r#"
            local duration = C_ActionBar.GetActionCooldownDuration(1)
            local info = C_ActionBar.GetActionCooldown(1)
            assert(math.abs(duration:GetStartTime() - info.startTime) < 1e-9,
                'duration and cooldown select the same GCD start')
            assert(math.abs(duration:GetTotalDuration() - info.duration) < 1e-9,
                'duration and cooldown select the same GCD span')
            return duration:GetStartTime(), duration:GetTotalDuration(),
                duration:GetEndTime(), duration:GetModRate()
            "#,
        )
        .expect("the later-ending GCD determines the modeled action cooldown duration");
    assert_close(start, gcd_start);
    assert_close(total, 60.0);
    assert_close(end, gcd_start + 60.0);
    assert_close(rate, 1.0);
}

#[test]
fn get_action_cooldown_duration_empty_inactive_and_expired_are_zero() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        let now = state.start_time.elapsed().as_secs_f64();
        state.gcd = None;
        state.action_bars.remove(&99);
        state.action_bars.insert(1, 12345);
        state.spell_cooldowns.remove(&12345);
        state.action_bars.insert(2, 54321);
        state.spell_cooldowns.insert(
            54321,
            SpellCooldownState {
                start: now - 40.0,
                duration: 30.0,
            },
        );
    }
    env.exec(
        r#"
        -- Valid-slot zero-duration policy, not native invalid-slot semantics.
        for _, slot in ipairs({99, 1, 2}) do
            local duration = C_ActionBar.GetActionCooldownDuration(slot)
            assert(duration ~= nil, 'valid inactive slots return a duration object')
            assert(duration:GetStartTime() == 0)
            assert(duration:GetTotalDuration() == 0)
            assert(duration:GetEndTime() == 0)
            assert(duration:GetModRate() == 1)
            assert(duration:GetElapsedDuration() == 0)
            assert(duration:GetRemainingDuration() == 0)
        end
        "#,
    )
    .expect("empty, inactive and expired action cooldowns have zero duration");
}

// ── GetInventoryItemCooldown ──────────────────────────────────────────────────

#[test]
fn get_inventory_item_cooldown_zero_when_no_cooldown() {
    let env = env();
    let (start, duration, enable): (f64, f64, i32) = env
        .eval(r#"return GetInventoryItemCooldown("player", 13)"#)
        .unwrap();
    assert_eq!(start, 0.0);
    assert_eq!(duration, 0.0);
    assert_eq!(enable, 1);
}

#[test]
fn get_inventory_item_cooldown_reads_the_worn_item() {
    let env = env();
    let now = env.state().borrow().start_time.elapsed().as_secs_f64();
    {
        let mut sim = env.state().borrow_mut();
        let trinket = wow_ui_sim::lua_api::state::EquippedItem::new(18820);
        sim.player.equipped_items.insert(13, trinket);
        let cooldown = SpellCooldownState {
            start: now,
            duration: 120.0,
        };
        sim.item_cooldowns.insert(18820, cooldown);
    }
    let (start, duration, enable): (f64, f64, i32) = env
        .eval(r#"return GetInventoryItemCooldown("player", 13)"#)
        .unwrap();
    assert!((start - now).abs() < 0.5);
    assert_eq!(duration, 120.0);
    assert_eq!(enable, 1);
}

// ── GetSpellBonusDamage / GetSpellBonusHealing ────────────────────────────────

#[test]
fn spell_bonus_is_the_intellect_but_not_for_the_physical_school() {
    let env = env();
    env.state().borrow_mut().player.stats.intellect = 2500.0;
    let (physical, holy, arcane, healing): (f64, f64, f64, f64) = env
        .eval("return GetSpellBonusDamage(1), GetSpellBonusDamage(2), GetSpellBonusDamage(7), GetSpellBonusHealing()")
        .unwrap();
    assert_eq!(
        (physical, holy, arcane, healing),
        (0.0, 2500.0, 2500.0, 2500.0)
    );
}

// ── GetSpellAutocast ──────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn get_spell_autocast_always_false() {
    let env = env();
    let (castable, casting): (bool, bool) = env.eval("return GetSpellAutocast(12345)").unwrap();
    assert!(!castable);
    assert!(!casting);
}

// ── GetSpellLevelLearned ──────────────────────────────────────────────────────

/// Mists reads only its class table and gives 0 for a spell without a row, also when the
/// player knows it (answer 193).
const LEVEL_OF_KNOWN_SPELL_WITHOUT_RECORD: i32 = if cfg!(feature = "client-mists") { 0 } else { 1 };

#[test]
#[cfg(not(modern_retail_api))]
fn get_spell_level_learned_zero_for_unknown_spell() {
    let env = env();
    let level: i32 = env.eval("return GetSpellLevelLearned(99999)").unwrap();
    assert_eq!(level, 0);
}

#[test]
#[cfg(not(modern_retail_api))]
fn get_spell_level_learned_one_for_known_spell() {
    let env = env();
    env.state().borrow_mut().known_spells.insert(12345);
    let level: i32 = env.eval("return GetSpellLevelLearned(12345)").unwrap();
    assert_eq!(level, LEVEL_OF_KNOWN_SPELL_WITHOUT_RECORD);
}

#[test]
fn c_spell_get_spell_level_learned_zero_for_unknown_spell() {
    let env = env();
    let level: i32 = env
        .eval("return C_Spell.GetSpellLevelLearned(99999)")
        .unwrap();
    assert_eq!(level, 0);
}

#[test]
fn c_spell_get_spell_level_learned_one_for_known_spell() {
    let env = env();
    env.state().borrow_mut().known_spells.insert(12345);
    let level: i32 = env
        .eval("return C_Spell.GetSpellLevelLearned(12345)")
        .unwrap();
    assert_eq!(level, LEVEL_OF_KNOWN_SPELL_WITHOUT_RECORD);
}
