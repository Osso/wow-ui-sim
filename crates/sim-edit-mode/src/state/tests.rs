use super::*;
use crate::work::{equality_comparison_count, reset_equality_comparisons};

const PROFILES: [EditModeProfile; 4] = [
    EditModeProfile::Retail,
    EditModeProfile::Ptr,
    EditModeProfile::Classic,
    EditModeProfile::WowForever,
];
const ACCOUNT: f64 = 1.0;
const CHARACTER: f64 = 2.0;

fn test_row(name: &str, layout_type: f64, spec_byte: f64) -> LayoutRow {
    LayoutRow {
        value: EditModeValue::object([
            ("layoutName", EditModeValue::String(name.to_owned())),
            ("layoutType", EditModeValue::Number(layout_type)),
        ]),
        spec_byte,
    }
}

fn permute_rows(rows: &mut Vec<LayoutRow>, start: usize, out: &mut Vec<Vec<LayoutRow>>) {
    if start == rows.len() {
        out.push(rows.clone());
        return;
    }
    for index in start..rows.len() {
        rows.swap(start, index);
        permute_rows(rows, start + 1, out);
        rows.swap(start, index);
    }
}

fn assert_deletion_permutations(previous: &[LayoutRow], rule_14: bool) {
    let order = visible_storage_order(previous, rule_14);
    for visible_index in 1..=order.len() {
        let saved: Vec<_> = order
            .iter()
            .enumerate()
            .filter(|(position, _)| *position + 1 != visible_index)
            .map(|(_, &storage)| previous[storage].value.clone())
            .collect();
        let expected: Vec<f64> = order
            .iter()
            .enumerate()
            .filter(|(position, _)| *position + 1 != visible_index)
            .map(|(_, &storage)| previous[storage].spec_byte)
            .collect();
        let mut cache = EditModeCacheState::new(EditModeProfile::Retail);
        cache.pre_save_rows = previous.to_vec();
        cache.layouts = saved
            .into_iter()
            .map(|value| LayoutRow {
                value,
                spec_byte: 99.0,
            })
            .collect();
        cache.preserve_deleted_row_bytes(visible_index, rule_14);
        let actual: Vec<f64> = cache.layouts.iter().map(|row| row.spec_byte).collect();
        assert_eq!(actual, expected, "permutation deletion mapping");
    }
}

#[test]
fn deletion_storage_mapping_preserves_visible_survivor_bytes_for_all_permutations() {
    let mut seed = vec![
        test_row("A", 1.0, 0.0),
        test_row("A", 1.0, 1.0),
        test_row("B", 1.0, 0.0),
        test_row("C", 2.0, 0.0),
        test_row("C", 2.0, 1.0),
    ];
    let mut permutations = Vec::new();
    permute_rows(&mut seed, 0, &mut permutations);
    for previous in permutations {
        for rule_14 in [false, true] {
            assert_deletion_permutations(&previous, rule_14);
        }
    }
}

fn row_value(name: &str, layout_type: f64) -> EditModeValue {
    test_row(name, layout_type, 0.0).value
}

fn save_info(active: EditModeValue, rows: Vec<EditModeValue>) -> EditModeValue {
    EditModeValue::object([
        ("layouts", EditModeValue::array(rows)),
        ("activeLayout", active),
    ])
}

fn saved(profile: EditModeProfile, active: f64, rows: &[(&str, f64)]) -> EditModeCacheState {
    let mut cache = EditModeCacheState::new(profile);
    let rows = rows
        .iter()
        .map(|&(name, kind)| row_value(name, kind))
        .collect();
    cache.save_layouts(save_info(EditModeValue::Number(active), rows));
    cache
}

fn layout_rows(published: &EditModeValue) -> Vec<EditModeValue> {
    let layouts = published.field("layouts").expect("layouts").clone();
    layouts.table_values().expect("layout table")
}

fn names(rows: &[EditModeValue]) -> Vec<&str> {
    rows.iter()
        .map(|row| match row.field("layoutName") {
            Some(EditModeValue::String(name)) => name.as_str(),
            other => panic!("layout name {other:?}"),
        })
        .collect()
}

fn setting_pairs(settings: &[EditModeValue]) -> Vec<(f64, f64)> {
    let number = |row: &EditModeValue, name| row.field(name).and_then(EditModeValue::number);
    settings
        .iter()
        .map(|row| {
            (
                number(row, "setting").unwrap(),
                number(row, "value").unwrap(),
            )
        })
        .collect()
}

