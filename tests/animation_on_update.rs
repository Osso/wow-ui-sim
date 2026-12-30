//! Position and arguments of the scripts of an animation group (clean-room 257).
use wow_ui_sim::lua_api::WowLuaEnv;

/// `log` holds one line per script call. `add` makes a logged animation.
const FIXTURE: &str = r#"
    owner = CreateFrame("Frame", nil, UIParent)
    owner:SetSize(10, 10)
    owner:SetPoint("CENTER")
    group = owner:CreateAnimationGroup()
    log = {}
    function write(...) log[#log + 1] = string.format(...) end
    function add(name, order, duration, kind)
        local animation = group:CreateAnimation(kind or "Animation")
        animation:SetOrder(order)
        animation:SetDuration(duration)
        animation:SetScript("OnUpdate", function(self, elapsed)
            write("%s %.2f p=%.2f", name, elapsed, self:GetProgress())
        end)
        return animation
    end
    group:SetScript("OnUpdate", function(self, elapsed)
        write("group %.2f %s", elapsed, tostring(self:IsPlaying()))
    end)
    group:SetScript("OnFinished", function(self) write("done %s", tostring(self:IsPlaying())) end)
    function take()
        local lines = table.concat(log, "; ")
        log = {}
        return lines
    end
"#;

fn fixture(setup: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FIXTURE).unwrap();
    env.exec(setup).unwrap();
    env
}

fn tick(env: &WowLuaEnv, elapsed: f64) -> String {
    env.fire_on_update(elapsed).unwrap();
    env.eval("return take()").unwrap()
}

