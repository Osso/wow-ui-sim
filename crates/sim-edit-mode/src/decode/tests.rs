use super::*;

const PROFILES: [EditModeProfile; 4] = [
    EditModeProfile::Retail,
    EditModeProfile::Ptr,
    EditModeProfile::Classic,
    EditModeProfile::WowForever,
];
/// Clients with version 5 files and one bank of slots per interface style.
const VERSIONED: [EditModeProfile; 2] = [EditModeProfile::Ptr, EditModeProfile::WowForever];
const FIVE_SLOTS: [EditModeProfile; 2] = [EditModeProfile::Retail, EditModeProfile::Classic];

fn layout_names(layouts: &[LayoutRow]) -> Vec<&str> {
    layouts
        .iter()
        .map(|layout| string_field(&layout.value, "layoutName"))
        .collect()
}

fn string_field<'a>(value: &'a EditModeValue, name: &str) -> &'a str {
    match value.field(name) {
        Some(EditModeValue::String(text)) => text,
        other => panic!("{name}: {other:?}"),
    }
}

fn number_field(value: &EditModeValue, name: &str) -> Option<f64> {
    value.field(name).and_then(EditModeValue::number)
}

fn systems(layout: &LayoutRow) -> Vec<EditModeValue> {
    let systems = layout.value.field("systems").expect("systems").clone();
    systems.table_values().expect("system table")
}

/// The one system of the one layout in `text`.
fn only_system(text: &str, profile: EditModeProfile) -> EditModeValue {
    let parsed = decode_account_file(Some(text), profile);
    assert_eq!(parsed.problem, None, "{profile:?} {text}");
    assert_eq!(parsed.layouts.len(), 1, "{profile:?} {text}");
    let mut systems = systems(&parsed.layouts[0]);
    assert_eq!(systems.len(), 1, "{profile:?} {text}");
    systems.remove(0)
}

fn anchor(point: &str, relative_point: &str, to: &str, x: f64, y: f64) -> EditModeValue {
    let text = |text: &str| EditModeValue::String(text.to_owned());
    EditModeValue::object([
        ("point", text(point)),
        ("relativePoint", text(relative_point)),
        ("relativeTo", text(to)),
        ("offsetX", EditModeValue::Number(x)),
        ("offsetY", EditModeValue::Number(y)),
    ])
}

fn settings_of(encoded: &str, profile: EditModeProfile) -> Vec<(u8, f64)> {
    decode_settings(encoded, profile.file_format().repeated_setting)
}

#[test]
fn a_layout_name_has_a_byte_length_and_can_contain_spaces() {
    for profile in PROFILES {
        let text = "2 0 4 Beta 0 8 My Alpha 0 3 1 2 0 2 \u{e9} 0 1 7 0\0 1 Z 0";
        let parsed = decode_account_file(Some(text), profile);
        assert_eq!(parsed.problem, None, "{profile:?}");
        let names = layout_names(&parsed.layouts);
        assert_eq!(names, ["Beta", "My Alpha", "1 2", "\u{e9}", "7"]);
    }
}

#[test]
fn a_layout_name_length_outside_the_limits_is_damage() {
    for (profiles, longest) in [(VERSIONED, 49), (FIVE_SLOTS, 50)] {
        for profile in profiles {
            for (length, valid) in [(0, false), (longest, true), (longest + 1, false)] {
                let text = format!("2 0 {length} {} 0", "n".repeat(length));
                let parsed = decode_account_file(Some(&text), profile);
                assert_eq!(parsed.problem.is_none(), valid, "{profile:?} {length}");
                assert_eq!(parsed.layouts.len(), usize::from(valid));
            }
        }
    }
}

#[test]
fn layouts_before_a_damaged_one_stay() {
    for profile in PROFILES {
        for damaged in [
            "3 New 1",
            "4 New 0",
            "2 New 0",
            "3 New",
            "3",
            "x",
            "3 New 1 8 -1 1",
        ] {
            let text = format!("2 0 1 A 0 {damaged}");
            let parsed = decode_account_file(Some(&text), profile);
            assert_eq!(
                layout_names(&parsed.layouts),
                ["A"],
                "{profile:?} {damaged}"
            );
            assert!(parsed.problem.is_some(), "{profile:?} {damaged}");
        }
    }
}

