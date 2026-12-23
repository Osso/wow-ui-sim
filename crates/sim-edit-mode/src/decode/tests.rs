use super::*;

const PROFILES: [EditModeProfile; 4] = [
    EditModeProfile::Retail,
    EditModeProfile::Ptr,
    EditModeProfile::Classic,
    EditModeProfile::WowForever,
];
/// Clients with version 5 files and one bank of slots per interface style.
const VERSION_FIVE: [EditModeProfile; 2] = [EditModeProfile::Ptr, EditModeProfile::WowForever];
const VERSION_TWO: [EditModeProfile; 2] = [EditModeProfile::Retail, EditModeProfile::Classic];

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
    for profile in PROFILES {
        for (length, valid) in [(0, false), (49, true), (50, false)] {
            let text = format!("2 0 {length} {} 0", "n".repeat(length));
            let parsed = decode_account_file(Some(&text), profile);
            assert_eq!(parsed.problem.is_none(), valid, "{profile:?} {length}");
            assert_eq!(parsed.layouts.len(), usize::from(valid));
        }
    }
}

/// Item 68e.
#[test]
fn a_bad_number_reads_zero_and_a_bad_system_id_drops_the_system() {
    for profile in PROFILES {
        let text = "2 0 1 A 2 -1 -1 0 4 4 UIParent 1 2 -1 # 1 -1 0 4 x UIParent y 2 -1 #$ 1 B 0";
        let parsed = decode_account_file(Some(text), profile);
        assert_eq!(layout_names(&parsed.layouts), ["A", "B"], "{profile:?}");
        assert!(parsed.problem.is_some(), "{profile:?}");
        let systems = systems(&parsed.layouts[0]);
        assert_eq!(systems.len(), 1, "{profile:?}");
        assert_eq!(number_field(&systems[0], "system"), Some(1.0));
        let expected = anchor("CENTER", "TOPLEFT", "UIParent", 0.0, 2.0);
        assert_eq!(systems[0].field("anchorInfo"), Some(&expected));
    }
}

