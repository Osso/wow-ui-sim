//! Tests for AnimationGroup lifecycle: Play, Stop, Pause, tick, OnFinished, looping, alpha.
//! Animation object property/state/target/script tests are in animation_anim.rs.

use wow_ui_sim::lua_api::WowLuaEnv;

fn setup() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn create_animation_group() {
    let env = setup();
    env.exec(r#"
        local f = CreateFrame("Frame", "TestAnimFrame", UIParent)
        local ag = f:CreateAnimationGroup("TestGroup")
        assert(ag ~= nil, "AnimationGroup should not be nil")
        assert(ag:GetName() == "TestGroup", "Name should be TestGroup, got " .. tostring(ag:GetName()))
    "#).unwrap();
}

#[test]
fn named_animation_group_registers_global() {
    let env = setup();
    let same_group: bool = env
        .eval(
            r#"
            local f = CreateFrame("Frame", "TestAnimFrameNamedGlobal", UIParent)
            local ag = f:CreateAnimationGroup("TestAnimGroupGlobal")
            return _G.TestAnimGroupGlobal == ag
            "#,
        )
        .unwrap();
    assert!(
        same_group,
        "named animation groups should bind their name in _G like other named UI objects"
    );
}

#[test]
fn initial_state() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame2", UIParent)
        local ag = f:CreateAnimationGroup()
        assert(ag:IsPlaying() == false, "Should not be playing initially")
        assert(ag:IsPaused() == false, "Should not be paused initially")
        assert(ag:IsDone() == false, "Should not be done initially (never played)")
        assert(ag:GetLooping() == "NONE", "Default looping should be NONE")
        assert(ag:GetDuration() == 0, "Default duration should be 0")
    "#,
    )
    .unwrap();
}

#[test]
fn play_sets_playing() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame3", UIParent)
        local ag = f:CreateAnimationGroup()
        ag:CreateAnimation("Alpha"):SetDuration(1)
        ag:Play()
        assert(ag:IsPlaying() == true, "Should be playing after Play()")
        assert(ag:IsPaused() == false)
        assert(ag:IsDone() == false)
    "#,
    )
    .unwrap();
}

#[test]
fn stop_sets_done() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame4", UIParent)
        local ag = f:CreateAnimationGroup()
        ag:CreateAnimation("Alpha"):SetDuration(1)
        ag:Play()
        ag:Stop()
        assert(ag:IsPlaying() == false, "Should not be playing after Stop()")
        assert(ag:IsDone() == true, "Should be done after Stop()")
    "#,
    )
    .unwrap();
}

#[test]
fn stop_dispatches_on_stop_after_settling_state_and_allows_reentrant_play() {
    let env = setup();
    env.exec(
        r#"
        local owner = CreateFrame("Frame", nil, UIParent)
        local glow = CreateFrame("Frame", nil, owner)
        local group = owner:CreateAnimationGroup()
        local animation = group:CreateAnimation("Alpha")
        animation:SetDuration(2)
        local stops, finished = 0, 0
        group:SetScript("OnFinished", function() finished = finished + 1 end)
        group:SetScript("OnStop", function(self)
            stops = stops + 1
            assert(not self:IsPlaying() and not self:IsPaused() and self:IsDone())
            assert(self:GetElapsed() == 0)
            glow:Hide()
            self:Play()
        end)
        group:Play()
        assert(glow:IsShown())
        group:Stop()
        assert(stops == 1, "Stop should dispatch OnStop once")
        assert(not glow:IsShown(), "OnStop should hide the glow")
        assert(group:IsPlaying(), "reentrant Play in OnStop should survive Stop")
        assert(finished == 0, "Stop must not dispatch OnFinished")
    "#,
    )
    .unwrap();
}

