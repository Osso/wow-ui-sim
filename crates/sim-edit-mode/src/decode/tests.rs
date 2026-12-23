use super::*;
use crate::work::{
    parse_attempt_count, reset_parse_attempts, reset_setting_work, reset_system_reads,
    setting_work_count, system_read_count,
};

const PROFILES: [EditModeProfile; 4] = [
    EditModeProfile::Retail,
    EditModeProfile::Ptr,
    EditModeProfile::Classic,
    EditModeProfile::WowForever,
];
/// Profiles that read an optional second header integer for every row type.
const OTHER_PROFILES: [EditModeProfile; 3] = [
    EditModeProfile::Retail,
    EditModeProfile::Ptr,
    EditModeProfile::Classic,
];

#[test]
fn truncated_stream_recovery_attempts_stay_linear() {
    for profile in PROFILES {
        let rows = (1..=20)
            .map(|index| format!("2 A{index} 0"))
            .collect::<Vec<_>>()
            .join(" ");
        let text = format!("2 0 {rows} 3 New 1\0");
        reset_parse_attempts();
        let parsed = decode_account_cache(Some(&text), profile);
        assert!(parsed.problem.is_some());
        assert_eq!(parsed.layouts.len(), 20);
        assert_eq!(parse_attempt_count(), 21);
    }
}

#[test]
fn complete_stream_preferred_without_false_truncation() {
    for profile in PROFILES {
        let complete = if profile == EditModeProfile::WowForever {
            "2 0 4 1 0 1 8 0 1 6 UIParent 35 145 ##\0"
        } else {
            "2 0 4 1 0 1 8 0 1 6 6 UIParent 35 145 -1 ##\0"
        };
        let parsed = decode_account_cache(Some(complete), profile);
        assert!(parsed.problem.is_none(), "complete stream is not truncated");
        assert_eq!(parsed.layouts.len(), 1);
        assert_eq!(
            parsed.layouts[0].value.layout_type(),
            Some(ACCOUNT_LAYOUT_TYPE)
        );
        let truncated = decode_account_cache(Some("2 0 4 1 A 0 3 New 1\0"), profile);
        assert!(truncated.problem.is_some(), "damaged stream still warns");
    }
}

fn layout_name(row: &LayoutRow) -> &str {
    match row.value.field("layoutName") {
        Some(EditModeValue::String(name)) => name.as_str(),
        _ => "",
    }
}

fn layout_systems(row: &LayoutRow) -> Vec<EditModeValue> {
    row.value
        .field("systems")
        .cloned()
        .and_then(EditModeValue::table_values)
        .unwrap_or_default()
}

fn number_field(value: &EditModeValue, name: &str) -> Option<f64> {
    value.field(name).and_then(EditModeValue::number)
}

fn bool_field(value: &EditModeValue, name: &str) -> Option<bool> {
    match value.field(name) {
        Some(EditModeValue::Boolean(flag)) => Some(*flag),
        _ => None,
    }
}

fn string_field<'a>(value: &'a EditModeValue, name: &str) -> Option<&'a str> {
    match value.field(name) {
        Some(EditModeValue::String(text)) => Some(text.as_str()),
        _ => None,
    }
}

fn setting_rows(system: &EditModeValue) -> Vec<EditModeValue> {
    system
        .field("settings")
        .cloned()
        .and_then(EditModeValue::table_values)
        .unwrap_or_default()
}

fn setting_fields(row: &EditModeValue) -> (Option<f64>, Option<f64>) {
    (number_field(row, "setting"), number_field(row, "value"))
}

fn required_system_stream(profile: EditModeProfile) -> String {
    if profile == EditModeProfile::WowForever {
        "2 0 2 A 1 0 1 0 4 UIParent 12.5 -34 ##\0".to_owned()
    } else {
        "2 0 2 A 1 0 1 0 4 4 UIParent 12.5 -34 -1 ##\0".to_owned()
    }
}