#[test]
fn update_scripts_run_in_the_group_step_until_the_end() {
    let env = fixture(r#"add("a", 1, 1)"#);
    assert_eq!(
        tick(&env, 0.25),
        "",
        "a stopped group must call no OnUpdate"
    );
    env.exec("group:Play(); take()").unwrap();
    assert_eq!(tick(&env, 0.25), "a 0.25 p=0.25; group 0.25 true");
    assert_eq!(
        tick(&env, 1.0),
        "a 1.00 p=1.00; group 1.00 true; done false",
        "the last OnUpdate has progress 1 and comes before OnFinished"
    );
    assert_eq!(
        tick(&env, 0.25),
        "",
        "a finished group must call no OnUpdate"
    );
}

#[test]
fn an_order_gives_the_rest_of_the_frame_to_the_next_one() {
    let env =
        fixture(r#"add("a", 1, 0.5); add("b", 1, 0.25); add("c", 2, 1); group:Play(); take()"#);
    assert_eq!(
        tick(&env, 0.25),
        "a 0.25 p=0.50; b 0.25 p=1.00; group 0.25 true"
    );
    assert_eq!(
        tick(&env, 0.5),
        "a 0.50 p=1.00; c 0.25 p=0.25; group 0.50 true",
        "b is done, a ends, c gets the rest"
    );
}

#[test]
fn delays_keep_the_update_script_at_the_end_values() {
    let env = fixture(
        r#"local a = add("a", 1, 1); a:SetStartDelay(0.5); a:SetEndDelay(0.5); group:Play(); take()"#,
    );
    assert_eq!(tick(&env, 0.25), "a 0.25 p=0.00; group 0.25 true");
    assert_eq!(tick(&env, 1.5), "a 1.50 p=1.00; group 1.50 true");
    assert_eq!(
        tick(&env, 0.25),
        "a 0.25 p=1.00; group 0.25 true; done false"
    );
}

#[test]
fn reverse_playback_ends_with_progress_zero() {
    let env = fixture(r#"add("a", 1, 1); add("b", 2, 1); group:Play(true); take()"#);
    assert_eq!(
        tick(&env, 1.25),
        "b 1.25 p=0.00; a 0.25 p=0.75; group 1.25 true"
    );
    assert_eq!(
        tick(&env, 1.0),
        "a 1.00 p=0.00; group 1.00 true; done false"
    );
}

#[test]
fn a_loop_calls_the_last_update_and_starts_again() {
    let env = fixture(r#"add("a", 1, 1); group:SetLooping("REPEAT"); group:Play(); take()"#);
    assert_eq!(
        tick(&env, 1.25),
        "a 1.25 p=1.00; a 0.25 p=0.25; group 1.25 true"
    );
}

#[test]
fn a_script_that_stops_the_group_ends_the_step() {
    let env = fixture(
        r#"add("a", 1, 1):HookScript("OnUpdate", function(_, elapsed)
            if elapsed > 0 then group:Stop() end
        end)
        add("b", 1, 1); group:Play(); take()"#,
    );
    assert_eq!(tick(&env, 0.25), "a 0.25 p=0.25");
    env.exec("assert(not group:IsPlaying())").unwrap();
}

/// The script reads the new progress while the region has the old effect.
#[test]
fn the_effect_is_drawn_after_the_update_script() {
    let env = fixture(
        r#"
        local fade = add("fade", 1, 1, "Alpha")
        fade:SetFromAlpha(0)
        fade:SetToAlpha(1)
        fade:SetScript("OnUpdate", function(self)
            write("p=%.2f alpha=%.2f", self:GetProgress(), owner:GetAlpha())
        end)
        group:SetScript("OnUpdate", function() write("alpha=%.2f", owner:GetAlpha()) end)
        group:Play(); take()"#,
    );
    env.fire_on_update(0.25).unwrap();
    env.exec("take()").unwrap();
    assert_eq!(tick(&env, 0.5), "p=0.75 alpha=0.25; alpha=0.75");
}

#[test]
fn smooth_progress_follows_the_curve_and_is_kept_after_the_end() {
    let env = fixture(
        r#"
        animation = add("a", 1, 1)
        animation:SetSmoothing("IN")
        assert(animation:GetSmoothProgress() == 0)
        group:Play()"#,
    );
    env.fire_on_update(0.5).unwrap();
    env.exec("assert(animation:GetProgress() == 0.5 and animation:GetSmoothProgress() < 0.4)")
        .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec("assert(animation:GetProgress() == 1 and animation:GetSmoothProgress() == 1)")
        .unwrap();
}

#[test]
fn a_smoothed_fade_draws_the_smooth_progress() {
    let env = fixture(
        r#"
        local fade = add("fade", 1, 1, "Alpha")
        fade:SetFromAlpha(1)
        fade:SetToAlpha(0)
        fade:SetSmoothing("OUT")
        group:SetToFinalAlpha(true)
        group:Play()"#,
    );
    env.fire_on_update(0.5).unwrap();
    let alpha: f64 = env.eval("return owner:GetAlpha()").unwrap();
    assert!(
        (alpha - 0.2929).abs() < 0.005,
        "1 - sin(45 degrees), got {alpha}"
    );
}

#[test]
fn a_fade_writes_nothing_in_its_start_delay() {
    let env = fixture(
        r#"
        owner:SetAlpha(0.5)
        local fade = add("fade", 1, 1, "Alpha")
        fade:SetFromAlpha(0)
        fade:SetToAlpha(1)
        fade:SetStartDelay(1)
        group:Play()"#,
    );
    let alpha = |elapsed: f64| -> f64 {
        env.fire_on_update(elapsed).unwrap();
        env.eval("return owner:GetAlpha()").unwrap()
    };
    assert!(
        (alpha(0.5) - 0.5).abs() < 0.005,
        "the delay must keep the alpha"
    );
    assert!(
        (alpha(0.75) - 0.25).abs() < 0.005,
        "the fade must start after it"
    );
}

/// Log `OnPlay` and `OnFinished` of the animations, and `OnLoop`.
const LOG_ALL: &str = r##"
    group:SetScript("OnPlay", function() write("play") end)
    group:SetScript("OnLoop", function(_, ...) write("loop %s %d", ..., select("#", ...)) end)
    for name, animation in pairs({ a = a, b = b }) do
        animation:SetScript("OnPlay", function() write("%s plays", name) end)
        animation:SetScript("OnFinished", function() write("%s ends", name) end)
    end
"##;

fn logged_fixture(setup: &str) -> WowLuaEnv {
    let env = fixture(setup);
    env.exec(LOG_ALL).unwrap();
    env
}

#[test]
fn each_animation_finishes_before_the_next_one_updates() {
    let env = logged_fixture(r#"a = add("a", 1, 0.5); b = add("b", 1, 1)"#);
    env.exec("group:Play(); take()").unwrap();
    assert_eq!(
        tick(&env, 0.75),
        "a 0.75 p=1.00; a ends; b 0.75 p=0.75; group 0.75 true",
        "a does not wait for the end of the group"
    );
    assert_eq!(
        tick(&env, 0.25),
        "b 0.25 p=1.00; b ends; group 0.25 true; done false"
    );
}

#[test]
fn an_order_plays_in_the_frame_in_which_the_order_before_it_ends() {
    let env = logged_fixture(r#"a = add("a", 1, 0.5); b = add("b", 2, 1)"#);
    env.exec("group:Play(); take()").unwrap();
    assert_eq!(
        tick(&env, 0.75),
        "a 0.75 p=1.00; a ends; b plays; b 0.25 p=0.25; group 0.75 true"
    );
}

#[test]
fn a_finished_script_sees_the_last_effect_of_its_animation() {
    let env = fixture(
        r#"
        fade = add("fade", 1, 1, "Alpha")
        fade:SetFromAlpha(1)
        fade:SetToAlpha(0.25)
        fade:SetScript("OnFinished", function() seen = owner:GetAlpha() end)
        add("later", 2, 1)
        group:Play()
        "#,
    );
    env.fire_on_update(1.0).unwrap();
    let seen: f64 = env.eval("return seen").unwrap();
    assert!((seen - 0.25).abs() < 0.01, "alpha in OnFinished: {seen}");
}

#[test]
fn each_loop_finishes_and_plays_its_animations() {
    let env = logged_fixture(r#"a = add("a", 1, 1); group:SetLooping("BOUNCE")"#);
    env.exec("group:Play(); take()").unwrap();
    assert_eq!(
        tick(&env, 1.25),
        "a 1.25 p=1.00; a ends; loop REVERSE 1; a plays; a 0.25 p=0.75; group 1.25 true"
    );
    assert_eq!(
        tick(&env, 1.0),
        "a 1.00 p=0.00; a ends; loop FORWARD 1; a plays; a 0.25 p=0.25; group 1.00 true"
    );
}

#[test]
fn play_makes_one_step_with_its_offset() {
    let env = logged_fixture(r#"a = add("a", 1, 1)"#);
    let played = |code: &str| -> String {
        env.exec(code).unwrap();
        env.eval("return take()").unwrap()
    };
    assert_eq!(
        played("group:Play()"),
        "play; a plays; a 0.00 p=0.00; group 0.00 true"
    );
    assert_eq!(played("group:Play()"), "", "the group plays already");
    assert_eq!(
        played("group:Pause(); group:Play()"),
        "play; a plays; a 0.00 p=0.00; group 0.00 true",
        "a paused animation plays again"
    );
    assert_eq!(
        played("group:Stop(); group:Play(false, 0.25)"),
        "play; a plays; a 0.25 p=0.25; group 0.25 true"
    );
    assert_eq!(
        played("group:Stop(); group:Play(false, 1)"),
        "play; a plays; a 1.00 p=1.00; a ends; group 1.00 true; done false",
        "an offset that covers the group ends it inside Play"
    );
}

#[test]
fn a_paused_group_calls_only_its_own_update() {
    let env = fixture(r#"a = add("a", 1, 1); group:Play(false, 0.25); group:Pause(); take()"#);
    assert_eq!(tick(&env, 0.25), "group 0.25 false");
    assert_eq!(tick(&env, 0.5), "group 0.50 false");
    env.exec("assert(group:IsPaused() and a:GetProgress() == 0.25); group:Stop()")
        .unwrap();
    assert_eq!(
        tick(&env, 0.25),
        "",
        "a stopped group must call no OnUpdate"
    );
}

#[test]
fn stop_clears_the_progress_of_the_orders_that_started() {
    let env = fixture(r#"a = add("a", 1, 1); b = add("b", 2, 1); group:Play(true, 0.25)"#);
    env.exec(
        r#"
        assert(b:GetProgress() == 0.75 and a:GetProgress() == 1)
        group:Stop()
        assert(b:GetProgress() == 0 and b:GetSmoothProgress() == 0)
        assert(a:GetProgress() == 1 and a:GetSmoothProgress() == 1, "never started in reverse")
        group:Play(false, 0.25)
        group:Stop()
        assert(a:GetProgress() == 0 and b:GetProgress() == 0)
        "#,
    )
    .unwrap();
}

/// `a` and `b` in order 1, `c` in order 2, all with the control scripts.
fn control_fixture() -> WowLuaEnv {
    let env = logged_fixture(
        r##"
        local function log_control(name, object)
            object:SetScript("OnPause", function(self, ...)
                write("%s pauses %d", name, select("#", ...))
            end)
            object:SetScript("OnStop", function(self, requested)
                write("%s stops %s %.2f %s", name, tostring(requested), self:GetProgress(),
                    tostring(group:IsPlaying()))
            end)
        end
        a = add("a", 1, 0.5); b = add("b", 1, 1); c = add("c", 2, 1)
        log_control("a", a); log_control("b", b); log_control("c", c)
        log_control("group", group)
        c:SetScript("OnPlay", function() write("c plays") end)
        "##,
    );
    env.exec("group:Play(); take()").unwrap();
    env
}

fn run(env: &WowLuaEnv, code: &str) -> String {
    env.exec(code).unwrap();
    env.eval("return take()").unwrap()
}

/// VERIFIED (clean-room 263).
#[test]
fn pause_calls_the_started_animations_and_play_starts_the_order_again() {
    let env = control_fixture();
    tick(&env, 0.75);
    assert_eq!(run(&env, "group:Pause()"), "b pauses 0; group pauses 0");
    assert_eq!(run(&env, "group:Pause()"), "", "it is paused already");
    assert_eq!(
        run(&env, "group:Play(true)"),
        "play; a plays; b plays; a 0.00 p=1.00; a ends; b 0.00 p=0.75; group 0.00 true",
        "a finished animation of the order plays its end again"
    );
    env.exec("assert(not group:IsReverse())").unwrap();
}

/// VERIFIED (clean-room 263).
#[test]
fn stop_calls_each_animation_that_started() {
    let env = control_fixture();
    tick(&env, 0.75);
    let stopped = "a stops true 0.00 true; b stops true 0.00 true; group stops true 0.00 false";
    assert_eq!(run(&env, "group:Stop()"), stopped);
    assert_eq!(run(&env, "group:Stop()"), "", "it does not play");
    env.exec("group:Play(); group:Pause(); take()").unwrap();
    assert_eq!(
        run(&env, "group:Stop()"),
        "a stops true 0.00 false; b stops true 0.00 false; group stops true 0.00 false"
    );
}

/// VERIFIED (clean-room 263).
#[test]
fn restart_stops_and_plays_from_the_start_with_its_arguments() {
    let env = control_fixture();
    tick(&env, 0.75);
    env.exec("group:Pause(); take()").unwrap();
    assert_eq!(
        run(&env, "group:Restart(true, 0.25)"),
        "a stops true 0.00 false; b stops true 0.00 false; group stops true 0.00 false; \
         play; c plays; c 0.25 p=0.75; group 0.25 true"
    );
    env.exec("group:Restart(); assert(not group:IsReverse())")
        .unwrap();
}

/// VERIFIED (clean-room 263).
#[test]
fn stop_and_play_of_one_animation_leave_the_group_alone() {
    let env = control_fixture();
    tick(&env, 0.25);
    assert_eq!(run(&env, "b:Stop()"), "b stops true 0.00 true");
    assert_eq!(run(&env, "b:Stop()"), "", "it is stopped");
    assert_eq!(tick(&env, 0.125), "a 0.12 p=0.75; group 0.12 true");
    assert_eq!(run(&env, "b:Play()"), "b plays");
    assert_eq!(
        run(&env, "a:Restart()"),
        "a stops true 0.00 true; a plays",
        "no step and no script of the group"
    );
    env.exec("a:Stop(); b:Stop(); take()").unwrap();
    assert_eq!(
        tick(&env, 0.25),
        "c plays; c 0.25 p=0.25; group 0.25 true",
        "a stopped animation counts as done for its order"
    );
}

/// VERIFIED (clean-room 263).
#[test]
fn pause_inside_on_play_lets_the_order_go_on_but_not_end() {
    let env = fixture(
        r#"
        a = add("a", 1, 0.5); add("b", 2, 1)
        group:SetScript("OnPause", function() write("pauses") end)
        a:SetScript("OnPause", function() write("a pauses") end)
        a:SetScript("OnPlay", function() group:Pause() end)
        group:Play()
        "#,
    );
    assert_eq!(run(&env, ""), "a 0.00 p=0.00; group 0.00 false");
    assert_eq!(tick(&env, 0.75), "a 0.75 p=1.00; group 0.75 false");
    assert_eq!(tick(&env, 0.25), "group 0.25 false");
    env.exec("assert(group:IsPaused()); a:SetScript('OnPlay', nil)")
        .unwrap();
    assert_eq!(
        run(&env, "group:Play(false, 0.25)"),
        "a 0.25 p=1.00; b 0.25 p=0.25; group 0.25 true"
    );
}

/// The state is read again after each script.
#[test]
fn play_inside_the_stop_script_of_an_animation_or_the_group_is_safe() {
    let env = control_fixture();
    env.exec("a:SetScript('OnStop', function() group:Play() end)")
        .unwrap();
    assert_eq!(
        run(&env, "group:Stop()"),
        "b stops true 0.00 true; group stops true 0.00 false",
        "the group still plays when its animations stop"
    );
    env.exec(
        r#"
        a:SetScript("OnStop", nil)
        group:SetScript("OnStop", function(self) self:Play() end)
        group:Play(); group:Stop(); take()
        assert(group:IsPlaying())
        "#,
    )
    .unwrap();
    assert_eq!(
        tick(&env, 0.25),
        "a 0.25 p=0.50; b 0.25 p=0.25; group 0.25 true"
    );
}

/// VERIFIED (clean-room 263): a stop that no script asked for passes false.
/// VERIFIED (clean-room 267): it happens at the removal.
#[test]
fn a_group_that_loses_its_running_order_stops() {
    let env = control_fixture();
    assert_eq!(
        run(&env, "group:RemoveAnimations()"),
        "a stops false 0.00 true; b stops false 0.00 true; group stops false 0.00 false"
    );
    assert_eq!(tick(&env, 0.25), "");
}

/// VERIFIED (clean-room 526): a `Play` in the other direction turns a playing
/// group where it is, without a script or a step.
#[test]
fn play_in_the_other_direction_turns_the_running_order() {
    let env = control_fixture();
    tick(&env, 0.75);
    assert_eq!(run(&env, "group:Play(true, 0.5)"), "");
    env.exec("assert(group:IsReverse())").unwrap();
    assert_eq!(tick(&env, 0.25), "b 0.25 p=0.50; group 0.25 true");
    assert_eq!(run(&env, "group:Play()"), "");
    assert_eq!(tick(&env, 0.25), "b 0.25 p=0.75; group 0.25 true");
    env.exec("group:Play(true)").unwrap();
    assert_eq!(
        tick(&env, 0.75),
        "b 0.75 p=0.00; b ends; group 0.75 true; done false"
    );
}

/// VERIFIED (clean-room 258).
#[test]
fn play_in_the_same_direction_does_nothing_while_the_group_plays() {
    let env = control_fixture();
    tick(&env, 0.75);
    assert_eq!(run(&env, "group:Play(false, 0.125)"), "");
    assert_eq!(
        tick(&env, 0.125),
        "b 0.12 p=0.88; group 0.12 true",
        "the offset is not used"
    );
}

/// VERIFIED (clean-room 526).
#[test]
fn play_in_the_other_direction_does_not_turn_a_looping_group() {
    for looping in ["REPEAT", "BOUNCE"] {
        let env = control_fixture();
        env.exec(&format!("group:SetLooping('{looping}')")).unwrap();
        tick(&env, 0.75);
        assert_eq!(run(&env, "group:Play(true, 0.5)"), "", "{looping}");
        env.exec("group:Finish(); group:Play(true)").unwrap();
        env.exec("assert(not group:IsReverse() and group:IsPendingFinish())")
            .unwrap();
        assert_eq!(
            tick(&env, 0.125),
            "b 0.12 p=0.88; group 0.12 true",
            "{looping}"
        );
    }
}

/// VERIFIED (clean-room 526): the orders that playback has passed play again,
/// from their kept times.
#[test]
fn a_turned_group_plays_its_earlier_orders_backward() {
    let env = control_fixture();
    for elapsed in [0.5, 0.5, 0.25] {
        tick(&env, elapsed);
    }
    env.exec("group:Play(true)").unwrap();
    assert_eq!(
        tick(&env, 0.5),
        "c 0.50 p=0.00; a plays; b plays; a 0.25 p=0.50; b 0.25 p=0.75; group 0.50 true"
    );
}

/// VERIFIED (clean-room 526): the turn resets no delay.
#[test]
fn a_turned_animation_passes_its_delays_backward() {
    let delayed = r#"a = add("a", 1, 1); a:SetStartDelay(0.5); a:SetEndDelay(0.5); group:Play()"#;
    let env = fixture(delayed);
    tick(&env, 0.25);
    env.exec("group:Play(true)").unwrap();
    assert_eq!(
        tick(&env, 0.25),
        "a 0.25 p=0.00; group 0.25 true; done false",
        "in the start delay"
    );
    env.exec("group:Play()").unwrap();
    tick(&env, 1.75);
    env.exec("group:Play(true)").unwrap();
    assert_eq!(tick(&env, 0.25), "a 0.25 p=1.00; group 0.25 true");
    assert_eq!(tick(&env, 0.5), "a 0.50 p=0.50; group 0.50 true");
}

/// VERIFIED (clean-room 526): the end of the new direction is drawn, and the
/// stored time and progress of the finished animation stay.
#[test]
fn a_finished_fade_shows_the_end_of_the_new_direction() {
    let env = fixture(
        r#"
        fade = add("fade", 1, 0.5, "Alpha")
        fade:SetFromAlpha(1)
        fade:SetToAlpha(0.25)
        add("longer", 1, 1)
        group:Play()
        "#,
    );
    let alpha = |elapsed: f64| -> f64 {
        env.fire_on_update(elapsed).unwrap();
        env.eval("return owner:GetAlpha()").unwrap()
    };
    assert!((alpha(0.75) - 0.25).abs() < 0.005);
    env.exec("group:Play(true)").unwrap();
    assert!((alpha(0.125) - 1.0).abs() < 0.005);
    env.exec("assert(fade:IsDone() and fade:GetProgress() == 1 and fade:GetElapsed() == 0.75)")
        .unwrap();
}

/// VERIFIED (clean-room 526): the turn counts for the first step of the outer
/// `Play`, which keeps its own offset.
#[test]
fn a_turn_inside_on_play_counts_for_the_first_step() {
    let env = logged_fixture(r#"a = add("a", 1, 1)"#);
    env.exec(
        r#"group:SetScript("OnPlay", function(self) write("play"); self:Play(true, 0.5) end)"#,
    )
    .unwrap();
    assert_eq!(
        run(&env, "group:Play(false, 0.25)"),
        "play; a plays; a 0.25 p=0.00; a ends; group 0.25 true; done false"
    );
}

/// VERIFIED (clean-room 526).
#[test]
fn set_playing_turns_a_playing_group_forward_but_not_a_paused_one() {
    let env = control_fixture();
    env.exec("group:Restart(true); take()").unwrap();
    assert_eq!(run(&env, "group:SetPlaying(true)"), "");
    env.exec("assert(not group:IsReverse()); group:Restart(true); group:Pause()")
        .unwrap();
    env.exec("group:SetPlaying(true); assert(group:IsPlaying() and group:IsReverse())")
        .unwrap();
}