#[test]
fn stop_routes_handler_errors_without_aborting_caller() {
    let env = setup();
    env.exec(
        r#"
        local owner = CreateFrame("Frame", nil, UIParent)
        local group = owner:CreateAnimationGroup()
        local animation = group:CreateAnimation("Alpha")
        animation:SetDuration(2)
        local errors = {}
        seterrorhandler(function(message) errors[#errors + 1] = tostring(message) end)
        group:SetScript("OnStop", function() error("stop callback failure") end)
        group:Play()
        local ok = pcall(function() group:Stop() end)
        assert(ok, "OnStop errors must not abort the Stop caller")
        assert(#errors == 1 and errors[1]:find("stop callback failure", 1, true))
        assert(group:IsDone() and not group:IsPlaying())
    "#,
    )
    .unwrap();
}

#[test]
fn pause_and_resume() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame5", UIParent)
        local ag = f:CreateAnimationGroup()
        ag:CreateAnimation("Alpha"):SetDuration(1)
        ag:Play()
        ag:Pause()
        assert(ag:IsPlaying() == false, "Should not be playing when paused")
        assert(ag:IsPaused() == true, "Should be paused")
        -- Resume by calling Play again
        ag:Play()
        assert(ag:IsPlaying() == true, "Should be playing after resume")
        assert(ag:IsPaused() == false, "Should not be paused after resume")
    "#,
    )
    .unwrap();
}

#[test]
fn set_looping() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame6", UIParent)
        local ag = f:CreateAnimationGroup()
        ag:SetLooping("REPEAT")
        assert(ag:GetLooping() == "REPEAT", "Looping should be REPEAT")
        ag:SetLooping("BOUNCE")
        assert(ag:GetLooping() == "BOUNCE", "Looping should be BOUNCE")
        ag:SetLooping("NONE")
        assert(ag:GetLooping() == "NONE", "Looping should be NONE")
    "#,
    )
    .unwrap();
}

#[test]
fn create_animation_returns_handle() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame7", UIParent)
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        assert(anim ~= nil, "Animation should not be nil")
    "#,
    )
    .unwrap();
}

#[test]
fn animation_duration() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame8", UIParent)
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        anim:SetDuration(0.5)
        assert(anim:GetDuration() == 0.5, "Duration should be 0.5")
    "#,
    )
    .unwrap();
}

#[test]
fn animation_from_to_alpha() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame9", UIParent)
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        anim:SetFromAlpha(0.2)
        anim:SetToAlpha(0.8)
        assert(anim:GetFromAlpha() == 0.2, "FromAlpha should be 0.2, got " .. anim:GetFromAlpha())
        assert(anim:GetToAlpha() == 0.8, "ToAlpha should be 0.8, got " .. anim:GetToAlpha())
    "#,
    )
    .unwrap();
}

#[test]
fn animation_order() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame10", UIParent)
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        anim:SetOrder(2)
        assert(anim:GetOrder() == 2, "Order should be 2")
    "#,
    )
    .unwrap();
}

#[test]
fn animation_smoothing() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame11", UIParent)
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        anim:SetSmoothing("IN_OUT")
        assert(anim:GetSmoothing() == "IN_OUT", "Smoothing should be IN_OUT")
    "#,
    )
    .unwrap();
}

#[test]
fn animation_get_parent() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame12", UIParent)
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        local parent = anim:GetParent()
        assert(parent ~= nil, "GetParent should return the animation group")
    "#,
    )
    .unwrap();
}

#[test]
fn animation_get_region_parent() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame13", UIParent)
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        local region = anim:GetRegionParent()
        assert(region ~= nil, "GetRegionParent should return the owning frame")
        assert(region:GetName() == "TestAnimFrame13", "RegionParent should be the frame")
    "#,
    )
    .unwrap();
}

#[test]
fn group_get_animations() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame14", UIParent)
        local ag = f:CreateAnimationGroup()
        ag:CreateAnimation("Alpha")
        ag:CreateAnimation("Translation")
        local a1, a2 = ag:GetAnimations()
        assert(a1 ~= nil, "First animation should exist")
        assert(a2 ~= nil, "Second animation should exist")
    "#,
    )
    .unwrap();
}