fn assert_positive_system_control(profile: EditModeProfile) {
    reset_system_reads();
    let parsed = decode_account_cache(Some(&required_system_stream(profile)), profile);
    assert!(parsed.problem.is_none());
    assert_eq!(parsed.layouts.len(), 1);
    assert_eq!(layout_name(&parsed.layouts[0]), "A");
    let systems = layout_systems(&parsed.layouts[0]);
    assert_eq!(systems.len(), 1);
    let system = &systems[0];
    assert_eq!(number_field(system, "system"), Some(0.0));
    assert_eq!(number_field(system, "systemIndex"), Some(2.0));
    assert_eq!(bool_field(system, "isInDefaultPosition"), Some(false));
    assert_eq!(bool_field(system, "hidden"), Some(false));
    let anchor = system.field("anchorInfo").expect("anchor");
    assert_eq!(number_field(anchor, "offsetX"), Some(12.5));
    assert_eq!(number_field(anchor, "offsetY"), Some(-34.0));
    assert_eq!(string_field(anchor, "point"), Some("CENTER"));
    assert_eq!(string_field(anchor, "relativeTo"), Some("UIParent"));
    let settings = setting_rows(system);
    assert_eq!(settings.len(), 1);
    assert_eq!(setting_fields(&settings[0]), (Some(0.0), Some(0.0)));
    assert_eq!(
        system_read_count(),
        1,
        "positive control measures one system read"
    );
}

fn continuation_prefix(n: usize, profile: EditModeProfile) -> String {
    let row = if profile == EditModeProfile::WowForever {
        "0 1 0 0 UIParent 0.5 0"
    } else {
        "0 1 0 0 0 UIParent 0.5 0 -1"
    };
    format!("2 0 4 7 {} {row} ", n + 1)
}

fn reviewer_continuation_stream(n: usize, profile: EditModeProfile) -> String {
    let mut text = continuation_prefix(n, profile);
    text.push_str(&"##$#".repeat(n));
    text.push_str(&" -1 0 0 -1 #$".repeat(n));
    text.push('\0');
    text
}

fn adversarial_continuation_stream(n: usize, profile: EditModeProfile) -> String {
    let mut text = continuation_prefix(n, profile);
    text.push_str(&"##$#".repeat(n));
    text.push_str("%#");
    text.push_str(&" -1 0 0 -1 %$".repeat(n));
    text.push('\0');
    text
}

fn parse_with_setting_work(stream: &str, profile: EditModeProfile) -> (usize, ParsedCache) {
    reset_setting_work();
    let parsed = decode_account_cache(Some(stream), profile);
    (setting_work_count(), parsed)
}

fn reviewer_merged_settings(parsed: &ParsedCache, n: usize) {
    assert!(parsed.problem.is_none());
    assert_eq!(parsed.layouts.len(), 1);
    assert_eq!(layout_name(&parsed.layouts[0]), "7");
    let systems = layout_systems(&parsed.layouts[0]);
    assert_eq!(systems.len(), 1);
    let settings = setting_rows(&systems[0]);
    assert_eq!(settings.len(), 2 * n);
    assert_eq!(setting_fields(&settings[0]), (Some(0.0), Some(1.0)));
    assert_eq!(setting_fields(&settings[1]), (Some(1.0), Some(0.0)));
    assert_eq!(setting_fields(&settings[2]), (Some(0.0), Some(0.0)));
    assert_eq!(setting_fields(&settings[2 * n - 1]), (Some(1.0), Some(0.0)));
}

fn adversarial_merged_settings(parsed: &ParsedCache, n: usize) {
    assert!(parsed.problem.is_none());
    assert_eq!(parsed.layouts.len(), 1);
    assert_eq!(layout_name(&parsed.layouts[0]), "7");
    let systems = layout_systems(&parsed.layouts[0]);
    assert_eq!(systems.len(), 1);
    let settings = setting_rows(&systems[0]);
    assert_eq!(settings.len(), 2 * n + 1);
    assert_eq!(setting_fields(&settings[0]), (Some(0.0), Some(0.0)));
    assert_eq!(setting_fields(&settings[1]), (Some(1.0), Some(0.0)));
    assert_eq!(setting_fields(&settings[2 * n - 1]), (Some(1.0), Some(0.0)));
    assert_eq!(setting_fields(&settings[2 * n]), (Some(2.0), Some(1.0)));
}

