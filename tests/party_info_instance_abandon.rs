#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use wow_ui_sim::lua_api::WowLuaEnv;

type VoteFrameState = (
    bool,
    String,
    bool,
    String,
    String,
    String,
    String,
    bool,
    f64,
    f64,
    f64,
    String,
    String,
);

#[test]
fn instance_abandon_vote_frame_uses_supplied_vote_state() {
    with_blizzard_addon_startup_shape(&["Blizzard_FrameXML"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_FrameXML"));
        env.exec(
            r#"
            A_Admin.SetInstanceAbandonVoteState(30, 18, 60, 45, 3, 2, false, true, {true, false})
            A_Admin.FireEvent("INSTANCE_ABANDON_VOTE_STARTED")
            "#,
        )
        .expect("supplied vote state should reach the Blizzard consumer");

        let state = read_vote_frame_state(env);

        assert!(state.0, "vote frame should be shown");
        assert_eq!(state.1, state.12);
        assert!(state.2, "local vote response should be shown");
        assert_eq!(state.3, state.11);
        assert_eq!(state.4, "UI-LFG-RoleIcon-Generic");
        assert_eq!(state.5, "UI-LFG-RoleIcon-Generic");
        assert_eq!(state.6, "UI-LFG-RoleIcon-Generic-Disabled");
        assert!(state.7, "vote timer popup should be shown");
        assert_eq!((state.8, state.9, state.10), (30.0, 18.0, 2.0));
    });
}

#[test]
fn original_abandon_vote_option_uses_supplied_eligibility_and_records_request() {
    with_blizzard_addon_startup_shape(&["Blizzard_UnitPopupShared"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_UnitPopupShared"));
        env.exec(
            r#"
            local option = UnitPopupPartyInstanceAbandonButtonMixin
            A_Admin.SetInstanceAbandonVoteEligibility(false)
            assert(not option:IsEnabled({}))
            option:OnClick({})
            assert(not A_Admin.IsInstanceAbandonVoteStartRequested())
            A_Admin.SetInstanceAbandonVoteEligibility(true)
            assert(option:IsEnabled({}))
            option:OnClick({})
            assert(A_Admin.IsInstanceAbandonVoteStartRequested())
        "#,
        )
        .expect("original vote option must distinguish eligibility and submit an enabled request");
    });
}

fn read_vote_frame_state(env: &WowLuaEnv) -> VoteFrameState {
    env.eval(
        r#"
                local textures = InstanceAbandonFrame.StatusFrame.textures
                local expectedVoteText = string.format(VOTE_TO_ABANDON_VOTES_NEEDED, 3)
                return InstanceAbandonFrame:IsShown(),
                       InstanceAbandonFrame.VoteText:GetText(),
                       InstanceAbandonFrame.ResponseText:IsShown(),
                       InstanceAbandonFrame.ResponseText:GetText(),
                       textures[1]:GetAtlas(),
                       textures[2]:GetAtlas(),
                       textures[3]:GetAtlas(),
                       InstanceAbandonPopup:IsShown(),
                       InstanceAbandonPopup.progressBarDuration,
                       InstanceAbandonPopup.timeleft,
                       C_PartyInfo.GetNumInstanceAbandonGroupVoteResponses(),
                       VOTE_TO_ABANDON_VOTED_YES,
                       expectedVoteText
                "#,
    )
    .expect("vote frame state should be observable")
}

