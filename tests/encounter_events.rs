use wow_ui_sim::{c_api::c_encounter_events::EncounterEvent, lua_api::WowLuaEnv};

// Explicit test inputs only, not native catalog data.
pub(crate) fn fixture() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    let row = EncounterEvent {
        enabled: true,
        spell_id: 19750,
        icon_file_id: 81234,
        severity: 2,
        icons: 4,
    };
    env.state().borrow_mut().encounter_events.extend([
        (1, row),
        (
            2,
            EncounterEvent {
                enabled: false,
                spell_id: 133,
                ..row
            },
        ),
    ]);
    env
}

#[test]
fn encounter_events_read_supplied_records() {
    let env = fixture();
    env.exec(
        r#"
        local ids = C_EncounterEvents.GetEventList()
        assert(#ids == 2 and ids[1] ~= ids[2])
        for _, id in ipairs(ids) do
            assert(C_EncounterEvents.HasEventInfo(id))
            local info = C_EncounterEvents.GetEventInfo(id)
            assert(info.encounterEventID == id and info.enabled == (id == 1))
            local spell = id == 1 and 19750 or 133
            assert(info.spellID == spell and info.iconFileID == 81234)
            assert(info.severity == 2 and info.icons == 4)
            info.spellID = 0
            assert(C_EncounterEvents.GetEventInfo(id).spellID == spell)
        end
    "#,
    )
    .unwrap();
    env.state().borrow_mut().encounter_events.remove(&1);
    env.exec(
        "assert(not C_EncounterEvents.HasEventInfo(1) and #C_EncounterEvents.GetEventList() == 1)",
    )
    .unwrap();
}

#[test]
fn encounter_events_admin_input_supplies_the_records() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local events = C_EncounterEvents
        local magic = Enum.EncounterEventIconmask.MagicEffect
        assert(#events.GetEventList() == 0)
        A_Admin.SetEncounterEvent(20, {spellID=19750, severity=1, icons=magic, enabled=false})
        A_Admin.SetEncounterEvent(10, {spellID=133, iconFileID=81234})
        A_Admin.SetEncounterEvent(30, {spellID=4294967295})
        local ids = events.GetEventList()
        assert(#ids == 3 and ids[1] == 10 and ids[2] == 20 and ids[3] == 30)
        local dispel = events.GetEventInfo(20)
        assert(dispel.icons == magic and dispel.severity == 1 and dispel.enabled == false)
        assert(dispel.spellID == 19750 and dispel.iconFileID == 135907, 'icon of the spell')
        local plain = events.GetEventInfo(10)
        assert(plain.iconFileID == 81234 and plain.enabled == true)
        assert(plain.severity == 0 and plain.icons == 0)
        assert(events.GetEventInfo(30) == nil, 'no spell record')
        A_Admin.SetEncounterEvent(20)
        assert(not events.HasEventInfo(20) and #events.GetEventList() == 2)
        assert(not pcall(A_Admin.SetEncounterEvent, 1, {}))
        assert(not pcall(A_Admin.SetEncounterEvent, 'x', {spellID=133}))
    "#,
        )
        .unwrap();
}

#[test]
fn encounter_events_color_override_round_trip_and_clear() {
    fixture()
        .exec(
            r#"
        local trigger = Enum.EncounterEventColorTrigger.TextWarning
        C_EncounterEvents.SetEventColor(1, trigger, {r=0.11, g=0.22, b=0.33})
        local color = C_EncounterEvents.GetEventColor(1, trigger)
        local r, g, b = color:GetRGBA()
        assert(r == 0.11 and g == 0.22 and b == 0.33)
        assert(C_EncounterEvents.GetEventInfo(1).color == nil)
        C_EncounterEvents.SetEventColor(1, trigger, nil)
        assert(C_EncounterEvents.GetEventColor(1, trigger) == nil)
    "#,
        )
        .unwrap();
}

#[test]
fn encounter_events_colors_are_separate_per_trigger() {
    fixture()
        .exec(
            r#"
        local T = Enum.EncounterEventColorTrigger
        C_EncounterEvents.SetEventColor(1, T.TextWarning, {r=0.1, g=0, b=0})
        C_EncounterEvents.SetEventColor(1, T.TimelineEvent, {r=0.2, g=0, b=0})
        assert(C_EncounterEvents.GetEventColor(1, T.TextWarning).r == 0.1)
        assert(C_EncounterEvents.GetEventColor(1, T.TimelineEvent).r == 0.2)
        assert(C_EncounterEvents.GetEventColor(1, T.TimelineEventHighlight) == nil)
        assert(C_EncounterEvents.GetEventColor(2, T.TextWarning) == nil)
        C_EncounterEvents.SetEventColor(1, T.TextWarning, nil)
        assert(C_EncounterEvents.GetEventColor(1, T.TextWarning) == nil)
        assert(C_EncounterEvents.GetEventColor(1, T.TimelineEvent).r == 0.2)
    "#,
        )
        .unwrap();
}

#[test]
fn encounter_events_color_calls_reject_bad_arguments() {
    fixture()
        .exec(
            r#"
        local events = C_EncounterEvents
        for _, trigger in ipairs({'none', 3, -1, {}}) do
            assert(not pcall(events.GetEventColor, 1, trigger))
            assert(not pcall(events.SetEventColor, 1, trigger, {r=1, g=1, b=1}))
        end
        assert(not pcall(events.GetEventColor, 1))
        assert(not pcall(events.SetEventColor, 1, {r=1, g=1, b=1}))
        assert(not pcall(events.SetEventColor, 1, 0, 'red'))

        events.SetEventColor(999, 0, {r=1, g=1, b=1})
        assert(select('#', events.GetEventColor(999, 0)) == 1)
        assert(events.GetEventColor(999, 0) == nil)
        assert(select('#', events.GetEventColor(1, 0)) == 1)
        assert(events.GetEventColor(1, 0) == nil)
    "#,
        )
        .unwrap();
}

#[cfg(feature = "retail-12-1-0")]
#[test]
fn timeline_event_color_without_override_follows_the_view() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local timeline = C_EncounterTimeline
        local id = timeline.AddScriptEvent({spellID=19750, iconFileID=135907, duration=10, severity=2})
        local function rgb(trigger)
            return timeline.GetEventColor(id, trigger):GetRGB()
        end
        timeline.SetViewType(Enum.EncounterTimelineViewType.Timeline)
        local r, g, b = rgb(Enum.EncounterEventColorTrigger.TimelineEventHighlight)
        assert(r == 1 and g == 1 and b == 1, 'spell name color')
        timeline.SetViewType(Enum.EncounterTimelineViewType.Bars)
        r, g, b = rgb()
        assert(math.abs(r - 204 / 255) < 1e-6 and math.abs(g - 26 / 255) < 1e-6
            and math.abs(b - 26 / 255) < 1e-6, 'timer color')
        assert(not pcall(rgb, 3))
        assert(timeline.GetEventColor(id + 1) == nil)
    "#,
        )
        .unwrap();
}