#[test]
fn reviewer_continuation_settings_work_scales_linearly() {
    for profile in PROFILES {
        let (work, parsed) =
            parse_with_setting_work(&reviewer_continuation_stream(100, profile), profile);
        let (double_work, doubled) =
            parse_with_setting_work(&reviewer_continuation_stream(200, profile), profile);
        reviewer_merged_settings(&parsed, 100);
        reviewer_merged_settings(&doubled, 200);
        assert!(work > 0, "reviewer setting work is positive");
        assert!(double_work > work, "reviewer setting work increases");
        assert!(
            double_work <= work * 2 + 4,
            "reviewer setting work {work} -> {double_work}"
        );
    }
}

#[test]
fn adversarial_continuation_settings_work_scales_linearly() {
    for profile in PROFILES {
        let (work, parsed) =
            parse_with_setting_work(&adversarial_continuation_stream(100, profile), profile);
        let (double_work, doubled) =
            parse_with_setting_work(&adversarial_continuation_stream(200, profile), profile);
        adversarial_merged_settings(&parsed, 100);
        adversarial_merged_settings(&doubled, 200);
        assert!(work > 0, "adversarial setting work is positive");
        assert!(double_work > work, "adversarial setting work increases");
        assert!(
            double_work <= work * 2 + 4,
            "adversarial setting work {work} -> {double_work}"
        );
    }
}

fn parsed_layout_names(parsed: &ParsedCache) -> Vec<String> {
    parsed
        .layouts
        .iter()
        .map(|row| layout_name(row).to_owned())
        .collect()
}

fn ambiguous_block_stream(blocks: usize, count_for: impl Fn(usize) -> usize, tail: &str) -> String {
    let mut text = String::from("2 0 2 A 0 2 B 0");
    for index in 0..blocks {
        let count = count_for(blocks - index);
        text.push_str(&format!(" 4 7 0 {count} 8 2 0 4 1 X 0 0 3 0"));
    }
    text.push_str(tail);
    text
}

fn ambiguous_recovery_stream(blocks: usize) -> String {
    let mut text = String::from("2 0");
    for k in (0..blocks).rev() {
        text.push_str(&format!(" 4 1 {k} 0 8 1 0 4 X 0 0 3 0 0"));
    }
    text
}

fn assert_retail_ambiguous_zero_system_reads(
    blocks: usize,
    text: &str,
    profile: EditModeProfile,
    parsed: &ParsedCache,
) {
    assert_eq!(
        system_read_count(),
        0,
        "zero-system winner constructs no systems"
    );
    assert!(parsed.problem.is_none());
    assert_eq!(parsed.layouts.len(), 4 * blocks);
    assert_eq!(layout_name(&parsed.layouts[0]), "99");
    assert_eq!(layout_name(&parsed.layouts[2]), "X");
    reset_system_reads();
    let truncated = decode_account_cache(Some(&format!("{text} 3 New 1\0")), profile);
    assert!(truncated.problem.is_some());
    assert_eq!(truncated.layouts.len(), 4 * blocks);
    assert_eq!(
        system_read_count(),
        0,
        "zero-system truncated winner constructs no systems"
    );
}

fn assert_forever_zero_system_stream() {
    reset_system_reads();
    let zero = decode_account_cache(Some("2 0 4 1 A 0\0"), EditModeProfile::WowForever);
    assert_eq!(
        system_read_count(),
        0,
        "zero-system Forever winner constructs no systems"
    );
    assert!(zero.problem.is_none());
    assert_eq!(parsed_layout_names(&zero), ["A"]);
    assert!(
        zero.layouts
            .iter()
            .all(|row| layout_systems(row).is_empty())
    );
}

