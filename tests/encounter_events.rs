use wow_ui_sim::{c_api::c_encounter_events::EncounterEvent, lua_api::WowLuaEnv};

// Explicit test inputs only, not native catalog data.
pub(crate) fn fixture() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    let row = EncounterEvent {
        enabled: true,
        spell_id: 91901,
        icon_file_id: 81234,
        severity: 2,
        icons: 4,
    };
    let mut state = env.state().borrow_mut();
    state.encounter_events.insert(1, row);
    state.encounter_events.insert(
        2,
        EncounterEvent {
            enabled: false,
            spell_id: 91902,
            ..row
        },
    );
    drop(state);
    env
}

#[test]
fn encounter_events_read_supplied_records() {
    let env = fixture();
    env.exec(
        r#"
        local ids = C_EncounterEvents.GetEventList()
        assert(ids[1] == 1 and ids[2] == 2)
        Listed = #ids
        for id = 1, 2 do
            assert(C_EncounterEvents.HasEventInfo(id))
            local info = C_EncounterEvents.GetEventInfo(id)
            assert(info.encounterEventID == id and info.enabled == (id == 1))
            assert(info.spellID == 91900 + id and info.iconFileID == 81234)
            assert(info.severity == 2 and info.icons == 4)
            info.spellID = 0
            assert(C_EncounterEvents.GetEventInfo(id).spellID == 91900 + id)
        end
    "#,
    )
    .unwrap();
    env.state().borrow_mut().encounter_events.remove(1);
    env.exec(
        r#"
        local ids = C_EncounterEvents.GetEventList()
        assert(not C_EncounterEvents.HasEventInfo(1))
        assert(ids[1] == 2 and #ids == Listed - 1)
    "#,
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
        local magic = 8 -- Enum.EncounterEventIconmask.MagicEffect
        local native = #events.GetEventList()
        A_Admin.SetEncounterEvent(5020, {spellID=19750, severity=1, icons=magic, enabled=false})
        A_Admin.SetEncounterEvent(5010, {spellID=133, iconFileID=81234})
        A_Admin.SetEncounterEvent(5030, {spellID=4294967295})
        local ids = events.GetEventList()
        assert(#ids == native + 3)
        assert(ids[native + 1] == 5010 and ids[native + 2] == 5020 and ids[native + 3] == 5030)
        local dispel = events.GetEventInfo(5020)
        assert(dispel.icons == magic and dispel.severity == 1 and dispel.enabled == false)
        assert(dispel.spellID == 19750 and dispel.iconFileID == 135907, 'icon of the spell')
        local plain = events.GetEventInfo(5010)
        assert(plain.iconFileID == 81234 and plain.enabled == true)
        assert(plain.severity == 0 and plain.icons == 0)
        assert(events.GetEventInfo(5030).iconFileID == 0, 'spell outside the catalogue')
        A_Admin.SetEncounterEvent(5020)
        assert(not events.HasEventInfo(5020) and #events.GetEventList() == native + 2)
        assert(not pcall(A_Admin.SetEncounterEvent, 1, {}))
        assert(not pcall(A_Admin.SetEncounterEvent, 'x', {spellID=133}))
    "#,
        )
        .unwrap();
}

/// Rows of DB2 `EncounterEvent` with the SpellMisc icons of their spells; row 692
/// differs between Retail and PTR. Row 497 has its own icon. The spells of 8 rows
/// have no record.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn encounter_events_native_rows_are_listed() {
    let spell_692 = if cfg!(feature = "client-ptr") {
        1_289_059
    } else {
        1_327_777
    };
    WowLuaEnv::new()
        .unwrap()
        .exec(&format!(
            r#"
        local events = C_EncounterEvents
        local ids = events.GetEventList()
        assert(#ids == 893 and ids[1] == 1 and ids[893] == 1091, #ids)
        local dispel = events.GetEventInfo(67)
        assert(dispel.spellID == 1235548 and dispel.severity == 0 and dispel.enabled == true)
        assert(dispel.icons == 8 and dispel.iconFileID == 7636557) -- MagicEffect
        assert(events.GetEventInfo(8).enabled == false)
        assert(events.GetEventInfo(497).iconFileID == 7636524, 'icon of the row')
        local other = events.GetEventInfo(692)
        assert(other.spellID == {spell_692} and other.iconFileID == 1029585)
        assert(select('#', events.GetEventInfo(72)) == 0, 'spell without record')
        assert(events.HasEventInfo(72) and tContains(ids, 72)) -- needs only the row
        local undescribed, without_icon = {{}}, {{}}
        for _, id in ipairs(ids) do
            if select('#', events.GetEventInfo(id)) == 0 then
                table.insert(undescribed, id)
            elseif events.GetEventInfo(id).iconFileID == 0 then
                table.insert(without_icon, id)
            end
        end
        undescribed = table.concat(undescribed, ',')
        assert(undescribed == '72,371,383,417,418,449,450,968', undescribed)
        -- Row 1091 has a spell record and no SpellMisc row.
        assert(table.concat(without_icon, ',') == '1091')
    "#
        ))
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn encounter_events_admin_changes_native_rows_per_environment() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local events = C_EncounterEvents
        A_Admin.SetEncounterEvent(67, {spellID=19750})
        local changed = events.GetEventInfo(67)
        assert(changed.spellID == 19750 and changed.icons == 0)
        assert(changed.iconFileID == 135907, 'spell of the catalogue')
        A_Admin.SetEncounterEvent(67, {spellID=426734})
        assert(events.GetEventInfo(67).iconFileID == 136181, 'spell of another row')
        A_Admin.SetEncounterEvent(67, {spellID=4294967295})
        assert(events.GetEventInfo(67).iconFileID == 0, 'no icon of the replaced row')
        A_Admin.SetEncounterEvent(72, {spellID=4294967295})
        assert(events.GetEventInfo(72).spellID == 4294967295, 'a host record is described')
        assert(#events.GetEventList() == 893)
        A_Admin.SetEncounterEvent(67)
        assert(not events.HasEventInfo(67) and #events.GetEventList() == 892)
    "#,
        )
        .unwrap();
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        assert(C_EncounterEvents.GetEventInfo(67).spellID == 1235548)
        assert(#C_EncounterEvents.GetEventList() == 893)
    "#,
        )
        .unwrap();
}

#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
#[test]
fn encounter_events_list_is_empty_without_native_rows() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            "assert(#C_EncounterEvents.GetEventList() == 0 and \
                not C_EncounterEvents.HasEventInfo(67))",
        )
        .unwrap();
}

#[test]
fn encounter_events_color_override_round_trip_and_clear() {
    fixture()
        .exec(
            r#"
        local trigger = 0 -- Enum.EncounterEventColorTrigger.TextWarning
        C_EncounterEvents.SetEventColor(1, trigger, {r=0.11, g=0.22, b=0.33})
        local color = C_EncounterEvents.GetEventColor(1, trigger)
        local r, g, b = color.r, color.g, color.b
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
        -- Enum.EncounterEventColorTrigger, which Wrath does not define.
        local T = {TextWarning=0, TimelineEvent=1, TimelineEventHighlight=2}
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
            local color = timeline.GetEventColor(id, trigger)
            return color.r, color.g, color.b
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