fn hidden_character_deletion_comparisons(n: usize) -> usize {
    let mut rows = vec![("C", CHARACTER); n];
    rows.extend(vec![("A", ACCOUNT); n + 1]);
    let mut cache = saved(EditModeProfile::WowForever, 1.0, &rows);
    let mut visible = layout_rows(&cache.published_layouts(0, false));
    visible.remove(0);
    assert_eq!(visible.len(), n, "only Account rows are visible");
    cache.save_layouts(save_info(EditModeValue::Number(1.0), visible));
    reset_equality_comparisons();
    assert!(cache.delete_layout(4.0, false));
    let published = cache.published_layouts(0, false);
    assert_eq!(
        published.field("activeLayout"),
        Some(&EditModeValue::Number(1.0))
    );
    assert_eq!(layout_rows(&published).len(), n);
    equality_comparison_count()
}

#[test]
fn hidden_character_deletion_rematch_comparisons_scale_linearly() {
    let comparisons = hidden_character_deletion_comparisons(100);
    let double_comparisons = hidden_character_deletion_comparisons(200);
    assert!(comparisons > 0, "deletion comparison work is positive");
    assert!(
        double_comparisons > comparisons,
        "deletion comparison work increases"
    );
    assert!(
        double_comparisons <= comparisons * 2 + 4,
        "hidden Character deletion comparisons {comparisons} -> {double_comparisons}"
    );
}

#[test]
fn spec_slot_is_zero_based_and_clamped_to_the_five_slots() {
    let slots = [-3, 0, 1, 2, 5, 6, 99].map(spec_slot_for);
    assert_eq!(slots, [0, 0, 0, 1, 4, 4, 4]);
}

#[test]
fn set_active_layout_accepts_only_new_indices_in_the_visible_list() {
    for profile in PROFILES {
        let presets = profile.preset_count();
        let mut cache = saved(profile, 1.0, &[("A", ACCOUNT), ("C", CHARACTER)]);
        for index in [-1.0, 1.5, f64::NAN, f64::INFINITY, presets + 2.0] {
            cache.set_active_layout(index, false, 1);
            assert_eq!(cache.current_active(), 1.0, "{profile:?} {index}");
            assert_eq!(cache.character_slots, [0.0; 5]);
        }
        cache.set_active_layout(presets + 1.0, false, 1);
        assert_eq!(cache.current_active(), presets + 1.0);
        cache.set_active_layout(presets + 2.0, true, 1);
        assert_eq!(cache.character_slots, [0.0, presets + 2.0, 0.0, 0.0, 0.0]);
    }
}

#[test]
fn set_active_layout_fills_unset_slots_and_the_last_slot_fills_all() {
    let mut cache = EditModeCacheState::new(EditModeProfile::Retail);
    cache.character_slots[0] = -1.0;
    cache.set_active_layout(1.0, false, 2);
    assert_eq!(cache.character_slots, [1.0, 0.0, 1.0, 0.0, 0.0]);
    cache.set_active_layout(2.0, false, 4);
    assert_eq!(cache.character_slots, [2.0; 5]);
}

#[test]
fn reading_layouts_clears_an_invalid_selection_and_keeps_an_unset_slot() {
    for (stored, slot_after) in [
        (9.0, 0.0),
        (1.5, 0.0),
        (f64::NAN, 0.0),
        (f64::INFINITY, 0.0),
        (-2.0, 0.0),
        (-1.0, -1.0),
    ] {
        for (profile, spec_slot, active) in [
            (EditModeProfile::Retail, 1, 0.0),
            (EditModeProfile::WowForever, 0, 0.0),
            (EditModeProfile::WowForever, 1, 2.0),
        ] {
            let mut cache = EditModeCacheState::new(profile);
            cache.character_slots[spec_slot] = stored;
            cache.active_layout = EditModeValue::Number(stored);
            let published = cache.published_layouts(spec_slot, false);
            let expected = Some(&EditModeValue::Number(active));
            assert_eq!(published.field("activeLayout"), expected, "{stored}");
            assert_eq!(cache.character_slots[spec_slot], slot_after, "{stored}");
        }
    }
}