#[test]
fn ambiguous_recovery_system_reads_stay_linear() {
    for profile in PROFILES {
        let blocks = 100;
        let text = ambiguous_recovery_stream(blocks);
        reset_system_reads();
        let parsed = decode_account_cache(Some(&format!("{text}\0")), profile);
        let reads = system_read_count();
        assert!(reads <= 2 * blocks, "bounded system scans");
        if profile == EditModeProfile::WowForever {
            assert_forever_zero_system_stream();
        } else {
            assert_retail_ambiguous_zero_system_reads(blocks, &text, profile, &parsed);
        }
        assert_positive_system_control(profile);
    }
}

#[test]
fn complete_short_stream_preferred_over_incomplete_optional_rows() {
    let profile = EditModeProfile::WowForever;
    let input = "2 0 4 7 0 0 1 0 0 B 1 8 0 1 6 UIParent 35 145 ##\0";
    let parsed = decode_account_cache(Some(input), profile);
    assert!(
        parsed.problem.is_none(),
        "complete short stream is not truncated"
    );
    let expected: Vec<_> = ["7", "1", "B"].into_iter().map(str::to_owned).collect();
    assert_eq!(parsed_layout_names(&parsed), expected);
    let systems = layout_systems(&parsed.layouts[2]);
    assert_eq!(systems.len(), 1);
    assert_eq!(
        systems[0].field("system").and_then(EditModeValue::number),
        Some(8.0)
    );
    let varied = "2 0 4 9 0 0 2 0 0 C 1 5 2 0 8 WorldFrame 12.5 -3 #$\0";
    let parsed_varied = decode_account_cache(Some(varied), profile);
    assert!(parsed_varied.problem.is_none());
    let varied_names: Vec<_> = ["9", "2", "C"].into_iter().map(str::to_owned).collect();
    assert_eq!(parsed_layout_names(&parsed_varied), varied_names);
    let varied_systems = layout_systems(&parsed_varied.layouts[2]);
    assert_eq!(number_field(&varied_systems[0], "system"), Some(5.0));
    assert_eq!(number_field(&varied_systems[0], "systemIndex"), Some(3.0));
    let damaged = "2 0 4 7 0 0 1 0 0 B 1 8 0 1 6 UIParent 35 145\0";
    assert!(
        decode_account_cache(Some(damaged), profile)
            .problem
            .is_some()
    );
}

#[test]
fn reviewer_ambiguous_blocks_system_reads_stay_linear() {
    for profile in OTHER_PROFILES {
        let blocks = 99;
        let text = ambiguous_block_stream(blocks, |k| k, " 4 7 0 0 X 0\0");
        reset_system_reads();
        let parsed = decode_account_cache(Some(&text), profile);
        assert_eq!(
            system_read_count(),
            0,
            "zero-system winner constructs no systems"
        );
        assert!(parsed.problem.is_none());
        assert_eq!(parsed.layouts.len(), 2 + 4 * blocks + 2);
        let names: Vec<_> = parsed_layout_names(&parsed);
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        assert_eq!(&names[..6], ["A", "B", "7", "2", "X", "3"]);
        assert_eq!(&names[names.len() - 2..], ["7", "X"]);
        assert!(
            parsed
                .layouts
                .iter()
                .all(|row| layout_systems(row).is_empty())
        );
        assert_positive_system_control(profile);
    }
}

#[test]
fn adversarial_ambiguous_blocks_system_reads_stay_linear() {
    for profile in OTHER_PROFILES {
        let blocks = 137;
        let text = ambiguous_block_stream(blocks, |_| blocks + 50, " 4 7 0 0 X 0\0");
        reset_system_reads();
        let parsed = decode_account_cache(Some(&text), profile);
        assert_eq!(
            system_read_count(),
            0,
            "zero-system winner constructs no systems"
        );
        assert!(parsed.problem.is_none());
        assert_eq!(parsed.layouts.len(), 2 + 4 * blocks + 2);
        let names: Vec<_> = parsed_layout_names(&parsed);
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        assert_eq!(&names[..6], ["A", "B", "7", "2", "X", "3"]);
        assert_eq!(&names[names.len() - 2..], ["7", "X"]);
        assert!(
            parsed
                .layouts
                .iter()
                .all(|row| layout_systems(row).is_empty())
        );
        assert_positive_system_control(profile);
    }
}

