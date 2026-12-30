//! Original Classic and Wrath `Blizzard_Calendar` over the simulator's civil date.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

fn assert_flow_has_no_lua_errors(label: &str, script: &str) {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            script,
            "lua-errors",
        ]),
    )
    .expect("failed to run wow-sim");

    lua_error_output::assert_no_lua_errors(label, &output);
}

/// `Classic/Blizzard_Calendar.lua:1425-1428` titles the shown month and `:1844-1854`
/// moves it.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn classic_calendar_shows_the_current_month_and_moves() {
    assert_flow_has_no_lua_errors(
        "calendar month",
        r#"
        assert(C_AddOns.LoadAddOn("Blizzard_Calendar"))
        ShowUIPanel(CalendarFrame)
        assert(CalendarFrame:IsShown())
        local names = { MONTH_JANUARY, MONTH_FEBRUARY, MONTH_MARCH, MONTH_APRIL, MONTH_MAY,
            MONTH_JUNE, MONTH_JULY, MONTH_AUGUST, MONTH_SEPTEMBER, MONTH_OCTOBER,
            MONTH_NOVEMBER, MONTH_DECEMBER }
        local now = C_DateAndTime.GetCurrentCalendarTime()
        assert(CalendarMonthName:GetText() == names[now.month], CalendarMonthName:GetText())
        assert(tostring(CalendarYearName:GetText()) == tostring(now.year))
        CalendarNextMonthButton:Click()
        assert(CalendarMonthName:GetText() == names[now.month % 12 + 1], CalendarMonthName:GetText())
        CalendarPrevMonthButton:Click()
        assert(CalendarMonthName:GetText() == names[now.month], CalendarMonthName:GetText())
        "#,
    );
}

/// `Classic/Blizzard_Calendar.lua:38` writes `yOffset`; `UIParentPanelManager.lua` reads `yoffset`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_panel_manager_reads_the_offset_of_the_classic_calendar() {
    assert_flow_has_no_lua_errors(
        "calendar offset",
        r#"
        assert(C_AddOns.LoadAddOn("Blizzard_Calendar"))
        ShowUIPanel(CalendarFrame)
        local offset = UIPanelWindows.CalendarFrame.yOffset
        assert(offset == 20, tostring(offset))
        local top = UIParent:GetAttribute("TOP_OFFSET")
        local expected = ClampUIPanelY(CalendarFrame, top + offset)
        assert(expected ~= ClampUIPanelY(CalendarFrame, top), "the screen is too low for this test")
        local y = select(5, CalendarFrame:GetPoint(1))
        assert(math.abs(y - expected) < 0.01, y .. " is not " .. expected)
        "#,
    );
}

/// `Classic/Blizzard_Calendar.lua:2195-2215` builds the day menu; its first
/// button opens the create frame.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn classic_calendar_day_menu_opens_the_create_event_frame() {
    assert_flow_has_no_lua_errors(
        "calendar day menu",
        r#"
        assert(C_AddOns.LoadAddOn("Blizzard_Calendar"))
        ShowUIPanel(CalendarFrame)
        local now = C_DateAndTime.GetCurrentCalendarTime()
        local today
        for index = 1, 42 do
            local button = _G["CalendarDayButton" .. index]
            if button.monthOffset == 0 and button.day == now.monthDay then today = button end
        end
        assert(today, "no button for today")
        today:Click("RightButton")
        CalendarCreateEventFrame.mode = "create"
        C_Calendar.CreatePlayerEvent()
        CalendarCreateEventFrame.dayButton = today
        CalendarFrame_ShowEventFrame(CalendarCreateEventFrame)
        assert(CalendarCreateEventFrame:IsShown(), "create frame did not open")
        CalendarCloseButton:Click()
        assert(not CalendarFrame:IsShown())
        "#,
    );
}

/// Wrath `Blizzard_Calendar.lua:1406-1409` titles the shown month from the legacy
/// `CalendarGetMonth` values.
#[cfg(feature = "client-wrath")]
#[test]
fn wrath_calendar_shows_the_current_month_and_moves() {
    assert_flow_has_no_lua_errors(
        "wrath calendar",
        r#"
        assert(LoadAddOn("Blizzard_Calendar"))
        ShowUIPanel(CalendarFrame)
        assert(CalendarFrame:IsShown())
        local names = { MONTH_JANUARY, MONTH_FEBRUARY, MONTH_MARCH, MONTH_APRIL, MONTH_MAY,
            MONTH_JUNE, MONTH_JULY, MONTH_AUGUST, MONTH_SEPTEMBER, MONTH_OCTOBER,
            MONTH_NOVEMBER, MONTH_DECEMBER }
        local _, month, day, year = CalendarGetDate()
        assert(CalendarMonthName:GetText() == names[month], CalendarMonthName:GetText())
        assert(tostring(CalendarYearName:GetText()) == tostring(year))
        CalendarNextMonthButton:Click()
        assert(CalendarMonthName:GetText() == names[month % 12 + 1], CalendarMonthName:GetText())
        CalendarPrevMonthButton:Click()
        assert(CalendarMonthName:GetText() == names[month], CalendarMonthName:GetText())
        for index = 1, 42 do
            local button = _G["CalendarDayButton" .. index]
            if button.monthOffset == 0 and button.day == day then
                button:Click()
                button:Click("RightButton")
            end
        end
        assert(CalendarFrame.selectedDay == day and CalendarFrame.selectedMonth == month)
        CalendarFilterButton:Click()
        CalendarCloseButton:Click()
        assert(not CalendarFrame:IsShown())
        "#,
    );
}

/// `Blizzard_Calendar.lua:2252-2262` opens the create frame and `:4476-4478`
/// submits it.
#[cfg(feature = "client-wrath")]
#[test]
fn wrath_calendar_creates_an_event_from_the_day_menu() {
    assert_flow_has_no_lua_errors(
        "wrath calendar create",
        r#"
        assert(LoadAddOn("Blizzard_Calendar"))
        ShowUIPanel(CalendarFrame)
        CalendarNextMonthButton:Click()
        local day
        for index = 1, 42 do
            local button = _G["CalendarDayButton" .. index]
            if button.monthOffset == 0 and button.day == 10 then day = button end
        end
        day:Click()
        day:Click("RightButton")
        CalendarDayContextMenu_CreateEvent()
        assert(CalendarCreateEventFrame:IsShown(), "create frame did not open")
        assert(CalendarEventGetCalendarType() == "PLAYER")
        assert(CalendarEventGetNumInvites() == 1)
        CalendarCreateEventTitleEdit:SetText("Raid night")
        CalendarCreateEventTitleEdit_OnTextChanged(CalendarCreateEventTitleEdit)
        CalendarEventSetType(CALENDAR_EVENTTYPE_PVP)
        assert(CalendarCanAddEvent())
        CalendarCreateEventCreateButton:Click()
        assert(CalendarIsActionPending(), "event was not submitted")
        assert(C_Calendar.CreatePlayerEvent == nil)
        CalendarCloseButton:Click()
        "#,
    );
}