#[test]
fn forever_selection_requires_the_row_byte_of_the_spec_slot() {
    let mut cache = saved(
        EditModeProfile::WowForever,
        0.0,
        &[("A", ACCOUNT), ("B", ACCOUNT)],
    );
    cache.layouts[1].spec_byte = 1.0;
    cache.seed_default_layout_fixture(1, 0);
    for (spec_slot, stored, active) in [
        (0, 4.0, 4.0),
        (0, 5.0, 1.0),
        (1, 5.0, 5.0),
        (1, 4.0, 2.0),
        (1, 1.0, 2.0),
        (0, 0.0, 1.0),
    ] {
        cache.character_slots[spec_slot] = stored;
        cache.refresh_active_layout(spec_slot, false);
        assert_eq!(cache.current_active(), active, "{spec_slot} {stored}");
        assert_eq!(cache.character_slots[spec_slot], stored);
    }
}

#[test]
fn character_layouts_follow_account_layouts_and_need_rule_14() {
    let rows = [
        ("C1", CHARACTER),
        ("A1", ACCOUNT),
        ("C2", CHARACTER),
        ("A2", ACCOUNT),
    ];
    let mut cache = saved(EditModeProfile::Retail, 0.0, &rows);
    let hidden = layout_rows(&cache.published_layouts(0, false));
    assert_eq!(names(&hidden), ["A1", "A2"]);
    let shown = layout_rows(&cache.published_layouts(0, true));
    assert_eq!(names(&shown), ["A1", "A2", "C1", "C2"]);
}

#[test]
fn save_orders_integer_rows_and_drops_presets_and_other_keys() {
    let mut cache = saved(EditModeProfile::Retail, 2.0, &[]);
    let key = |key| crate::EditModeKey::Number(key);
    let rows = EditModeValue::Table(vec![
        (key(5.0), row_value("last", ACCOUNT)),
        (key(1.5), row_value("fraction", ACCOUNT)),
        (key(0.0), row_value("zero", ACCOUNT)),
        (key(2.0), row_value("preset", PRESET_LAYOUT_TYPE)),
        (
            crate::EditModeKey::String("x".to_owned()),
            row_value("text", ACCOUNT),
        ),
        (key(1.0), row_value("first", ACCOUNT)),
    ]);
    cache.save_layouts(EditModeValue::object([("layouts", rows)]));
    let published = cache.published_layouts(0, false);
    assert_eq!(names(&layout_rows(&published)), ["first", "last"]);
    assert_eq!(cache.current_active(), 2.0);
}

#[test]
fn save_keeps_the_selection_for_nil_or_false_and_clears_missing_layouts() {
    for active in [EditModeValue::Nil, EditModeValue::Boolean(false)] {
        let mut cache = saved(EditModeProfile::Retail, 3.0, &[("A", ACCOUNT)]);
        cache.save_layouts(EditModeValue::object([("activeLayout", active)]));
        assert_eq!(cache.current_active(), 3.0);
        assert!(cache.layouts.is_empty());
    }
}

#[test]
fn saved_rows_keep_their_byte_only_for_an_equal_value() {
    let row = |field: EditModeValue| {
        EditModeValue::object([("layoutType", EditModeValue::Number(ACCOUNT)), ("x", field)])
    };
    let absent = EditModeValue::object([("layoutType", EditModeValue::Number(ACCOUNT))]);
    let number = |value| row(EditModeValue::Number(value));
    for (before, after, byte) in [
        (row(EditModeValue::Nil), absent, 1.0),
        (number(-0.0), number(0.0), 1.0),
        (number(1.0), number(2.0), 0.0),
        (number(f64::NAN), number(f64::NAN), 0.0),
    ] {
        let mut cache = EditModeCacheState::new(EditModeProfile::WowForever);
        let removed = test_row("removed", ACCOUNT, 0.0);
        cache.layouts = vec![
            removed,
            LayoutRow {
                value: before,
                spec_byte: 1.0,
            },
        ];
        cache.save_layouts(save_info(EditModeValue::Nil, vec![after]));
        assert_eq!(cache.layouts[0].spec_byte, byte, "saved");
        assert!(cache.delete_layout(4.0, false));
        assert_eq!(cache.layouts[0].spec_byte, byte, "deleted");
    }
}

#[test]
fn added_layout_must_be_a_visible_custom_index() {
    for profile in PROFILES {
        let first = profile.preset_count() + 1.0;
        let rows = [("A", ACCOUNT), ("C", CHARACTER)];
        let mut cache = saved(profile, 1.0, &rows);
        assert!(!cache.accept_added_layout(first - 1.0, true, false));
        assert!(!cache.accept_added_layout(first + 1.0, true, false));
        assert!(cache.accept_added_layout(first, false, false));
        assert_eq!(cache.current_active(), 1.0);
        assert!(cache.accept_added_layout(first + 1.0, true, true));
        assert_eq!(cache.current_active(), first + 1.0);
        assert_eq!(cache.character_slots, [0.0; 5]);
    }
}