#[test]
fn character_slots_stop_at_nul_and_stay_unset_when_missing() {
    for (text, expected, complete) in [
        (None, [-1; 5], true),
        (Some(""), [-1; 5], true),
        (Some("1 2 3 4 -1\0 5"), [1, 2, 3, 4, -1], true),
        (Some("3 x 2.5 -1"), [3, 0, 0, -1, -1], false),
        (Some("1 2 x 4 5"), [1, 2, 0, 4, 5], false),
        (Some("1 2\0 3 4 5"), [1, 2, -1, -1, -1], false),
        (Some("1 2 3 4 5 6"), [1, 2, 3, 4, 5], false),
    ] {
        let (slots, problem) = parse_character_slots(text);
        assert_eq!((slots, problem.is_none()), (expected, complete), "{text:?}");
    }
}

#[test]
fn account_header_errors_apply_only_the_settings_read_before_them() {
    for profile in PROFILES {
        for (text, settings, damaged) in [
            ("", vec![], false),
            ("-1 1 9", vec![], true),
            ("1.5 1 9", vec![], true),
            ("3 1 9", vec![], true),
            ("2", vec![], true),
            ("2 -1", vec![], true),
            ("2 3 9 8", vec![(0.0, 9.0), (1.0, 8.0)], true),
            ("2 3 9 x 8", vec![(0.0, 9.0)], true),
            ("2 1 9", vec![(0.0, 9.0)], false),
        ] {
            let parsed = decode_account_cache(Some(text), profile);
            let expected: Vec<_> = settings
                .into_iter()
                .map(|(setting, value)| setting_record(setting, value))
                .collect();
            assert_eq!(parsed.settings, expected, "{text}");
            assert_eq!(parsed.problem.is_some(), damaged, "{text}");
            assert!(parsed.layouts.is_empty(), "{text}");
        }
    }
}

#[test]
fn legacy_names_use_a_byte_count_of_one_to_fifty() {
    let longest = "n".repeat(50);
    for profile in PROFILES {
        for (name, valid) in [("My UI", true), ("é", true), (&longest, true), ("", false)] {
            let text = format!("1 0 {} {name} 5 0", name.len());
            let parsed = decode_account_cache(Some(&text), profile);
            let expected: &[&str] = if valid { &[name] } else { &[] };
            assert_eq!(parsed_layout_names(&parsed), expected);
            assert_eq!(parsed.problem.is_some(), !valid);
        }
        let too_long = format!("1 0 51 {} 5 0", "n".repeat(51));
        let parsed = decode_account_cache(Some(&too_long), profile);
        assert!(parsed.layouts.is_empty() && parsed.problem.is_some());
    }
}

#[test]
fn forever_header_keeps_only_a_low_spec_byte_and_rejects_types_above_five() {
    for (header, byte) in [("4 1", 1.0), ("4 257", 1.0), ("5 2", 0.0)] {
        let text = format!("2 0 {header} A 0");
        let parsed = decode_account_cache(Some(&text), EditModeProfile::WowForever);
        let rows: Vec<_> = parsed
            .layouts
            .iter()
            .map(|row| (layout_name(row), row.spec_byte))
            .collect();
        assert_eq!(rows, [("A", byte)], "{header}");
    }
    let rejected = decode_account_cache(Some("2 0 6 A 0"), EditModeProfile::WowForever);
    assert!(rejected.layouts.is_empty() && rejected.problem.is_some());
    let retail = decode_account_cache(Some("2 0 6 A 0"), EditModeProfile::Retail);
    assert_eq!(parsed_layout_names(&retail), ["A"]);
}