#[test]
fn original_abandon_vote_cooldown_tooltip() {
    with_blizzard_addon_startup_shape(&["Blizzard_UnitPopupShared"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_UnitPopupShared"));
        env.exec(r#"
            local option = UnitPopupPartyInstanceAbandonButtonMixin
            local function tooltip(duration, remaining)
                A_Admin.SetGroupActivityState('{"abandonVoteCooldown":{"durationSeconds":'..duration..',"timeLeftSeconds":'..remaining..'}}')
                local full, left = C_PartyInfo.GetInstanceAbandonVoteCooldownTime()
                assert(full == duration and left == remaining)
                return option:GetTooltipText()
            end
            local formatter = CreateFromMixins(SecondsFormatterMixin)
            formatter:Init(0, SecondsFormatter.Abbreviation.None, false, true)
            assert(tooltip(60,15) == VOTE_TO_ABANDON_ON_COOLDOWN:format(formatter:Format(15)))
            assert(tooltip(120,45) == VOTE_TO_ABANDON_ON_COOLDOWN:format(formatter:Format(45)))
            A_Admin.SetGroupActivityState('{}')
            assert(select('#', C_PartyInfo.GetInstanceAbandonVoteCooldownTime()) == 0)
        "#).unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn original_delve_companion_slot_tracks_delve_progress() {
    with_blizzard_addon_startup_shape(
        &["Blizzard_DelvesCompanionConfiguration"],
        &[],
        |env, loaded| {
            assert!(
                loaded
                    .iter()
                    .any(|name| name == "Blizzard_DelvesCompanionConfiguration")
            );
            env.exec(r#"
            local slot = CreateFromMixins(CompanionConfigSlotTemplateMixin)
            A_Admin.SetGroupActivityState('{"delveInProgress":true}')
            slot:CheckToggleAllowed()
            assert(slot.toggleNotAllowed and slot.tooltipError == DELVES_ERR_MUST_USE_SUPPLIES)
            A_Admin.SetGroupActivityState('{"delveInProgress":true,"nearbyCreatures":{"207283":[{"x":50,"y":60,"distance":30},{"x":5,"y":7,"distance":9}]}}')
            local x,y,d = ClosestUnitPosition(207283)
            assert(x == 5 and y == 7 and d == 9)
            slot:CheckToggleAllowed()
            assert(not slot.toggleNotAllowed)
            A_Admin.SetGroupActivityState('{"delveInProgress":true,"nearbyCreatures":{"207283":[{"x":50,"y":60,"distance":30}]}}')
            x,y,d = ClosestUnitPosition(207283)
            assert(x == 50 and y == 60 and d == 30)
            slot:CheckToggleAllowed()
            assert(slot.toggleNotAllowed)
            A_Admin.SetGroupActivityState('{"delveInProgress":true,"delveComplete":true}')
            slot:CheckToggleAllowed()
            assert(not slot.toggleNotAllowed and not C_PartyInfo.IsDelveInProgress())
        "#).unwrap();
        },
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_delve_activity_and_closest_positions_use_snapshot() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        A_Admin.SetGroupActivityState('{"delveInProgress":true,"nearbyCreatures":{"100":[{"x":2,"y":3,"distance":2},{"x":8,"y":9,"distance":6}],"200":[{"x":4,"y":5,"distance":4}]}}')
        local x,y,d = ClosestUnitPosition(100)
        assert(x == 2 and y == 3 and d == 2)
        x,y,d = ClosestUnitPosition(200)
        assert(x == 4 and y == 5 and d == 4)
        assert(select('#',ClosestUnitPosition(300)) == 0)
        assert(C_PartyInfo.IsDelveInProgress())
        A_Admin.SetGroupActivityState('{"delveComplete":true}')
        assert(not C_PartyInfo.IsDelveInProgress())
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_leaver_popup_tracks_supplied_warning_deadline() {
    with_blizzard_addon_startup_shape(&["Blizzard_FrameXML"], &[], |env, _| {
        env.exec(r#"
            A_Admin.SetManualClock(4294967)
            local name = 'WARN_LEAVE_RESTRICTED_CHALLENGE_MODE'
            A_Admin.SetLeaverWarningTimeLeft(19)
            assert(math.abs(StaticPopup_FindVisible(name).timeleft - 19) < 0.001, 'first warning duration')
            A_Admin.SetLeaverWarningTimeLeft(0)
            assert(not StaticPopup_FindVisible(name), 'ended warning must hide')
            A_Admin.SetLeaverWarningTimeLeft(7)
            assert(math.abs(StaticPopup_FindVisible(name).timeleft - 7) < 0.001, 'second warning duration')
            A_Admin.AdvanceTime(6.5)
            assert(math.abs(C_ChallengeMode.GetLeaverPenaltyWarningTimeLeft() - 0.5) < 0.001)
            A_Admin.AdvanceTime(0.5)
            assert(C_ChallengeMode.GetLeaverPenaltyWarningTimeLeft() == 0)
            A_Admin.SetLeaverWarningTimeLeft(0)
            assert(not StaticPopup_FindVisible(name))
        "#).unwrap();
    });
}