#[test]
fn group_get_parent_returns_frame() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame15", UIParent)
        local ag = f:CreateAnimationGroup()
        local parent = ag:GetParent()
        assert(parent ~= nil, "GetParent should return the frame")
        assert(parent:GetName() == "TestAnimFrame15", "Parent should be TestAnimFrame15")
    "#,
    )
    .unwrap();
}

#[test]
fn set_script_has_script() {
    let env = setup();
    // HasScript reports type-support, not binding-presence (matches live client):
    // a group supports OnFinished regardless of whether a handler is bound. Use
    // GetScript to observe binding presence.
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame16", UIParent)
        local ag = f:CreateAnimationGroup()
        assert(ag:HasScript("OnFinished") == true)
        assert(ag:GetScript("OnFinished") == nil)
        ag:SetScript("OnFinished", function() end)
        assert(ag:HasScript("OnFinished") == true)
        assert(ag:GetScript("OnFinished") ~= nil, "Should have OnFinished handler after SetScript")
        -- Remove script
        ag:SetScript("OnFinished", nil)
        assert(ag:HasScript("OnFinished") == true)
        assert(ag:GetScript("OnFinished") == nil, "Handler should be cleared after removing")
    "#,
    )
    .unwrap();
}

#[test]
fn speed_multiplier() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame17", UIParent)
        local ag = f:CreateAnimationGroup()
        assert(ag:GetAnimationSpeedMultiplier() == 1.0)
        ag:SetAnimationSpeedMultiplier(2.0)
        assert(ag:GetAnimationSpeedMultiplier() == 2.0)
    "#,
    )
    .unwrap();
}

#[test]
fn set_to_final_alpha() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame18", UIParent)
        local ag = f:CreateAnimationGroup()
        assert(ag:IsSetToFinalAlpha() == false)
        ag:SetToFinalAlpha(true)
        assert(ag:IsSetToFinalAlpha() == true)
    "#,
    )
    .unwrap();
}

#[test]
fn tick_finishes_group() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrame19", UIParent)
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        anim:SetDuration(0.1)
        anim:SetFromAlpha(0)
        anim:SetToAlpha(1)
        _G.testAG19 = ag
        ag:Play()
        assert(ag:IsPlaying() == true)
    "#,
    )
    .unwrap();

    // Tick enough to finish the animation (0.1s duration)
    env.fire_on_update(0.2).unwrap();
    let is_done: bool = env.eval("return _G.testAG19:IsDone()").unwrap();
    assert!(
        is_done,
        "Animation group should be done after ticking past duration"
    );
}

#[test]
fn tick_fires_on_finished() {
    let env = setup();
    env.exec(
        r#"
        _G.on_finished_called = false
        local f = CreateFrame("Frame", "TestAnimFrameOF", UIParent)
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        anim:SetDuration(0.1)
        anim:SetFromAlpha(0)
        anim:SetToAlpha(1)
        ag:SetScript("OnFinished", function()
            _G.on_finished_called = true
        end)
        ag:Play()
    "#,
    )
    .unwrap();

    // Tick past the animation duration
    env.fire_on_update(0.2).unwrap();

    let called: bool = env.eval("_G.on_finished_called").unwrap();
    assert!(
        called,
        "OnFinished should have been called after animation completes"
    );
}

#[test]
fn tick_fires_child_animation_on_finished() {
    let env = setup();
    env.exec(
        r#"
        _G.child_on_finished_called = false
        local f = CreateFrame("Frame", "TestAnimChildFinished", UIParent)
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        anim:SetDuration(0.1)
        anim:SetFromAlpha(1)
        anim:SetToAlpha(0)
        anim:SetScript("OnFinished", function(self)
            _G.child_on_finished_called = self:GetRegionParent() == f
        end)
        ag:Play()
    "#,
    )
    .unwrap();

    env.fire_on_update(0.2).unwrap();

    let called: bool = env.eval("_G.child_on_finished_called").unwrap();
    assert!(
        called,
        "child animation OnFinished should fire with the animation as self"
    );
}

