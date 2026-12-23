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
        cache.preserve_deleted_row_bytes(visible_index - 1, rule_14);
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

fn save_info(rows: Vec<EditModeValue>) -> EditModeValue {
    EditModeValue::object([("layouts", EditModeValue::array(rows))])
}

/// `spec_slot` is the zero-based slot of the specialization.
fn context(spec_slot: usize) -> LayoutContext {
    LayoutContext {
        spec_index: spec_slot as i32 + 1,
        ..LayoutContext::default()
    }
}

fn with_rule_14(spec_slot: usize) -> LayoutContext {
    LayoutContext {
        rule_14: true,
        ..context(spec_slot)
    }
}

fn gamepad(spec_slot: usize) -> LayoutContext {
    LayoutContext {
        gamepad: true,
        ..context(spec_slot)
    }
}

fn active(cache: &EditModeCacheState, spec_slot: usize) -> f64 {
    active_in(cache, context(spec_slot))
}

fn active_in(cache: &EditModeCacheState, context: LayoutContext) -> f64 {
    let published = cache.published_layouts(context);
    let active = published.field("activeLayout");
    active
        .and_then(EditModeValue::number)
        .expect("active layout")
}

fn saved(profile: EditModeProfile, rows: &[(&str, f64)]) -> EditModeCacheState {
    let mut cache = EditModeCacheState::new(profile);
    let rows = rows
        .iter()
        .map(|&(name, kind)| row_value(name, kind))
        .collect();
    cache.save_layouts(save_info(rows));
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
    let mut cache = saved(EditModeProfile::WowForever, &rows);
    let mut visible = layout_rows(&cache.published_layouts(context(0)));
    visible.remove(0);
    assert_eq!(visible.len(), n, "only Account rows are visible");
    cache.save_layouts(save_info(visible));
    reset_equality_comparisons();
    assert!(cache.delete_layout(4.0, false));
    let published = cache.published_layouts(context(0));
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
        let mut cache = saved(profile, &[("A", ACCOUNT), ("C", CHARACTER)]);
        for index in [-1.0, 0.0, 1.5, f64::NAN, f64::INFINITY, presets + 2.0] {
            cache.set_active_layout(index, context(1));
            assert_eq!(
                cache.character_slots, [UNSET_SLOT; 5],
                "{profile:?} {index}"
            );
        }
        cache.set_active_layout(presets + 1.0, context(1));
        assert_eq!(active(&cache, 1), presets + 1.0);
        let first_saved = presets as i32;
        assert_eq!(cache.character_slots, [first_saved; 5]);
        cache.set_active_layout(presets + 2.0, with_rule_14(1));
        let mut expected = [first_saved; 5];
        expected[1] = first_saved + 1;
        assert_eq!(cache.character_slots, expected);
    }
}

/// An unset slot reads 1. Forever compares the raw slot, so selecting 1 writes
/// it (VERIFIED item 61b). Retail compares the published value, so 1 is already
/// active and no slot changes, also when other slots are set (VERIFIED item 65).
/// INFERRED: PTR and the Classic profiles follow Retail.
#[test]
fn set_active_layout_one_is_new_for_unset_slots_only_on_forever() {
    for profile in PROFILES {
        let mut cache = EditModeCacheState::new(profile);
        cache.set_active_layout(1.0, context(1));
        let slot = if profile == EditModeProfile::WowForever {
            0
        } else {
            UNSET_SLOT
        };
        assert_eq!(cache.character_slots, [slot; 5], "{profile:?}");
        assert_eq!(active(&cache, 1), 1.0, "{profile:?}");
        cache.character_slots = [1, UNSET_SLOT, 1, UNSET_SLOT, 1];
        cache.set_active_layout(1.0, context(1));
        assert_eq!(cache.character_slots, [1, slot, 1, slot, 1], "{profile:?}");
    }
}

#[test]
fn set_active_layout_fills_unset_slots_and_the_last_slot_fills_all() {
    let mut cache = EditModeCacheState::new(EditModeProfile::Retail);
    cache.character_slots = [UNSET_SLOT, 0, 0, 0, 0];
    cache.set_active_layout(2.0, context(2));
    assert_eq!(cache.character_slots, [1, 0, 1, 0, 0]);
    cache.set_active_layout(1.0, context(4));
    assert_eq!(cache.character_slots, [1, 0, 1, 0, 0], "slot 4 reads 1");
    cache.set_active_layout(2.0, context(4));
    assert_eq!(cache.character_slots, [1; 5]);
}

