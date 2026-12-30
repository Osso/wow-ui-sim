//! The getters of one animation read only its own state (clean-room 265).
use wow_ui_sim::lua_api::WowLuaEnv;

/// `state` gives the one state that is true, elapsed, progress and `IsDelaying`.
const FIXTURE: &str = r#"
    owner = CreateFrame("Frame", nil, UIParent)
    group = owner:CreateAnimationGroup()
    function add(order, duration, startDelay, endDelay, kind)
        local animation = group:CreateAnimation(kind or "Animation")
        animation:SetOrder(order)
        animation:SetDuration(duration)
        animation:SetStartDelay(startDelay or 0)
        animation:SetEndDelay(endDelay or 0)
        return animation
    end
    function state(animation)
        local states = {}
        for _, name in ipairs({"IsPlaying", "IsPaused", "IsStopped", "IsDone"}) do
            if animation[name](animation) then states[#states + 1] = name end
        end
        return string.format("%s %.2f %.2f %s", table.concat(states, "+"),
            animation:GetElapsed(), animation:GetProgress(), tostring(animation:IsDelaying()))
    end
"#;

fn fixture(setup: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FIXTURE).unwrap();
    env.exec(setup).unwrap();
    env
}

fn state(env: &WowLuaEnv, animation: &str) -> String {
    env.eval(&format!("return state({animation})")).unwrap()
}

/// Runs `code`, then one frame.
fn step(env: &WowLuaEnv, code: &str, elapsed: f64) {
    env.exec(code).unwrap();
    env.fire_on_update(elapsed).unwrap();
}

#[test]
fn a_stopped_animation_stays_stopped_while_its_group_plays() {
    let env = fixture("a = add(1, 1, 0.5); b = add(1, 3)");
    step(&env, "group:Play()", 1.0);
    assert_eq!(state(&env, "a"), "IsPlaying 1.00 0.50 false");
    step(&env, "a:Stop()", 0.5);
    assert_eq!(state(&env, "a"), "IsStopped 0.00 0.00 true");
    assert_eq!(state(&env, "b"), "IsPlaying 1.50 0.50 false");
    env.exec("group:Restart()").unwrap();
    assert_eq!(state(&env, "a"), "IsPlaying 0.00 0.00 true");
}

#[test]
fn an_animation_that_plays_alone_keeps_its_values() {
    let env = fixture("a = add(1, 1, 0.5)");
    step(&env, "group:Play()", 2.0);
    assert_eq!(state(&env, "a"), "IsDone 2.00 1.00 true");
    step(&env, "a:Play()", 1.0);
    assert_eq!(state(&env, "a"), "IsPlaying 2.00 1.00 true");
    env.exec("assert(not group:IsPlaying()); a:Stop()").unwrap();
    assert_eq!(state(&env, "a"), "IsStopped 0.00 0.00 true");
    env.exec("a:Play()").unwrap();
    assert_eq!(state(&env, "a"), "IsPlaying 0.00 0.00 true");
}

#[test]
fn an_order_that_is_not_reached_is_stopped_at_its_start() {
    let env = fixture("a = add(1, 1, 0.25, 0.5); b = add(2, 1, 0.25, 0.5); group:Play()");
    assert_eq!(state(&env, "b"), "IsStopped 0.00 0.00 true");
    step(&env, "", 2.0);
    assert_eq!(state(&env, "a"), "IsDone 2.00 1.00 true");
    assert_eq!(state(&env, "b"), "IsPlaying 0.25 0.00 false");
    env.exec("group:Restart(true)").unwrap();
    assert_eq!(state(&env, "a"), "IsStopped 1.75 1.00 true");
    assert_eq!(state(&env, "b"), "IsPlaying 1.75 1.00 true");
}