#[test]
fn encounter_events_sound_override_and_playback_handle() {
    fixture()
        .exec(
            r#"
        C_EncounterEvents.SetEventSound(1, 0, {file=12345, channel='SFX', volume=0.75})
        local sound = C_EncounterEvents.GetEventSound(1, 0)
        assert(sound.file == 12345 and sound.channel == 'SFX' and sound.volume == 0.75)
        assert(C_EncounterEvents.GetEventInfo(1).sound == nil)
        local first = C_EncounterEvents.PlayEventSound(1, 0)
        assert(first > 0 and C_EncounterEvents.PlayEventSound(1, 0) == first + 1)
        C_EncounterEvents.SetEventSound(1, 0, nil)
        assert(C_EncounterEvents.GetEventSound(1, 0) == nil)
        assert(C_EncounterEvents.PlayEventSound(1, 0) == nil)
    "#,
        )
        .unwrap();
}

#[test]
fn encounter_events_invalid_ids() {
    fixture()
        .exec(
            r#"
        local bad = 'not-a-number'
        C_EncounterEvents.SetEventColor(bad, 0, {r=1, g=1, b=1})
        C_EncounterEvents.SetEventSound(bad, '0', {file=42})
        assert(not C_EncounterEvents.HasEventInfo(bad))
        assert(not pcall(C_EncounterEvents.GetEventInfo, bad))
        assert(C_EncounterEvents.GetEventColor(bad, 0) == nil)
        assert(C_EncounterEvents.GetEventSound(bad, '0') == nil)
    "#,
        )
        .unwrap();
}