/// Items 55 and 56: Lua sees slot + 1, and an unset or invalid slot reads 1.
#[test]
fn character_file_slots_are_zero_based() {
    let two_layouts = "2 0 2 A 0 2 B 0";
    for profile in [
        EditModeProfile::Retail,
        EditModeProfile::Ptr,
        EditModeProfile::Classic,
    ] {
        let presets = profile.preset_count();
        for (slot, index) in [
            (-1.0, 1.0),
            (0.0, 1.0),
            (1.0, 2.0),
            (presets, presets + 1.0),
            (presets + 1.0, presets + 2.0),
            (presets + 2.0, 1.0),
        ] {
            let mut cache = EditModeCacheState::new(profile);
            load(&mut cache, two_layouts, &slot.to_string());
            assert_eq!(active(&cache, 0), index, "{profile:?} {slot}");
            assert_eq!(active(&cache, 1), 1.0, "missing slot");
        }
    }
}

#[test]
fn a_new_character_has_the_first_preset_active() {
    for profile in PROFILES {
        let cache = EditModeCacheState::new(profile);
        assert_eq!([0, 1, 4].map(|slot| active(&cache, slot)), [1.0; 3]);
    }
}

/// VERIFIED (item 61).
#[test]
fn forever_selection_follows_the_interface_style() {
    let mut cache = saved(
        EditModeProfile::WowForever,
        &[("A", ACCOUNT), ("B", ACCOUNT)],
    );
    cache.layouts[1].spec_byte = 1.0;
    for (slot, index, with_experience_preset, with_gamepad) in [
        (UNSET_SLOT, 1.0, 2.0, 3.0),
        (0, 1.0, 1.0, 3.0),
        (1, 2.0, 2.0, 3.0),
        (2, 1.0, 2.0, 3.0),
        (3, 4.0, 4.0, 3.0),
        (4, 1.0, 2.0, 5.0),
        (5, 1.0, 2.0, 3.0),
    ] {
        cache.character_slots = [slot; 5];
        cache.gamepad_slots = [slot; 5];
        cache.seed_default_layout_fixture(0);
        assert_eq!(active(&cache, 1), index, "{slot}");
        assert_eq!(active_in(&cache, gamepad(1)), with_gamepad, "{slot}");
        cache.seed_default_layout_fixture(1);
        assert_eq!(active(&cache, 1), with_experience_preset, "{slot}");
    }
}

/// VERIFIED (item 61): the remap is only in the published value.
#[test]
fn forever_stores_the_gamepad_preset_and_keeps_one_bank_per_style() {
    let mut cache = saved(EditModeProfile::WowForever, &[("A", ACCOUNT)]);
    cache.set_active_layout(3.0, context(0));
    assert_eq!(active(&cache, 0), 1.0);
    assert_eq!(cache.character_slots, [2; 5]);
    cache.set_active_layout(4.0, gamepad(0));
    assert_eq!(active_in(&cache, gamepad(0)), 3.0, "A is not a gamepad row");
    assert_eq!(
        (cache.character_slots, cache.gamepad_slots),
        ([2; 5], [3; 5])
    );
}

/// VERIFIED (item 61).
#[test]
fn forever_without_a_specialization_ignores_the_slots() {
    let mut cache = saved(EditModeProfile::WowForever, &[("A", ACCOUNT)]);
    cache.seed_default_layout_fixture(1);
    let none = LayoutContext::default();
    let none_gamepad = LayoutContext {
        gamepad: true,
        ..none
    };
    cache.set_active_layout(4.0, none);
    assert_eq!(cache.character_slots, [UNSET_SLOT; 5]);
    assert_eq!(active_in(&cache, none), 1.0);
    assert_eq!(active_in(&cache, none_gamepad), 3.0);
}