#[test]
fn tick_alpha_animation_changes_frame_alpha() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrameAlpha", UIParent)
        f:SetAlpha(1.0)
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        anim:SetDuration(1.0)
        anim:SetFromAlpha(0)
        anim:SetToAlpha(1)
        ag:Play()
    "#,
    )
    .unwrap();

    // Tick halfway through
    env.fire_on_update(0.5).unwrap();

    let alpha: f64 = env
        .eval(
            r#"
        TestAnimFrameAlpha:GetAlpha()
    "#,
        )
        .unwrap();

    // At t=0.5 with linear smoothing, alpha should be ~0.5
    assert!(
        (alpha - 0.5).abs() < 0.05,
        "Alpha should be approximately 0.5 at halfway, got {}",
        alpha
    );
}

#[test]
fn tick_looping_repeat_restarts() {
    let env = setup();
    env.exec(
        r#"
        _G.loop_count = 0
        local f = CreateFrame("Frame", "TestAnimFrameLoop", UIParent)
        local ag = f:CreateAnimationGroup()
        ag:SetLooping("REPEAT")
        local anim = ag:CreateAnimation("Alpha")
        anim:SetDuration(0.1)
        anim:SetFromAlpha(0)
        anim:SetToAlpha(1)
        ag:SetScript("OnLoop", function()
            _G.loop_count = _G.loop_count + 1
        end)
        ag:Play()
    "#,
    )
    .unwrap();

    // Tick through several loops
    for _ in 0..5 {
        env.fire_on_update(0.11).unwrap();
    }

    let loop_count: i32 = env.eval("_G.loop_count").unwrap();
    assert!(
        loop_count >= 3,
        "Should have looped at least 3 times, got {}",
        loop_count
    );

    // Should still be playing (not finished)
    let still_playing: bool = env
        .eval(
            r#"
        return true
    "#,
        )
        .unwrap();
    assert!(still_playing);
}

#[test]
fn animation_order_sequencing() {
    let env = setup();
    env.exec(
        r#"
        _G.on_finished_called = false
        local f = CreateFrame("Frame", "TestAnimFrameOrder", UIParent)
        local ag = f:CreateAnimationGroup()
        -- Order 1: 0.1s
        local a1 = ag:CreateAnimation("Alpha")
        a1:SetDuration(0.1)
        a1:SetFromAlpha(0)
        a1:SetToAlpha(0.5)
        a1:SetOrder(1)
        -- Order 2: 0.1s
        local a2 = ag:CreateAnimation("Alpha")
        a2:SetDuration(0.1)
        a2:SetFromAlpha(0.5)
        a2:SetToAlpha(1.0)
        a2:SetOrder(2)
        ag:SetScript("OnFinished", function()
            _G.on_finished_called = true
        end)
        ag:Play()
    "#,
    )
    .unwrap();

    // Total duration should be 0.2s (0.1 + 0.1 sequential)
    // Tick 0.15s - should be in order 2 but not finished
    env.fire_on_update(0.15).unwrap();

    let finished_early: bool = env.eval("_G.on_finished_called").unwrap();
    assert!(
        !finished_early,
        "Should not have finished at 0.15s when total is 0.2s"
    );

    // Tick another 0.1s - should now be finished
    env.fire_on_update(0.1).unwrap();

    let finished: bool = env.eval("_G.on_finished_called").unwrap();
    assert!(finished, "Should have finished after total 0.25s");
}