#[test]
fn a_system_keeps_both_anchors_and_its_settings() {
    for profile in PROFILES {
        let text = "2 0 1 A 1 0 1 0 4 7 UIParent 12.5 -34 -1 ##%&";
        let system = only_system(text, profile);
        assert_eq!(number_field(&system, "system"), Some(0.0));
        assert_eq!(number_field(&system, "systemIndex"), Some(2.0));
        let first = anchor("CENTER", "BOTTOM", "UIParent", 12.5, -34.0);
        assert_eq!(system.field("anchorInfo"), Some(&first));
        assert_eq!(system.field("anchorInfo2"), Some(&EditModeValue::Nil));
        let settings = [setting_record(0.0, 0.0), setting_record(2.0, 3.0)];
        let settings = EditModeValue::array(settings.to_vec());
        assert_eq!(system.field("settings"), Some(&settings));

        let text = "2 0 1 A 1 12 -1 1 0 2 UIParent 1 2 8 6 WorldFrame 3.5 4.5 #";
        let system = only_system(text, profile);
        assert_eq!(system.field("systemIndex"), Some(&EditModeValue::Nil));
        let first = anchor("TOPLEFT", "TOPRIGHT", "UIParent", 1.0, 2.0);
        let second = anchor("BOTTOMRIGHT", "BOTTOMLEFT", "WorldFrame", 3.5, 4.5);
        assert_eq!(system.field("anchorInfo"), Some(&first));
        assert_eq!(system.field("anchorInfo2"), Some(&second));
    }
}

#[test]
fn only_the_status_tracking_bar_away_from_its_default_is_hidden() {
    for (system, flag, hidden) in [(15, 0, true), (15, 1, false), (14, 0, false)] {
        let text = format!("2 0 1 A 1 {system} 0 {flag} 4 4 UIParent 0 0 -1 #");
        let system = only_system(&text, EditModeProfile::Retail);
        assert_eq!(
            system.field("hidden"),
            Some(&EditModeValue::Boolean(hidden))
        );
        let default = system.field("isInDefaultPosition");
        assert_eq!(default, Some(&EditModeValue::Boolean(flag == 1)));
    }
}

#[test]
fn a_repeated_setting_extends_its_value() {
    for profile in PROFILES {
        let (repeated_once, repeated_twice) = if VERSIONED.contains(&profile) {
            (100.0, 10.0 + 90.0 + 2.0 * 8100.0)
        } else {
            (931.0, (10.0 * 93.0 + 1.0) * 93.0 + 2.0)
        };
        assert_eq!(settings_of("(-($", profile), [(5, repeated_once)]);
        assert_eq!(settings_of("(-($(%", profile), [(5, repeated_twice)]);
        let separate = settings_of("(-#$(%", profile);
        assert_eq!(separate, [(5, 10.0), (0, 1.0), (5, 2.0)]);
        assert_eq!(settings_of("#$\"%", profile), [(0, 181.0)]);
        assert!(settings_of("\"%#!#", profile).is_empty());
    }
}

#[test]
fn files_before_version_two_are_updated() {
    for profile in PROFILES {
        for (version, value) in [(0, 9.0), (1, 3.0)] {
            let text = format!("{version} 0 1 A 1 13 -1 0 4 4 MainMenuBar 0 0 #&%&");
            let system = only_system(&text, profile);
            let anchor = system.field("anchorInfo").expect("anchor");
            assert_eq!(string_field(anchor, "relativeTo"), "MainActionBar");
            let settings = system.field("settings").cloned();
            let settings = settings.and_then(EditModeValue::table_values).unwrap();
            assert_eq!(
                settings,
                [setting_record(0.0, 3.0), setting_record(2.0, value)]
            );
        }
        let text = "2 0 1 A 1 13 -1 0 4 4 MainMenuBar 0 0 -1 %&";
        let system = only_system(text, profile);
        let anchor = system.field("anchorInfo").expect("anchor");
        assert_eq!(string_field(anchor, "relativeTo"), "MainMenuBar");
    }
}

#[test]
fn the_interface_style_exists_from_version_four_on() {
    for profile in VERSIONED {
        for version in [4, 5] {
            for (token, style) in [(0, 0.0), (1, 1.0), (2, 0.0), (257, 0.0), (-1, 0.0)] {
                let text = format!("{version} 1 7 5 My UI {token} 0");
                let parsed = decode_account_file(Some(&text), profile);
                assert_eq!(parsed.problem, None);
                assert_eq!(parsed.settings, [setting_record(0.0, 7.0)]);
                assert_eq!(layout_names(&parsed.layouts), ["My UI"]);
                let layout = &parsed.layouts[0];
                assert_eq!(number_field(&layout.value, "interfaceStyle"), Some(style));
                assert_eq!(layout.interface_style(), style, "{token}");
            }
        }
        let parsed = decode_account_file(Some("3 0 1 A 0"), profile);
        let style = parsed.layouts[0].value.field("interfaceStyle");
        assert_eq!(style, Some(&EditModeValue::Nil));
    }
}