#[test]
fn a_row_saved_with_an_interface_style_uses_it() {
    let mut cache = EditModeCacheState::new(EditModeProfile::WowForever);
    let row = EditModeValue::object([
        ("layoutType", EditModeValue::Number(ACCOUNT)),
        ("interfaceStyle", EditModeValue::Number(1.0)),
    ]);
    cache.save_layouts(save_info(vec![row]));
    cache.set_active_layout(4.0, gamepad(0));
    assert_eq!(active_in(&cache, gamepad(0)), 4.0);
}

#[test]
fn character_layouts_follow_account_layouts_and_need_rule_14() {
    let rows = [
        ("C1", CHARACTER),
        ("A1", ACCOUNT),
        ("C2", CHARACTER),
        ("A2", ACCOUNT),
    ];
    let cache = saved(EditModeProfile::Retail, &rows);
    let hidden = layout_rows(&cache.published_layouts(context(0)));
    assert_eq!(names(&hidden), ["A1", "A2"]);
    let shown = layout_rows(&cache.published_layouts(with_rule_14(0)));
    assert_eq!(names(&shown), ["A1", "A2", "C1", "C2"]);
}

#[test]
fn save_orders_integer_rows_and_drops_presets_and_other_keys() {
    let mut cache = saved(EditModeProfile::Retail, &[]);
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
    let published = cache.published_layouts(context(0));
    assert_eq!(names(&layout_rows(&published)), ["first", "last"]);
}

/// VERIFIED (item 56e).
#[test]
fn save_does_not_apply_the_active_layout_and_clears_missing_layouts() {
    let mut cache = saved(EditModeProfile::Retail, &[("A", ACCOUNT)]);
    cache.set_active_layout(2.0, context(0));
    cache.save_layouts(EditModeValue::object([(
        "activeLayout",
        EditModeValue::Number(1.0),
    )]));
    assert_eq!(active(&cache, 0), 2.0);
    assert!(cache.layouts.is_empty());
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
        cache.save_layouts(save_info(vec![after]));
        assert_eq!(cache.layouts[0].spec_byte, byte, "saved");
        assert!(cache.delete_layout(4.0, false));
        assert_eq!(cache.layouts[0].spec_byte, byte, "deleted");
    }
}

#[test]
fn added_layout_must_be_a_visible_custom_index() {
    for profile in PROFILES {
        let first = profile.preset_count() + 1.0;
        let mut cache = saved(profile, &[("A", ACCOUNT), ("C", CHARACTER)]);
        assert!(!cache.accept_added_layout(first - 1.0, true, context(0)));
        assert!(!cache.accept_added_layout(first + 1.0, true, context(0)));
        assert_eq!(cache.character_slots, [UNSET_SLOT; 5]);
        assert!(cache.accept_added_layout(first, true, context(0)));
        assert_eq!(active(&cache, 0), first);
    }
}

/// VERIFIED (item 56e).
#[test]
fn added_layout_shifts_the_slots_at_or_after_it() {
    let rows = [("New", ACCOUNT), ("A", ACCOUNT)];
    let mut cache = saved(EditModeProfile::Retail, &rows);
    cache.character_slots = [2, 1, UNSET_SLOT, 0, 3];
    assert!(cache.accept_added_layout(3.0, false, context(0)));
    assert_eq!(cache.character_slots, [3, 1, UNSET_SLOT, 0, 4]);
    assert_eq!(active(&cache, 0), 4.0, "A stays selected");
}

/// VERIFIED (item 62a).
#[test]
fn reconcile_flag_lasts_until_the_next_event() {
    for profile in PROFILES {
        let mut cache = EditModeCacheState::new(profile);
        load(&mut cache, "2 0 1 A 0", "0 0 0 0 0");
        let first_load = matches!(
            profile,
            EditModeProfile::Retail | EditModeProfile::WowForever
        );
        assert_eq!(cache.take_reconcile(), first_load, "{profile:?} first load");
        assert!(!cache.take_reconcile(), "{profile:?} later event");
        cache.request_reconcile();
        cache.set_active_layout(1.0, context(1));
        assert!(cache.take_reconcile(), "{profile:?} imported layout");
        assert!(!cache.take_reconcile(), "{profile:?} after the import");
    }
}