/// The last order also stays finished after the end of the group.
#[test]
fn a_finished_animation_keeps_the_end_of_its_last_step() {
    let env = fixture("a = add(1, 1); b = add(1, 3)");
    step(&env, "group:Play()", 1.0);
    assert_eq!(state(&env, "a"), "IsDone 1.00 1.00 false");
    step(&env, "group:Restart()", 1.5);
    assert_eq!(state(&env, "a"), "IsDone 1.50 1.00 true");
    step(&env, "group:Restart(true)", 1.5);
    assert_eq!(state(&env, "a"), "IsDone -0.50 0.00 true");
    assert_eq!(state(&env, "b"), "IsPlaying 1.50 0.50 false");
    step(&env, "", 2.0);
    assert_eq!(state(&env, "a"), "IsDone -0.50 0.00 true");
    assert_eq!(state(&env, "b"), "IsDone -0.50 0.00 true");
    env.exec("group:Play()").unwrap();
    assert_eq!(state(&env, "a"), "IsPlaying 0.00 0.00 false");
}

#[test]
fn an_animation_plays_in_both_delays() {
    let env = fixture("a = add(1, 1, 0.5, 0.5); group:Play()");
    for (elapsed, expected) in [
        (0.25, "IsPlaying 0.25 0.00 true"),
        (0.25, "IsPlaying 0.50 0.00 false"),
        (1.0, "IsPlaying 1.50 1.00 false"),
        (0.25, "IsPlaying 1.75 1.00 true"),
    ] {
        step(&env, "", elapsed);
        assert_eq!(state(&env, "a"), expected);
    }
    step(&env, "group:Restart(true)", 0.25);
    assert_eq!(state(&env, "a"), "IsPlaying 1.75 1.00 true");
    step(&env, "", 1.5);
    assert_eq!(state(&env, "a"), "IsPlaying 0.25 0.00 true");
}

#[test]
fn a_group_pause_changes_only_the_animations_that_play() {
    let env = fixture("a = add(1, 1); b = add(1, 3, 2); c = add(2, 1)");
    step(&env, "group:Play()", 1.5);
    env.exec("group:Pause()").unwrap();
    assert_eq!(state(&env, "a"), "IsDone 1.50 1.00 true");
    assert_eq!(state(&env, "b"), "IsPaused 1.50 0.00 true");
    assert_eq!(state(&env, "c"), "IsStopped 0.00 0.00 false");
}

/// Two fades of one order, 1 s and 3 s. `finished` counts the short one.
const UNEQUAL_FADES: &str = r#"
    local function fade(key, duration)
        owner[key] = owner:CreateTexture()
        local animation = add(1, duration, 0, 0, "Alpha")
        animation:SetChildKey(key)
        animation:SetFromAlpha(0)
        animation:SetToAlpha(1)
        return animation
    end
    short, long = fade("Short", 1), fade("Long", 3)
    finished = 0
    short:SetScript("OnFinished", function() finished = finished + 1 end)
    function drawn()
        return string.format("%.2f %.2f", owner.Short:GetAlpha(), owner.Long:GetAlpha())
    end
"#;

/// The group has just started its reverse play.
fn assert_short_fade_plays_first(env: &WowLuaEnv) {
    let drawn = || env.eval::<String>("return drawn()").unwrap();
    env.exec("finished = 0").unwrap();
    step(env, "", 0.25);
    assert_eq!(drawn(), "0.75 0.92");
    step(env, "", 0.5);
    assert_eq!(drawn(), "0.25 0.75");
    step(env, "", 0.25);
    assert_eq!(drawn(), "0.00 0.67");
    assert_eq!(state(env, "short"), "IsDone 0.00 0.00 false");
    env.exec("assert(finished == 1 and long:IsPlaying())")
        .unwrap();
}

#[test]
fn a_short_animation_ends_first_in_reverse() {
    let env = fixture(UNEQUAL_FADES);
    env.exec("group:Play(true)").unwrap();
    assert_short_fade_plays_first(&env);
}

#[test]
fn a_short_animation_ends_first_in_the_backward_leg_of_a_bounce() {
    let env = fixture(UNEQUAL_FADES);
    step(&env, "group:SetLooping('BOUNCE'); group:Play()", 3.0);
    env.exec("assert(group:IsReverse())").unwrap();
    assert_short_fade_plays_first(&env);
}