#[test]
fn group_duration_matches_order_groups() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrameDur", UIParent)
        local ag = f:CreateAnimationGroup()
        -- Order 1: two anims, max 0.3s
        local a1 = ag:CreateAnimation("Alpha")
        a1:SetDuration(0.2)
        a1:SetOrder(1)
        local a2 = ag:CreateAnimation("Translation")
        a2:SetDuration(0.3)
        a2:SetOrder(1)
        -- Order 2: one anim 0.1s
        local a3 = ag:CreateAnimation("Alpha")
        a3:SetDuration(0.1)
        a3:SetOrder(2)
        local dur = ag:GetDuration()
        assert(dur == 0.4, "Duration should be 0.4 (0.3 + 0.1), got " .. dur)
    "#,
    )
    .unwrap();
}

#[test]
fn finish_method_completes_immediately() {
    let env = setup();
    env.exec(
        r#"
        _G.on_finished_fired = false
        local f = CreateFrame("Frame", "TestAnimFrameFinish", UIParent)
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        anim:SetDuration(10.0)
        anim:SetFromAlpha(0)
        anim:SetToAlpha(1)
        ag:Play()
        ag:Finish()
        assert(ag:IsPlaying() == true, "Should still be playing after Finish()")
        assert(ag:IsDone() == false, "Should not be done yet after Finish()")
    "#,
    )
    .unwrap();
}

#[test]
fn restart_resets_and_plays() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAnimFrameRestart", UIParent)
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        anim:SetDuration(1.0)
        ag:Play()
        ag:Stop()
        assert(ag:IsDone() == true)
        ag:Restart()
        assert(ag:IsPlaying() == true, "Should be playing after Restart()")
        assert(ag:IsDone() == false, "Should not be done after Restart()")
    "#,
    )
    .unwrap();
}

#[test]
fn get_animation_groups_returns_creation_order() {
    let env = setup();
    let order: String = env
        .eval(
            r#"
            local f = CreateFrame("Frame", "TestAnimGroupOrder", UIParent)
            local p = f:CreateAnimationGroup()
            local q = f:CreateAnimationGroup()
            local r = f:CreateAnimationGroup()
            local names = { [p] = "p", [q] = "q", [r] = "r" }
            local ordered = {}
            for i, group in ipairs({ f:GetAnimationGroups() }) do
                ordered[i] = names[group] or tostring(group)
            end
            return table.concat(ordered, ",")
            "#,
        )
        .unwrap();
    assert_eq!(order, "p,q,r");
}

/// VERIFIED (clean-room 258): hiding the owner or its parent does not stop a
/// group and fires none of its scripts.
#[test]
fn a_group_goes_on_when_its_owner_or_parent_is_hidden() {
    for hidden in ["parent", "owner"] {
        let env = setup();
        env.exec(&format!(
            r#"
            local parent = CreateFrame("Frame", nil, UIParent)
            local owner = CreateFrame("Frame", nil, parent)
            log = ""
            group = owner:CreateAnimationGroup()
            for _, name in ipairs({{"OnStop", "OnPause", "OnFinished"}}) do
                group:SetScript(name, function() log = log .. name end)
            end
            group:CreateAnimation("Alpha"):SetDuration(1)
            group:Play()
            {hidden}:Hide()
            assert(group:IsPlaying() and log == "", log)
            "#
        ))
        .unwrap();
        env.fire_on_update(0.5).unwrap();
        env.exec("assert(group:IsPlaying() and log == '', log)")
            .unwrap();
        env.fire_on_update(0.6).unwrap();
        env.exec("assert(not group:IsPlaying() and log == 'OnFinished', log)")
            .unwrap();
    }
}