#[test]
fn a_newer_version_skips_the_whole_file() {
    for (profiles, newest) in [(VERSIONED, 5), (FIVE_SLOTS, 2)] {
        for profile in profiles {
            let text = format!("{} 1 9 1 A 0", newest + 1);
            let parsed = decode_account_file(Some(&text), profile);
            assert!(parsed.settings.is_empty() && parsed.layouts.is_empty());
            assert!(parsed.problem.is_some());
        }
    }
}

#[test]
fn damaged_settings_keep_the_values_before_the_damage() {
    for profile in PROFILES {
        for (text, values, damaged) in [
            ("", vec![], false),
            ("1.5 1 9", vec![], true),
            ("2", vec![], true),
            ("2 -1", vec![], true),
            ("2 3 9 8", vec![9.0, 8.0], true),
            ("2 3 9 x 8", vec![9.0], true),
            ("2 1 9", vec![9.0], false),
        ] {
            let parsed = decode_account_file(Some(text), profile);
            let expected: Vec<_> = values
                .into_iter()
                .enumerate()
                .map(|(setting, value)| setting_record(setting as f64, value))
                .collect();
            assert_eq!(parsed.settings, expected, "{text}");
            assert_eq!(parsed.problem.is_some(), damaged, "{text}");
            assert!(parsed.layouts.is_empty(), "{text}");
        }
    }
}

#[test]
fn five_slot_files_stop_at_nul_and_leave_missing_slots_unset() {
    for profile in FIVE_SLOTS {
        for (text, expected, complete) in [
            (None, [-1; 5], true),
            (Some(""), [-1; 5], true),
            (Some("1 2 3 4 -1\0 5"), [1, 2, 3, 4, -1], true),
            (Some("3 x 2.5 -1"), [3, 0, 0, -1, -1], false),
            (Some("1 2 x 4 5"), [1, 2, 0, 4, 5], false),
            (Some("1 2\0 3 4 5"), [1, 2, -1, -1, -1], false),
            (Some("1 2 3 4 5 6"), [1, 2, 3, 4, 5], false),
        ] {
            let parsed = decode_character_file(text, profile);
            assert_eq!(parsed.slots, expected, "{text:?}");
            assert_eq!(parsed.gamepad_slots, [-1; 5], "{text:?}");
            assert_eq!(parsed.problem.is_none(), complete, "{text:?}");
        }
    }
}

#[test]
fn versioned_character_files_read_the_slots_of_their_version() {
    for profile in VERSIONED {
        for (text, slots, gamepad) in [
            ("2 0 1 2 3 -1\0", [0, 1, 3, 4, -1], [-1; 5]),
            ("3 0 1 2 3 -1\0", [0, 1, 2, 3, -1], [-1; 5]),
            ("4 0 1 2 3 -1", [0, 1, 2, 3, -1], [-1; 5]),
            (
                "5 0 1 2 3 -1 4 -1 2 1 0",
                [0, 1, 2, 3, -1],
                [4, -1, 2, 1, 0],
            ),
        ] {
            let parsed = decode_character_file(Some(text), profile);
            assert_eq!(parsed.problem, None, "{text}");
            assert_eq!(parsed.slots, slots, "{text}");
            assert_eq!(parsed.gamepad_slots, gamepad, "{text}");
            assert!(parsed.layouts.is_empty(), "{text}");
        }
        for text in [
            "6 0 0 0 0 0 0 0 0 0 0",
            "x",
            "5 0 0 0 0 0",
            "5 0 0 0 0",
            "4 0 x 0 0 0",
        ] {
            let parsed = decode_character_file(Some(text), profile);
            assert!(parsed.problem.is_some(), "{text}");
        }
        let skipped = decode_character_file(Some("6 1 1 1 1 1"), profile);
        assert_eq!(skipped.slots, [-1; 5]);
    }
}

#[test]
fn versioned_character_files_hold_character_layouts() {
    for profile in VERSIONED {
        for (text, styles) in [
            (
                "5 0 0 0 0 0 1 1 1 1 1 5 My UI 1 0 1 B 0 0\0",
                [Some(1.0), Some(0.0)],
            ),
            ("3 0 0 0 0 0 5 My UI 0 1 B 0\0", [None, None]),
        ] {
            let parsed = decode_character_file(Some(text), profile);
            assert_eq!(parsed.problem, None, "{text}");
            assert_eq!(layout_names(&parsed.layouts), ["My UI", "B"]);
            for (layout, style) in parsed.layouts.iter().zip(styles) {
                assert_eq!(layout.value.layout_type(), Some(CHARACTER_LAYOUT_TYPE));
                assert_eq!(number_field(&layout.value, "interfaceStyle"), style);
            }
        }
    }
}
