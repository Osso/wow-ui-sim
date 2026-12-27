//! Predicted behavioral RED only; no native-date policy claim.
#![cfg(feature = "client-wrath")]
#[path = "wrath_unmasked_support/mod.rs"]
mod support;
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
        assert(CalendarGetNumPendingInvites() == C_Calendar.GetNumPendingInvites())
        assert(GameTimeFrame.pendingCalendarInvites == 0)
        assert(GameTimeFrame.flashInvite == false)
        assert(not GameTimeCalendarInvitesTexture:IsShown())
        assert(not GameTimeCalendarInvitesGlow:IsShown())
        assert(GameTimeFrame:GetText() == '5')
    "#,
    );
}