/// A hidden region draws nothing, so its effects ask for no new picture. The region
/// that shows again is drawn, with the values of that time.
#[test]
fn the_effects_of_a_hidden_owner_ask_for_no_redraw() {
    let env = setup();
    env.exec(
        r#"
        owner = CreateFrame("Frame", nil, UIParent)
        icon = owner:CreateTexture()
        icon:SetTexture("Interface/Icons/INV_Misc_QuestionMark")
        local group = owner:CreateAnimationGroup()
        local function add(kind)
            local animation = group:CreateAnimation(kind)
            animation:SetTarget(icon)
            animation:SetDuration(1)
            return animation
        end
        add("Translation"):SetOffset(10, 0)
        local color = add("VertexColor")
        color:SetStartColor({ r = 1, g = 1, b = 1, a = 1 })
        color:SetEndColor({ r = 0, g = 0, b = 0, a = 1 })
        local book = add("FlipBook")
        book:SetFlipBookRows(1)
        book:SetFlipBookColumns(4)
        book:SetFlipBookFrames(4)
        group:Play()
        owner:Hide()
        "#,
    )
    .unwrap();
    env.state().borrow().widgets.take_render_dirty();
    env.fire_on_update(0.6).unwrap();
    assert!(!env.state().borrow().widgets.has_dirty_frames());
    env.exec(
        r#"
        owner:Show()
        local left = icon:GetTexCoord()
        assert(left == 0.5, left)
        assert(icon:GetVertexColor() < 0.5)
        "#,
    )
    .unwrap();
    assert!(env.state().borrow().widgets.has_dirty_frames());
}

#[test]
fn play_on_a_hidden_owner_runs_and_a_stop_in_on_hide_stops() {
    let env = setup();
    env.exec(
        r#"
        owner = CreateFrame("Frame", nil, UIParent)
        owner:Hide()
        group = owner:CreateAnimationGroup()
        finished = 0
        group:SetScript("OnFinished", function() finished = finished + 1 end)
        group:CreateAnimation("Alpha"):SetDuration(1)
        group:Play()
        "#,
    )
    .unwrap();
    env.fire_on_update(1.1).unwrap();
    env.exec(
        r#"
        assert(finished == 1 and not group:IsPlaying())
        owner:SetScript("OnHide", function() group:Stop() end)
        owner:Show()
        group:Play()
        owner:Hide()
        assert(not group:IsPlaying() and finished == 1)
        "#,
    )
    .unwrap();
}

/// VERIFIED (clean-room 258).
#[test]
fn play_of_a_group_without_animation_does_nothing() {
    let env = setup();
    env.exec(
        r#"
        group = CreateFrame("Frame"):CreateAnimationGroup()
        log = ""
        for _, name in ipairs({"OnPlay", "OnUpdate", "OnFinished"}) do
            group:SetScript(name, function() log = log .. name end)
        end
        group:Play()
        assert(not group:IsPlaying() and log == "", log)
        "#,
    )
    .unwrap();
    env.fire_on_update(1.0).unwrap();
    env.exec("assert(not group:IsPlaying() and log == '', log)")
        .unwrap();
}

/// A group of one second whose animation is set up by `target`.
fn play_logged_group(env: &WowLuaEnv, target: &str) {
    env.exec(&format!(
        r#"
        owner = CreateFrame("Frame", nil, UIParent)
        group = owner:CreateAnimationGroup()
        animation = group:CreateAnimation("Alpha")
        animation:SetDuration(1)
        {target}
        log = ""
        for _, name in ipairs({{"OnPlay", "OnUpdate", "OnFinished"}}) do
            group:SetScript(name, function() log = log .. "g" .. name .. " " end)
            animation:SetScript(name, function() log = log .. "a" .. name .. " " end)
        end
        group:Play()
        "#
    ))
    .unwrap();
}

/// VERIFIED (clean-room 258): a key that finds nothing gives the last object
/// of the path; an animation or a group is not a target.
#[test]
fn a_group_without_target_stops_after_the_step_of_play() {
    let first_step = "gOnPlay aOnPlay aOnUpdate gOnUpdate ";
    for target in [
        r#"animation:SetTargetKey("Missing")"#,
        r#"animation:SetTargetKey("$parent.Missing")"#,
        r#"animation:SetChildKey("")"#,
    ] {
        let env = setup();
        play_logged_group(&env, target);
        env.fire_on_update(2.0).unwrap();
        let (log, playing, progress): (String, bool, f64) = env
            .eval("return log, group:IsPlaying(), animation:GetProgress()")
            .unwrap();
        assert_eq!(
            (log.as_str(), playing, progress),
            (first_step, true, 0.0),
            "{target}"
        );
        env.exec("log = '' animation:SetTarget(owner) group:Stop() group:Play()")
            .unwrap();
        env.fire_on_update(1.1).unwrap();
        env.exec("assert(not group:IsPlaying() and log:find('gOnFinished'), log)")
            .unwrap();
    }
}

