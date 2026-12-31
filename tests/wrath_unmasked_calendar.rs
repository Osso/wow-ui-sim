//! Predicted behavioral RED only; no native-date policy claim.
#![cfg(feature = "client-wrath")]
#[path = "calendar_day_events/fixtures.rs"]
mod supplied_calendar_fixture;
#[path = "wrath_unmasked_support/mod.rs"]
mod support;

use std::collections::HashMap;
use support::{env, load, run};

#[test]
fn wrath_unmasked_original_gametime_event_clears_unsupplied_invitations() {
    let env = env();
    load(&env, &["GlobalStrings.lua", "GameTime.lua"]);
    run(
        &env,
        r#"
        GameTimeFrame = CreateFrame('Button', 'CalendarEventFixture', UIParent)
        GameTimeFrame.pendingCalendarInvites = 17
        GameTimeFrame.flashInvite = true
        GameTimeCalendarInvitesTexture = GameTimeFrame:CreateTexture()
        GameTimeCalendarInvitesGlow = GameTimeFrame:CreateTexture()
        GameTimeCalendarInvitesTexture:Show()
        GameTimeCalendarInvitesGlow:Show()
        GameTimeFrame_OnEvent(GameTimeFrame, 'PLAYER_ENTERING_WORLD')
        assert(GameTimeFrame.pendingCalendarInvites == 0)
        assert(GameTimeFrame.flashInvite == false)
        assert(not GameTimeCalendarInvitesTexture:IsShown())
        assert(not GameTimeCalendarInvitesGlow:IsShown())
        "#,
    );
}

#[test]
fn wrath_unmasked_original_gametime_default_calendar_projection() {
    let env = env();
    // Friday; not the default date.
    env.state().borrow_mut().calendar_now = wow_ui_sim::c_api::c_calendar::CivilDateTime {
        year: 2010,
        month: 3,
        day: 5,
        hour: 12,
        minute: 0,
    };
    // Ordinary parent fixture; unrelated Minimap sibling scripts are not loaded.
    run(&env, "Minimap = CreateFrame('Frame', 'Minimap', UIParent)");
    load(
        &env,
        &[
            "GlobalStrings.lua",
            "Constants.lua",
            "Fonts.xml",
            "FontStyles.xml",
            "UIPanelTemplates.xml",
            "UIDropDownMenu.xml",
            "GameTime.xml",
        ],
    );
    // FrameXML/GameTime.lua:12 captures date BEFORE OnLoad; :133-148 calls
    // original OnUpdate :176-198; :246-248 writes the day into the button.
    run(
        &env,
        r#"
        local values = {CalendarGetDate()}
        assert(#values == 4)
        assert(values[1] == 6 and values[2] == 3)
        assert(values[3] == 5 and values[4] == 2010)
        assert(GameTimeFrame:GetParent() == Minimap)
        assert(GameTimeFrame:GetText() == '5')
        assert(GameTimeFrame.timeOfDay == 12 * 60)
        -- :155-173: dispatch the original registered handler, not a substitute.
        FireEvent('PLAYER_ENTERING_WORLD')
        assert(CalendarGetNumPendingInvites() == 0)
        assert(GameTimeFrame.pendingCalendarInvites == 0)
        assert(GameTimeFrame.flashInvite == false)
        assert(not GameTimeCalendarInvitesTexture:IsShown())
        assert(not GameTimeCalendarInvitesGlow:IsShown())
        assert(GameTimeFrame:GetText() == '5')
    "#,
    );
}

/// `FrameXML/GameTime.lua:155-163` shows the invite glow for the count of the supplied rows.
#[test]
fn a_supplied_calendar_invite_lights_the_original_clock_button() {
    let env = env();
    load(&env, &["GlobalStrings.lua", "GameTime.lua"]);
    run(
        &env,
        r#"
        GameTimeFrame = CreateFrame('Button', 'CalendarInviteFixture', UIParent)
        GameTimeFrame.pendingCalendarInvites = 0
        GameTimeFrame:RegisterEvent('CALENDAR_UPDATE_PENDING_INVITES')
        GameTimeFrame:SetScript('OnEvent', GameTimeFrame_OnEvent)
        GameTimeCalendarInvitesTexture = GameTimeFrame:CreateTexture()
        GameTimeCalendarInvitesGlow = GameTimeFrame:CreateTexture()
        GameTimeCalendarInvitesTexture:Hide()
        GameTimeCalendarInvitesGlow:Hide()
        "#,
    );
    let mut invite = supplied_calendar_fixture::record();
    invite.invite_status = 0;
    env.replace_calendar_day_events(HashMap::from([((0, 15), vec![invite])]))
        .unwrap();
    run(
        &env,
        r#"
        assert(CalendarGetNumPendingInvites() == 1)
        assert(GameTimeFrame.pendingCalendarInvites == 1 and GameTimeFrame.flashInvite)
        assert(GameTimeCalendarInvitesTexture:IsShown() and GameTimeCalendarInvitesGlow:IsShown())
        "#,
    );
}

/// `FrameXML/QuestLogFrame.xml:877` shows this time in the tooltip of the daily quest count.
#[test]
fn the_quest_reset_time_follows_the_supplied_schedule() {
    let env = env();
    run(
        &env,
        r#"
        assert(GetQuestResetTime() == 68400, 'noon to the next 07:00')
        A_Admin.SetWeeklyResetSchedule(3, 0)
        assert(GetQuestResetTime() == 43200, 'noon to midnight')
        "#,
    );
}
