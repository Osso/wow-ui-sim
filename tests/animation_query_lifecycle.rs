//! Ordinary simulator query behavior; native/security equivalence is not asserted.

use wow_ui_sim::lua_api::WowLuaEnv;

fn setup() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        owner = CreateFrame("Frame", nil, UIParent)
        group = owner:CreateAnimationGroup()
        animation = group:CreateAnimation("Alpha")
        animation:SetDuration(1)
        animation:SetSmoothing("IN")
        idleGroup = owner:CreateAnimationGroup()
        idleAnimation = idleGroup:CreateAnimation("Alpha")
        idleAnimation:SetDuration(1)
        function near(actual, expected)
            assert(math.abs(actual - expected) < 0.000001,
                tostring(actual) .. " ~= " .. tostring(expected))
        end
        function animationIs(expected)
            for _, name in ipairs({"IsPlaying", "IsPaused", "IsDone", "IsStopped"}) do
                assert(animation[name](animation) == (name == expected), name)
            end
        end
        function state(playing, paused, done, pending)
            assert(group:IsPlaying() == playing)
            assert(group:IsPaused() == paused)
            assert(group:IsDone() == done)
            assert(group:IsPendingFinish() == pending)
            assert(not idleAnimation:IsPlaying() and not idleAnimation:IsPaused())
            assert(not idleAnimation:IsDone() and idleAnimation:IsStopped())
        end
        "#,
    )
    .unwrap();
    env
}