#[test]
fn deletion_shifts_the_selection_and_slots_after_the_row() {
    for (active, expected) in [(2.0, 2.0), (3.0, 1.0), (4.0, 3.0)] {
        let rows = [("B", ACCOUNT), ("C", ACCOUNT)];
        let mut cache = saved(EditModeProfile::Retail, active, &rows);
        cache.character_slots = [3.0, 4.0, 5.0, 2.0, -1.0];
        assert!(cache.delete_layout(3.0, false));
        assert_eq!(cache.current_active(), expected);
        assert_eq!(cache.character_slots, [0.0, 3.0, 4.0, 2.0, -1.0]);
    }
}

#[test]
fn deletion_accepts_custom_indices_from_before_the_save() {
    // Two rows remain after the save, so the list ended at preset count plus three.
    for (deleted, accepted) in [(2.0, false), (3.0, true), (5.0, true), (6.0, false)] {
        let rows = [("A", ACCOUNT), ("B", ACCOUNT)];
        let mut cache = saved(EditModeProfile::Retail, 1.0, &rows);
        assert_eq!(cache.delete_layout(deleted, false), accepted, "{deleted}");
    }
}

#[test]
fn account_settings_seed_once_and_stay_in_id_order() {
    let mut cache = EditModeCacheState::new(EditModeProfile::Retail);
    let defaults = || crate::default_account_settings(&[0.0, 1.0, 2.0, 22.0]);
    let seeded = cache.account_settings(defaults());
    let expected = [(0.0, 0.0), (1.0, 100.0), (2.0, 1.0), (22.0, 1.0)];
    assert_eq!(setting_pairs(&seeded), expected);
    cache.set_account_setting(22.0, 5.0, Vec::new());
    cache.set_account_setting(7.0, 3.0, Vec::new());
    let stored = cache.account_settings(Vec::new());
    let expected = [
        (0.0, 0.0),
        (1.0, 100.0),
        (2.0, 1.0),
        (7.0, 3.0),
        (22.0, 5.0),
    ];
    assert_eq!(setting_pairs(&stored), expected);
}

fn load(cache: &mut EditModeCacheState, account: &str, character: &str) -> bool {
    cache.load(CacheLoad {
        account: Some(account),
        character: Some(character),
        preset_count: cache.profile.preset_count(),
        default_settings: crate::default_account_settings(&[0.0, 1.0, 2.0]),
        spec_slot: 0,
        rule_14: false,
    })
}

#[test]
fn load_replaces_rows_and_merges_cached_settings_over_defaults() {
    for profile in PROFILES {
        let mut cache = saved(profile, 1.0, &[("old", ACCOUNT)]);
        assert!(!load(&mut cache, "2 2 9 8 2 A 0", "1"));
        let settings = cache.account_settings(Vec::new());
        assert_eq!(
            setting_pairs(&settings),
            [(0.0, 9.0), (1.0, 8.0), (2.0, 1.0)]
        );
        assert_eq!(
            names(&layout_rows(&cache.published_layouts(0, false))),
            ["A"]
        );
        assert_eq!(cache.current_active(), 1.0);
        assert!(load(&mut cache, "2 0 2 B 0 3 New 1", "1"));
        assert_eq!(
            names(&layout_rows(&cache.published_layouts(0, false))),
            ["B"]
        );
        assert!(!load(&mut cache, "3 1 9 2 B 0", "1"));
        assert!(cache.layouts.is_empty());
    }
}

#[test]
fn only_retail_load_resets_character_slots_without_a_file_row() {
    for profile in PROFILES {
        let mut cache = EditModeCacheState::new(profile);
        load(&mut cache, "2 0 2 A 0", "1 2 3 -1 7");
        let expected = if profile == EditModeProfile::Retail {
            [1.0, 2.0, 0.0, -1.0, 0.0]
        } else {
            [1.0, 2.0, 3.0, -1.0, 7.0]
        };
        assert_eq!(cache.character_slots, expected, "{profile:?}");
    }
}

#[test]
fn default_layout_flag_one_selects_two() {
    let mut cache = EditModeCacheState::new(EditModeProfile::Ptr);
    let numbers = [(7, 0), (7, 1), (7, 2)].map(|(preferred, flag)| {
        cache.seed_default_layout_fixture(preferred, flag);
        cache.default_layout_number()
    });
    assert_eq!(numbers, [7.0, 2.0, 7.0]);
}