/// The clients have different systems; a dropped row is no damage (item 71).
#[test]
fn a_system_that_the_client_does_not_accept_is_dropped_silently() {
    use EditModeProfile::{Ptr, Retail, WowForever};
    let end_caps: &[EditModeProfile] = &[Ptr, WowForever];
    let cases: [(&str, &[EditModeProfile]); 16] = [
        ("0 0", &PROFILES),
        ("0 12", &PROFILES),
        ("0 13", &[]),
        ("0 -1", &[]),
        ("0 -2", &[]),
        ("1 -1", &PROFILES),
        ("1 0", &[]),
        ("-1 -1", &[]),
        ("24 -1", &PROFILES),
        ("25 -1", &[Retail, Ptr, WowForever]),
        ("26 -1", &[Retail]),
        ("26 1", end_caps),
        ("26 2", &[]),
        ("29 2", end_caps),
        ("30 -1", end_caps),
        ("31 -1", &[]),
    ];
    for (row, clients) in cases {
        for profile in PROFILES {
            let text = format!("2 0 1 A 1 {row} 0 4 4 UIParent 0 0 -1 # 1 B 0");
            let parsed = decode_account_file(Some(&text), profile);
            assert_eq!(parsed.problem, None, "{profile:?} {row}");
            assert_eq!(layout_names(&parsed.layouts), ["A", "B"]);
            let accepted = !systems(&parsed.layouts[0]).is_empty();
            assert_eq!(accepted, clients.contains(&profile), "{profile:?} {row}");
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
    for (system, flag, hidden) in [("15 0", 0, true), ("15 0", 1, false), ("14 -1", 0, false)] {
        let text = format!("2 0 1 A 1 {system} {flag} 4 4 UIParent 0 0 -1 #");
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
    assert_eq!(decode_settings("(-($"), [(5, 100.0)]);
    let twice = 10.0 + 90.0 + 2.0 * 8100.0;
    assert_eq!(decode_settings("(-($(%"), [(5, twice)]);
    let separate = decode_settings("(-#$(%");
    assert_eq!(separate, [(5, 2.0), (0, 1.0)], "the last value counts");
    assert_eq!(decode_settings("#$\"%"), [(0, 181.0)]);
    assert!(decode_settings("\"%#!#").is_empty());
}

/// Setting 20 of a unit frame is its opacity; the slider of the client goes from 50 to 100.
#[test]
fn a_captured_retail_file_has_full_opacity() {
    let text = include_str!(
        "../../../../tests/fixtures/frame_position_replay/edit-mode-cache-account.txt"
    );
    let parsed = decode_account_file(Some(text), EditModeProfile::Retail);
    assert_eq!(parsed.problem, None);
    assert_eq!(layout_names(&parsed.layouts), ["Ultrawide", "Widescreen"]);
    for layout in &parsed.layouts {
        let opacity: Vec<f64> = systems(layout)
            .iter()
            .filter(|system| number_field(system, "system") == Some(3.0))
            .filter_map(|system| system.field("settings").cloned()?.table_values())
            .flatten()
            .filter(|setting| number_field(setting, "setting") == Some(20.0))
            .filter_map(|setting| number_field(&setting, "value"))
            .collect();
        assert_eq!(opacity, [100.0; 3]);
    }
}

#[test]
fn files_before_version_two_are_updated() {
    for profile in PROFILES {
        for (version, value) in [(0, 9.0), (1, 3.0)] {
            let text = format!("{version} 0 1 A 1 13 -1 0 4 4 MainMenuBar 0 0 -1 #&%&");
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
    for profile in VERSION_FIVE {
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
    for (profiles, newest) in [(VERSION_FIVE, 5), (VERSION_TWO, 2)] {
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

/// Items 68a and c.
#[test]
fn version_two_character_files_have_one_bank_and_character_layouts() {
    for profile in VERSION_TWO {
        for version in [-1, 0, 1, 2] {
            let text = format!("{version} 0 1 2 3 -1 4 Hero 0\0");
            let parsed = decode_character_file(Some(&text), profile);
            assert_eq!(parsed.problem, None, "{version}");
            assert_eq!(parsed.slots, [0, 1, 2, 3, -1], "{version}");
            assert_eq!(parsed.gamepad_slots, [-1; 5], "{version}");
            assert_eq!(layout_names(&parsed.layouts), ["Hero"], "{version}");
            let kind = parsed.layouts[0].value.layout_type();
            assert_eq!(kind, Some(CHARACTER_LAYOUT_TYPE));
        }
        let newer = decode_character_file(Some("3 1 1 1 1 1 4 Hero 0"), profile);
        assert_eq!(newer.slots, [-1; 5]);
        assert!(newer.layouts.is_empty() && newer.problem.is_some());
    }
}

#[test]
fn slots_stop_at_nul_and_stay_unset_when_missing() {
    for profile in PROFILES {
        for (text, expected, complete) in [
            (None, [-1; 5], true),
            (Some(""), [-1; 5], true),
            (Some("2 1 0 1 0 -1\0 5"), [1, 0, 1, 0, -1], true),
            (Some("2 1 x 1.5 -1"), [1, 0, 0, -1, -1], false),
            (Some("2 1 0 x 0 1"), [1, 0, 0, 0, 1], false),
            (Some("2 1 0\0 1 1 1"), [1, 0, -1, -1, -1], false),
        ] {
            let parsed = decode_character_file(text, profile);
            assert_eq!(parsed.slots, expected, "{profile:?} {text:?}");
            assert_eq!(parsed.gamepad_slots, [-1; 5], "{profile:?} {text:?}");
            assert_eq!(parsed.problem.is_none(), complete, "{profile:?} {text:?}");
        }
    }
}

#[test]
fn version_five_clients_read_the_slots_of_each_version() {
    for profile in VERSION_FIVE {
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
fn version_five_clients_read_character_layouts() {
    for profile in VERSION_FIVE {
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