#[test]
fn owner_queries_follow_pause_resume_restart_and_stop() {
    let env = setup();
    env.exec(
        r#"
        state(false, false, false, false)
        animationIs("IsStopped")
        group:Play()
        state(true, false, false, false)
        animationIs("IsPlaying")
        "#,
    )
    .unwrap();
    env.fire_on_update(0.25).unwrap();
    env.exec(
        r#"
        near(group:GetElapsed(), 0.25)
        near(group:GetProgress(), 0.25)
        near(animation:GetElapsed(), 0.25)
        near(animation:GetProgress(), 0.25)
        near(animation:GetSmoothProgress(), 1 - math.cos(0.25 * math.pi / 2))
        animation:Pause()
        state(false, true, false, false)
        animationIs("IsPaused")
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec(
        r#"
        near(group:GetElapsed(), 0.25)
        near(animation:GetElapsed(), 0.25)
        group:Play()
        state(true, false, false, false)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.25).unwrap();
    env.exec(
        r#"
        near(group:GetProgress(), 0.5)
        near(animation:GetSmoothProgress(), 1 - math.cos(0.5 * math.pi / 2))
        group:Restart()
        state(true, false, false, false)
        near(group:GetElapsed(), 0)
        near(animation:GetElapsed(), 0)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.125).unwrap();
    env.exec(
        r#"
        near(animation:GetProgress(), 0.125)
        group:Stop()
        state(false, false, true, false)
        animationIs("IsStopped")
        near(group:GetElapsed(), 0)
        near(animation:GetProgress(), 0)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec("state(false, false, true, false); near(animation:GetElapsed(), 0)")
        .unwrap();
}

const PENDING_FINISH_CALLBACK_LUA: &str = r#"
    finished = 0
    group:SetScript("OnFinished", function(self)
        assert(self == group)
        state(false, false, true, false)
        animationIs("IsDone")
        near(group:GetProgress(), 1)
        near(animation:GetElapsed(), 1)
        near(animation:GetSmoothProgress(), 1)
        finished = finished + 1
    end)
    group:Play()
"#;

#[test]
fn pending_finish_queries_are_settled_before_callbacks() {
    let env = setup();
    env.exec(PENDING_FINISH_CALLBACK_LUA).unwrap();
    env.fire_on_update(0.25).unwrap();
    env.exec(
        r#"
        animation:Pause()
        group:Finish()
        state(false, true, false, true)
        group:Play()
        state(true, false, false, true)
        near(group:GetElapsed(), 0.25)
        assert(finished == 0)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.75).unwrap();
    env.exec("state(false, false, true, false); assert(finished == 1)")
        .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec("assert(finished == 1); group:Restart(); state(true, false, false, false)")
        .unwrap();
    env.fire_on_update(1.0).unwrap();
    env.exec("assert(finished == 2); state(false, false, true, false)")
        .unwrap();
}

#[test]
fn reverse_and_repeat_queries_follow_playback_direction() {
    let env = setup();
    env.exec("assert(group:GetLoopState() == 'NONE'); group:Play()")
        .unwrap();
    env.fire_on_update(0.75).unwrap();
    env.exec(
        "group:Restart(true, 0.25); assert(group:IsReverse()); state(true, false, false, false)",
    )
    .unwrap();
    env.fire_on_update(0.25).unwrap();
    env.exec(
        r#"
        near(group:GetElapsed(), 0.5)
        near(animation:GetElapsed(), 0.5)
        near(group:GetProgress(), 0.5)
        near(animation:GetSmoothProgress(), 1 - math.cos(0.5 * math.pi / 2))
        group:Stop()
        group:SetLooping("REPEAT")
        group:Play()
        assert(not group:IsReverse() and group:GetLoopState() == "REPEAT")
        "#,
    )
    .unwrap();
    env.fire_on_update(1.25).unwrap();
    env.exec(
        r#"
        state(true, false, false, false)
        assert(group:GetLoopState() == "REPEAT" and not group:IsReverse())
        near(group:GetElapsed(), 0.25)
        near(animation:GetProgress(), 0.25)
        group:Restart(true, 0.75)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec(
        r#"
        state(true, false, false, false)
        assert(group:IsReverse() and group:GetLoopState() == "REPEAT")
        near(group:GetProgress(), 0.75)
        near(animation:GetSmoothProgress(), 1 - math.cos(0.75 * math.pi / 2))
        "#,
    )
    .unwrap();
}

#[test]
fn bounce_loop_callback_observes_direction_change() {
    let env = setup();
    env.exec(
        r#"
        loops = 0
        group:SetLooping("BOUNCE")
        group:SetScript("OnLoop", function(self)
            assert(self == group and self:GetLoopState() == "BOUNCE")
            state(true, false, false, false)
            animationIs("IsStopped")
            loops = loops + 1
            assert(self:IsReverse() == (loops % 2 == 1))
        end)
        group:Play()
        "#,
    )
    .unwrap();
    env.fire_on_update(1.25).unwrap();
    env.exec("assert(loops == 1 and group:IsReverse())")
        .unwrap();
    // First bounce leaves elapsed 0.75; advance through zero to bounce again.
    env.fire_on_update(1.0).unwrap();
    env.exec("assert(loops == 2 and not group:IsReverse())")
        .unwrap();
}

#[test]
fn elapsed_of_an_animation_counts_its_delays() {
    let env = setup();
    env.exec(
        r#"
        animation:SetStartDelay(0.5)
        animation:SetEndDelay(0.5)
        group:Play()
        assert(animation:IsDelaying())
        "#,
    )
    .unwrap();
    env.fire_on_update(0.25).unwrap();
    env.exec(
        r#"
        assert(animation:IsDelaying())
        near(group:GetElapsed(), 0.25)
        near(group:GetProgress(), 0.125)
        near(animation:GetElapsed(), 0.25)
        near(animation:GetProgress(), 0)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.25).unwrap();
    env.exec("near(group:GetElapsed(), 0.5); assert(not animation:IsDelaying())")
        .unwrap();
    env.fire_on_update(0.25).unwrap();
    let (elapsed, progress, delaying): (f64, f64, bool) = env
        .eval("return animation:GetElapsed(), animation:GetProgress(), animation:IsDelaying()")
        .unwrap();
    assert_eq!((elapsed, progress, delaying), (0.75, 0.25, false));
    env.fire_on_update(0.5).unwrap();
    env.exec(
        r#"
        assert(not animation:IsDelaying())
        near(group:GetProgress(), 0.625)
        near(animation:GetElapsed(), 1.25)
        near(animation:GetProgress(), 0.75)
        near(animation:GetSmoothProgress(), 1 - math.cos(0.75 * math.pi / 2))
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec(
        r#"
        state(true, false, false, false)
        assert(animation:IsDelaying(), "the end delay counts")
        near(group:GetProgress(), 0.875)
        near(animation:GetElapsed(), 1.75)
        near(animation:GetProgress(), 1)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.25).unwrap();
    env.exec("state(false, false, true, false); near(group:GetProgress(), 1)")
        .unwrap();
}

#[test]
fn delaying_looks_at_the_time_of_the_animation_only() {
    let env = setup();
    env.exec(
        r#"
        animation:SetOrder(9)
        animation:SetStartDelay(0.5)
        animation:SetEndDelay(0.5)
        local prior = group:CreateAnimation("Alpha")
        prior:SetOrder(2)
        prior:SetDuration(0.5)
        prior:SetEndDelay(0.5)
        local parallel = group:CreateAnimation("Alpha")
        parallel:SetOrder(2)
        parallel:SetDuration(0.25)
        group:Play()
        assert(animation:IsDelaying())
        "#,
    )
    .unwrap();
    for (delta, time, delaying) in [
        (0.75, 0.75, true),
        (0.25, 1.0, true),
        (0.25, 1.25, true),
        (0.25, 1.5, false),
        (0.25, 1.75, false),
        (0.75, 2.5, false),
        (0.25, 2.75, true),
    ] {
        env.fire_on_update(delta).unwrap();
        let actual: (f64, bool) = env
            .eval("return group:GetElapsed(), animation:IsDelaying()")
            .unwrap();
        assert_eq!(actual, (time, delaying), "ordered timeline at {time}");
    }
    env.exec(
        r#"
        group:Pause()
        assert(animation:IsDelaying())
        group:Stop()
        group:Play(true, group:GetDuration() - 2.75)
        near(group:GetElapsed(), 2.75)
        "#,
    )
    .unwrap();
    for (delta, time, delaying) in [
        (1.25, 1.5, false),
        (0.25, 1.25, true),
        (0.25, 1.0, true),
        (0.25, 0.75, true),
    ] {
        env.fire_on_update(delta).unwrap();
        let actual: (f64, bool) = env
            .eval("return group:GetElapsed(), animation:IsDelaying()")
            .unwrap();
        assert_eq!(actual, (time, delaying), "reverse timeline at {time}");
    }
    env.exec(
        r#"
        group:Pause(); group:Play()
        assert(group:IsReverse(), 'a paused group keeps its direction')
        near(group:GetElapsed(), 0.75)
        group:Pause(); group:Play(false)
        assert(group:IsReverse(), 'the direction argument has no effect after a pause')
        near(group:GetElapsed(), 0.75)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    let actual: (f64, bool) = env
        .eval("return group:GetElapsed(), animation:IsDelaying()")
        .unwrap();
    assert_eq!(
        actual,
        (0.25, true),
        "the group goes on backward after the pause"
    );
}