#[test]
fn deletion_shifts_the_slots_after_the_row() {
    let mut cache = saved(EditModeProfile::Retail, &[("B", ACCOUNT), ("C", ACCOUNT)]);
    cache.character_slots = [2, 3, 4, 1, UNSET_SLOT];
    assert!(cache.delete_layout(3.0, false));
    assert_eq!(cache.character_slots, [0, 2, 3, 1, UNSET_SLOT]);
    assert_eq!([0, 1, 3].map(|slot| active(&cache, slot)), [1.0, 3.0, 2.0]);
}

#[test]
fn deletion_accepts_custom_indices_from_before_the_save() {
    // Two rows remain after the save, so the list ended at preset count plus three.
    for (deleted, accepted) in [(2.0, false), (3.0, true), (5.0, true), (6.0, false)] {
        let rows = [("A", ACCOUNT), ("B", ACCOUNT)];
        let mut cache = saved(EditModeProfile::Retail, &rows);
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
    })
}

#[test]
fn load_replaces_rows_and_merges_cached_settings_over_defaults() {
    for profile in PROFILES {
        let mut cache = saved(profile, &[("old", ACCOUNT)]);
        assert!(!load(&mut cache, "2 2 9 8 2 A 0", "1"));
        let settings = cache.account_settings(Vec::new());
        assert_eq!(
            setting_pairs(&settings),
            [(0.0, 9.0), (1.0, 8.0), (2.0, 1.0)]
        );
        assert_eq!(
            names(&layout_rows(&cache.published_layouts(context(0)))),
            ["A"]
        );
        assert_eq!(active(&cache, 0), 2.0);
        assert!(load(&mut cache, "2 0 2 B 0 3 New 1", "1"));
        assert_eq!(
            names(&layout_rows(&cache.published_layouts(context(0)))),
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
            [1, 2, 0, -1, 0]
        } else {
            [1, 2, 3, -1, 7]
        };
        assert_eq!(cache.character_slots, expected, "{profile:?}");
    }
}

#[test]
fn default_layout_is_the_gamepad_preset_for_the_gamepad_interface() {
    let mut cache = EditModeCacheState::new(EditModeProfile::Ptr);
    cache.seed_default_layout_fixture(1);
    let numbers = [false, true].map(|gamepad| cache.default_layout_number(gamepad));
    assert_eq!(numbers, [1.0, 2.0]);
}

#[test]
fn copies_restore_slots_and_layouts_of_both_kinds() {
    let mut cache = saved(
        EditModeProfile::WowForever,
        &[("C", CHARACTER), ("A", ACCOUNT)],
    );
    cache.layouts[1].spec_byte = 1.0;
    cache.character_slots = [UNSET_SLOT, 4, UNSET_SLOT, 0, 1];
    cache.gamepad_slots = [3, UNSET_SLOT, UNSET_SLOT, UNSET_SLOT, UNSET_SLOT];
    cache.set_account_setting(2.0, 0.0, Vec::new());
    let (account, character) = (cache.account_copy(), cache.character_copy());

    let mut restored = saved(EditModeProfile::WowForever, &[("Imported", ACCOUNT)]);
    restored.account_settings = Some(vec![setting_record(2.0, 1.0), setting_record(99.0, 7.0)]);
    restored.apply_copies(Some(account), Some(character.clone()));

    assert_eq!(restored.character_copy(), character);
    let published = restored.published_layouts(with_rule_14(0));
    assert_eq!(names(&layout_rows(&published)), ["A", "C"]);
    assert_eq!(restored.layouts[0].spec_byte, 1.0);
    let settings = setting_pairs(&restored.account_settings(Vec::new()));
    assert!(settings.contains(&(2.0, 0.0)), "the copy wins");
    assert!(settings.contains(&(99.0, 7.0)), "a new setting stays");
}

#[test]
fn an_account_copy_alone_keeps_the_imported_slots() {
    let account = saved(EditModeProfile::Retail, &[("A", ACCOUNT)]).account_copy();
    let mut cache = saved(EditModeProfile::Retail, &[("X", ACCOUNT), ("Y", ACCOUNT)]);
    cache.character_slots = [1, 2, 3, UNSET_SLOT, 0];
    cache.apply_copies(Some(account), None);
    assert_eq!(cache.character_slots, [1, 2, 0, UNSET_SLOT, 0]);
}
