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
        r#"add("a", 1, 1):HookScript("OnUpdate", function() group:Stop() end)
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
        "play; a 0.00 p=0.00; group 0.00 true",
        "the order goes on after a pause"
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