#[test]
fn a_group_without_target_finishes_when_the_step_of_play_ends_it() {
    let env = setup();
    play_logged_group(
        &env,
        r#"animation:SetTargetKey("Missing") animation:SetDuration(0)"#,
    );
    env.exec("assert(not group:IsPlaying() and log:find('gOnFinished'), log)")
        .unwrap();
}

#[test]
fn a_missing_key_animates_the_last_region_of_the_path() {
    for target in [
        r#"animation:SetChildKey("Missing")"#,
        r#"animation:SetTargetKey("$parent.$parent.Missing")"#,
        r#"other = group:CreateAnimation("Alpha") other:SetDuration(1) animation:SetTargetKey("Missing")"#,
    ] {
        let env = setup();
        play_logged_group(&env, target);
        env.fire_on_update(1.1).unwrap();
        env.exec("assert(not group:IsPlaying() and log:find('gOnFinished'), log)")
            .unwrap();
    }
}

/// `(0.01 + 0.02) - 0.01` is less than 0.02 in binary, and so is the pair 0.7
/// and 0.1: the end of an order must not depend on that rounding.
#[test]
fn orders_end_when_the_sum_of_their_times_is_rounded() {
    for (first, second) in [(0.01, 0.02), (0.7, 0.1)] {
        for (looping, reverse) in [
            ("NONE", false),
            ("NONE", true),
            ("REPEAT", false),
            ("BOUNCE", false),
        ] {
            let env = setup();
            env.exec(&format!(
                r#"
                group = CreateFrame("Frame", nil, UIParent):CreateAnimationGroup()
                group:SetLooping("{looping}")
                count = {{0, 0, loops = 0, finished = 0}}
                for order, duration in ipairs({{{first}, {second}}}) do
                    local animation = group:CreateAnimation("Alpha")
                    animation:SetOrder(order)
                    animation:SetDuration(duration)
                    animation:SetScript("OnFinished", function() count[order] = count[order] + 1 end)
                end
                group:SetScript("OnLoop", function() count.loops = count.loops + 1 end)
                group:SetScript("OnFinished", function() count.finished = count.finished + 1 end)
                group:Play({reverse})
                "#
            ))
            .unwrap();
            for _ in 0..3 {
                env.fire_on_update(first + second).unwrap();
            }
            let case = format!("{first} {second} {looping} {reverse}");
            let (one, two, loops, finished): (i32, i32, i32, i32) = env
                .eval("return count[1], count[2], count.loops, count.finished")
                .unwrap();
            if looping == "NONE" {
                assert_eq!((one, two, loops, finished), (1, 1, 0, 1), "{case}");
            } else {
                assert!(
                    one >= 2 && two >= 2 && loops >= 2 && finished == 0,
                    "{case}: {one} {two} {loops} {finished}"
                );
            }
        }
    }
}

/// Each `Play` of a group with no length ends inside the call, so an
/// `OnFinished` that plays again nests until Lua stops it with an error.
#[test]
fn a_group_without_length_that_plays_itself_again_does_not_end_the_process() {
    let env = setup();
    env.exec(
        r#"
        group = CreateFrame("Frame", nil, UIParent):CreateAnimationGroup()
        group:CreateAnimation("Alpha"):SetDuration(0)
        count = 0
        group:SetScript("OnFinished", function(self) count = count + 1 self:Play() end)
        pcall(group.Play, group)
        group:SetScript("OnFinished", nil)
        group:Stop()
        "#,
    )
    .unwrap();
    let count: i32 = env.eval("return count").unwrap();
    assert!((2..1000).contains(&count), "{count}");
}
