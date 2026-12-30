//! What a group does when its `OnPlay` script changes it.
use wow_ui_sim::lua_api::WowLuaEnv;

/// VERIFIED (clean-room 263): the stop only leaves a request, which also blocks
/// later calls. INFERRED: the group plays on.
#[test]
fn a_stop_inside_on_play_does_not_stop_the_group() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local owner = CreateFrame("Frame")
        group = owner:CreateAnimationGroup()
        local animation = group:CreateAnimation("Alpha")
        animation:SetDuration(1)
        local calls = 0
        group:SetScript("OnPlay", function(self, ...)
            calls = calls + 1
            assert(self == group and select('#', ...) == 0)
            assert(self:IsPlaying() and not self:IsPaused() and not self:IsDone())
            assert(self:IsReverse())
            self:Play(true)
            assert(calls == 1, "already-playing calls must not redispatch")
            self:Stop()
            assert(self:IsPlaying())
        end)
        stopped, finished = 0, 0
        group:SetScript("OnStop", function() stopped = stopped + 1 end)
        group:Play(true)
        assert(calls == 1 and group:IsPlaying())
        group:Stop()
        assert(stopped == 0 and group:IsPlaying(), "the request blocks later calls")
        group:SetScript("OnFinished", function() finished = finished + 1 end)
    "#,
    )
    .unwrap();
    env.fire_on_update(2.0).unwrap();
    env.exec("assert(finished == 1 and stopped == 0 and group:IsDone())")
        .unwrap();
}

#[test]
fn animation_on_play_routes_set_playing_and_play() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local group = CreateFrame("Frame"):CreateAnimationGroup()
        group:CreateAnimation("Alpha"):SetDuration(1)
        local calls = 0
        group:SetScript("OnPlay", function(self)
            assert(self == group and self:IsPlaying() and not self:IsPaused())
            calls = calls + 1
        end)
        group:SetPlaying(true)
        assert(calls == 1 and not group:IsReverse(), "the argument is not the direction")
        group:SetPlaying(true)
        assert(calls == 1)
        group:Pause()
        group:Play()
        assert(calls == 2)
        group:Stop()
        group:Play()
        assert(calls == 3)
    "#,
    )
    .unwrap();
}

// Only the Retail, PTR and Forever manifests list Blizzard_PlayerSpells.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn class_talent_sheen_uses_manual_synced_offsets_on_show() {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec(r#"
        A_Admin.SetManualClock(0)
        PlayerSpellsUtil.ToggleClassTalentFrame()
        local findSheen
        findSheen = function(frame)
            if frame.BorderSheen and frame.BorderSheen.Anim then return frame.BorderSheen.Anim end
            for _, child in ipairs({frame:GetChildren()}) do
                local group = findSheen(child)
                if group then return group end
            end
        end
        local group = findSheen(PlayerSpellsFrame.TalentsFrame)
        assert(group and group:IsPlaying(), "ClassTalentButtonArtMixin.OnShow must start the XML sheen")
        local first = group:GetElapsed()
        A_Admin.AdvanceTime(0.25)
        PlayerSpellsUtil.ToggleClassTalentFrame()
        assert(not group:IsPlaying(), "closing talents must stop the original sheen")
        PlayerSpellsUtil.ToggleClassTalentFrame()
        local second = group:GetElapsed()
        assert(first < 0.01 and second > first + 0.20, "second OnShow must use the synced offset")
        assert(second < group:GetDuration())
    "#).unwrap();
}
