use super::*;

const PROFILES: [EditModeProfile; 4] = [
    EditModeProfile::Retail,
    EditModeProfile::Ptr,
    EditModeProfile::Classic,
    EditModeProfile::WowForever,
];
/// Clients with one bank of slots per interface style.
const STYLED: [EditModeProfile; 2] = [EditModeProfile::WowForever, EditModeProfile::Ptr];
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

/// The Lua index of an unset slot: VERIFIED 1 (items 55, 66c), on Mists 2 (item 66c).
fn unset_index(profile: EditModeProfile) -> f64 {
    if profile == EditModeProfile::Classic {
        2.0
    } else {
        1.0
    }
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
            cache.set_active_layout(index, with_rule_14(1));
            assert_eq!(
                cache.character_slots, [UNSET_SLOT; 5],
                "{profile:?} {index}"
            );
        }
        cache.set_active_layout(presets + 1.0, context(1));
        assert_eq!(active(&cache, 1), presets + 1.0);
        let first_saved = presets as i32;
        assert_eq!(cache.character_slots, [first_saved; 5]);
        cache.set_active_layout(presets + 2.0, context(1));
        let mut expected = [first_saved; 5];
        expected[1] = first_saved + 1;
        assert_eq!(cache.character_slots, expected);
    }
}

/// The slot that selecting `index` writes for `stored`, UNSET_SLOT when it writes none.
fn written_slot(profile: EditModeProfile, stored: i32, index: f64, context: LayoutContext) -> i32 {
    let mut cache = EditModeCacheState::new(profile);
    *cache.slots_mut(context.gamepad) = [stored; 5];
    cache.set_active_layout(index, context);
    let slot = cache.stored_slot(context);
    if slot == stored { UNSET_SLOT } else { slot }
}

/// Selecting the first two presets on unset slots. VERIFIED: Retail compares the
/// published value (item 65), PTR, Mists and Forever the default of an unset slot
/// (items 66c, 67a).
#[test]
fn set_active_layout_on_unset_slots_follows_the_compare_rule() {
    for (profile, first, second) in [
        (EditModeProfile::Retail, UNSET_SLOT, 1),
        (EditModeProfile::Ptr, UNSET_SLOT, 1),
        (EditModeProfile::Classic, 0, UNSET_SLOT),
        (EditModeProfile::WowForever, UNSET_SLOT, 1),
    ] {
        let written = [1.0, 2.0].map(|index| written_slot(profile, UNSET_SLOT, index, context(1)));
        assert_eq!(written, [first, second], "{profile:?}");
    }
}

/// VERIFIED (item 65 Retail): the other slots do not change the comparison.
#[test]
fn set_active_layout_fills_only_the_unset_slots_of_the_other_specializations() {
    for profile in PROFILES {
        let mut cache = EditModeCacheState::new(profile);
        cache.character_slots = [1, UNSET_SLOT, 1, UNSET_SLOT, 1];
        cache.set_active_layout(1.0, context(1));
        let slot = match profile {
            EditModeProfile::Classic => 0,
            _ => UNSET_SLOT,
        };
        assert_eq!(cache.character_slots, [1, slot, 1, slot, 1], "{profile:?}");
    }
}

/// VERIFIED (items 66c, 67a): the stored gamepad preset publishes 1, but the setter
/// compares it before that remap.
#[test]
fn styled_clients_compare_the_slot_before_the_published_remap() {
    for profile in STYLED {
        let written = [1.0, 3.0].map(|index| written_slot(profile, 2, index, context(1)));
        assert_eq!(written, [0, UNSET_SLOT], "{profile:?}");
        let unset = [1.0, 3.0].map(|index| written_slot(profile, UNSET_SLOT, index, gamepad(1)));
        assert_eq!(unset, [0, UNSET_SLOT], "{profile:?} gamepad default");
    }
}

/// VERIFIED (items 66c, 67a).
#[test]
fn styled_unset_slots_compare_the_experience_preset() {
    for profile in STYLED {
        let mut cache = EditModeCacheState::new(profile);
        cache.seed_default_layout_fixture(1);
        cache.set_active_layout(2.0, context(0));
        assert_eq!(cache.character_slots, [UNSET_SLOT; 5], "{profile:?}");
        assert_eq!(active(&cache, 0), 2.0, "{profile:?}");
        cache.set_active_layout(1.0, context(0));
        assert_eq!(cache.character_slots, [0; 5], "{profile:?}");
        assert_eq!(active(&cache, 0), 1.0, "{profile:?}");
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

/// Items 55, 56 and 66c: Lua sees slot + 1. An unset slot and a slot after the last
/// layout read the default.
#[test]
fn character_file_slots_are_zero_based() {
    let two_layouts = "2 0 1 A 0 1 B 0";
    for profile in PROFILES {
        let presets = profile.preset_count();
        let unset = unset_index(profile);
        for (slot, index) in [
            (-1.0, unset),
            (0.0, 1.0),
            (1.0, 2.0),
            (presets, presets + 1.0),
            (presets + 1.0, presets + 2.0),
            (presets + 2.0, unset),
        ] {
            let mut cache = EditModeCacheState::new(profile);
            load(&mut cache, two_layouts, &slot.to_string());
            // VERIFIED (item 68): Retail and Mists store their default for a slot without a row.
            assert_eq!(active(&cache, 0), index, "{profile:?} {slot}");
            assert_eq!(active(&cache, 1), unset, "{profile:?} missing slot");
        }
    }
}

#[test]
fn a_new_character_has_the_default_preset_active() {
    for profile in PROFILES {
        let cache = EditModeCacheState::new(profile);
        let unset = unset_index(profile);
        assert_eq!([0, 1, 4].map(|slot| active(&cache, slot)), [unset; 3]);
    }
}

fn assert_styled_selection(profile: EditModeProfile) {
    let mut cache = saved(profile, &[("A", ACCOUNT), ("B", ACCOUNT)]);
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
        assert_eq!(active(&cache, 1), index, "{profile:?} {slot}");
        assert_eq!(active_in(&cache, gamepad(1)), with_gamepad, "{slot}");
        cache.seed_default_layout_fixture(1);
        assert_eq!(active(&cache, 1), with_experience_preset, "{slot}");
    }
}

/// VERIFIED (items 61, 66c).
#[test]
fn styled_selection_follows_the_interface_style() {
    for profile in STYLED {
        assert_styled_selection(profile);
    }
}

/// VERIFIED (items 61, 66c): the remap is only in the published value.
#[test]
fn styled_clients_store_the_gamepad_preset_and_keep_one_bank_per_style() {
    for profile in STYLED {
        let mut cache = saved(profile, &[("A", ACCOUNT)]);
        cache.set_active_layout(3.0, context(0));
        assert_eq!(active(&cache, 0), 1.0);
        assert_eq!(cache.character_slots, [2; 5]);
        cache.set_active_layout(4.0, gamepad(0));
        assert_eq!(active_in(&cache, gamepad(0)), 3.0, "A is not a gamepad row");
        assert_eq!(
            (cache.character_slots, cache.gamepad_slots),
            ([2; 5], [3; 5]),
            "{profile:?}"
        );
    }
}

/// VERIFIED: Forever (item 61), and 1 on Mists (item 66c). INFERRED: PTR, and an index
/// above 5.
#[test]
fn an_invalid_specialization_ignores_the_slots() {
    for profile in PROFILES {
        if profile == EditModeProfile::Retail {
            continue; // UNKNOWN: the published value.
        }
        let mut cache = saved(profile, &[("A", ACCOUNT)]);
        cache.seed_default_layout_fixture(1);
        for spec_index in [0, 6] {
            let none = LayoutContext {
                spec_index,
                ..LayoutContext::default()
            };
            cache.set_active_layout(profile.preset_count() + 1.0, none);
            assert_eq!(cache.character_slots, [UNSET_SLOT; 5]);
            assert_eq!(active_in(&cache, none), 1.0, "{profile:?} {spec_index}");
            let with_gamepad = LayoutContext {
                gamepad: true,
                ..none
            };
            let expected = if STYLED.contains(&profile) { 3.0 } else { 1.0 };
            assert_eq!(active_in(&cache, with_gamepad), expected, "{profile:?}");
        }
    }
}

#[test]
fn a_row_saved_with_an_interface_style_uses_it() {
    for profile in STYLED {
        let mut cache = EditModeCacheState::new(profile);
        let row = EditModeValue::object([
            ("layoutType", EditModeValue::Number(ACCOUNT)),
            ("interfaceStyle", EditModeValue::Number(1.0)),
        ]);
        cache.save_layouts(save_info(vec![row]));
        cache.set_active_layout(4.0, gamepad(0));
        assert_eq!(active_in(&cache, gamepad(0)), 4.0, "{profile:?}");
    }
}

/// A file before version 4 names no style.
#[test]
fn old_ptr_layouts_belong_to_the_mouse_and_keyboard_interface() {
    let mut cache = EditModeCacheState::new(EditModeProfile::Ptr);
    load(&mut cache, "2 0 1 A 0", "3 3 3 3 3");
    assert_eq!(active(&cache, 0), 4.0);
}

#[test]
fn character_layouts_follow_account_layouts_unless_rule_14_is_active() {
    let rows = [
        ("C1", CHARACTER),
        ("A1", ACCOUNT),
        ("C2", CHARACTER),
        ("A2", ACCOUNT),
    ];
    let cache = saved(EditModeProfile::Retail, &rows);
    let hidden = layout_rows(&cache.published_layouts(with_rule_14(0)));
    assert_eq!(names(&hidden), ["A1", "A2"]);
    let shown = layout_rows(&cache.published_layouts(context(0)));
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
        (key(2.0), row_value("preset", 0.0)),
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
        assert!(!cache.accept_added_layout(first + 1.0, true, with_rule_14(0)));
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

/// VERIFIED (items 62a, 66c). INFERRED: Era and Anniversary follow Mists.
#[test]
fn reconcile_flag_lasts_until_the_next_event() {
    for profile in PROFILES {
        let mut cache = EditModeCacheState::new(profile);
        load(&mut cache, "2 0 1 A 0", "0 0 0 0 0");
        assert!(cache.take_reconcile(), "{profile:?} first load");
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

/// Item 70c: Blizzard's manager saves the rows and then names the changed index.
#[test]
fn an_account_change_moves_the_slots_of_character_layouts() {
    for profile in PROFILES {
        let first = profile.preset_count();
        let mut cache = saved(profile, &[("A", ACCOUNT), ("C", CHARACTER)]);
        cache.set_active_layout(first + 2.0, context(0));
        cache.gamepad_slots = cache.character_slots;
        let slot = first as i32 + 1;

        let rows = [("A", ACCOUNT), ("B", ACCOUNT), ("C", CHARACTER)];
        cache.save_layouts(save_info(
            rows.map(|(name, kind)| row_value(name, kind)).into(),
        ));
        assert_eq!(cache.character_slots, [slot; 5], "a save moves no slot");
        assert!(cache.accept_added_layout(first + 2.0, false, context(0)));
        assert_eq!(cache.character_slots, [slot + 1; 5], "{profile:?}");
        assert_eq!(cache.gamepad_slots, [slot + 1; 5], "{profile:?}");

        let rows = [("B", ACCOUNT), ("C", CHARACTER)];
        cache.save_layouts(save_info(
            rows.map(|(name, kind)| row_value(name, kind)).into(),
        ));
        assert!(cache.delete_layout(first + 1.0, false));
        assert_eq!(cache.character_slots, [slot; 5], "{profile:?}");
        assert_eq!(cache.gamepad_slots, [slot; 5], "{profile:?}");
        assert_eq!(active(&cache, 0), first + 2.0, "C stays selected");
    }
}

/// VERIFIED (item 70b).
#[test]
fn a_save_replaces_both_lists_and_keeps_five_rows_of_each_type() {
    let mut cache = saved(EditModeProfile::Retail, &[("Old", CHARACTER)]);
    let mut rows = vec![row_value("A", ACCOUNT); 6];
    cache.save_layouts(save_info(rows.clone()));
    let published = cache.published_layouts(context(0));
    assert_eq!(names(&layout_rows(&published)), ["A"; 5]);
    rows.push(row_value("C", CHARACTER));
    rows.push(row_value("other", 3.0));
    cache.save_layouts(save_info(rows));
    let published = cache.published_layouts(context(0));
    assert_eq!(
        names(&layout_rows(&published)),
        ["A", "A", "A", "A", "A", "C"]
    );
}

/// VERIFIED (item 71): the save uses the check of the file.
#[test]
fn a_save_drops_systems_that_the_client_does_not_accept() {
    let system = |id, index| {
        EditModeValue::object([
            ("system", EditModeValue::Number(id)),
            ("systemIndex", index),
        ])
    };
    let kept = system(0.0, EditModeValue::Number(13.0));
    let systems = vec![
        system(0.0, EditModeValue::Number(14.0)),
        system(0.0, EditModeValue::Nil),
        system(1.0, EditModeValue::Number(0.0)),
        kept.clone(),
    ];
    let row = EditModeValue::object([
        ("layoutType", EditModeValue::Number(ACCOUNT)),
        ("systems", EditModeValue::array(systems)),
    ]);
    for profile in PROFILES {
        let mut cache = EditModeCacheState::new(profile);
        cache.save_layouts(save_info(vec![row.clone()]));
        let rows = layout_rows(&cache.published_layouts(context(0)));
        let expected = EditModeValue::array(vec![kept.clone()]);
        assert_eq!(rows[0].field("systems"), Some(&expected), "{profile:?}");
    }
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

/// Load an account file and a character file of the client with these slots; the
/// slots that are not named stay unset.
fn load(cache: &mut EditModeCacheState, account: &str, slots: &str) -> ImportProblems {
    let mut slots: Vec<&str> = slots.split_whitespace().collect();
    slots.resize(5, "-1");
    let slots = slots.join(" ");
    let character = if STYLED.contains(&cache.profile) {
        format!("5 {slots} -1 -1 -1 -1 -1\0")
    } else {
        format!("2 {slots}\0")
    };
    load_files(cache, account, &character)
}

fn load_files(cache: &mut EditModeCacheState, account: &str, character: &str) -> ImportProblems {
    cache.load(CacheLoad {
        account: Ok(Some(account)),
        character: Ok(Some(character)),
        preset_count: cache.profile.preset_count(),
        default_settings: crate::default_account_settings(&[0.0, 1.0, 2.0]),
    })
}

#[test]
fn load_replaces_rows_and_merges_cached_settings_over_defaults() {
    for profile in PROFILES {
        let mut cache = saved(profile, &[("old", ACCOUNT)]);
        assert_eq!(load(&mut cache, "2 2 9 8 1 A 0", "1").account, None);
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
        assert!(load(&mut cache, "2 0 1 B 0 3 New 1", "1").account.is_some());
        assert_eq!(
            names(&layout_rows(&cache.published_layouts(context(0)))),
            ["B"]
        );
        assert!(load(&mut cache, "9 1 9 1 B 0", "1").account.is_some());
        assert!(cache.layouts.is_empty());
    }
}

/// Item 68.
#[test]
fn clients_with_two_presets_reset_file_slots_without_a_layout() {
    for profile in PROFILES {
        let mut cache = EditModeCacheState::new(profile);
        load(&mut cache, "2 0 1 A 0", "1 2 3 -1 7");
        let expected = match profile {
            EditModeProfile::Retail => [1, 2, 0, -1, 0],
            EditModeProfile::Classic => [1, 2, 1, -1, 1],
            _ => [1, 2, 3, -1, 7],
        };
        assert_eq!(cache.character_slots, expected, "{profile:?}");
    }
}

#[test]
fn load_reports_each_file_that_was_not_read_as_written() {
    for profile in PROFILES {
        let mut cache = EditModeCacheState::new(profile);
        for empty in ["", "\0", " \n"] {
            let problems = load_files(&mut cache, empty, empty);
            assert_eq!(problems, ImportProblems::default());
        }
        let problems = load(&mut cache, "2 0 1 A 0\0", "0 1 0");
        assert_eq!(problems, ImportProblems::default());
        for damaged in ["9 0", "x", "2", "2 3 1", "2 0 3 New 1"] {
            let problems = load(&mut cache, damaged, "0 1 0");
            assert!(problems.account.is_some(), "{profile:?} {damaged}");
            assert_eq!(problems.character, None, "{profile:?} {damaged}");
        }
        for damaged in ["0 0 0 0", "0 x 0 0 0", "9 0 0 0 0 0 0 0"] {
            let problems = load_files(&mut cache, "2 0 1 A 0\0", damaged);
            assert_eq!(problems.account, None, "{profile:?} {damaged}");
            assert!(problems.character.is_some(), "{profile:?} {damaged}");
        }
    }
}

/// Items 67b and c: the slots of both interface styles and the layouts of both files.
#[test]
fn version_five_files_fill_both_banks_and_both_layout_kinds() {
    for profile in STYLED {
        let mut cache = EditModeCacheState::new(profile);
        let account = "5 0 5 My UI 0 0 3 Pad 1 0\0";
        let problems = load_files(&mut cache, account, "5 3 -1 5 0 1 4 -1 2 0 1 4 Hero 0 0\0");
        assert_eq!(problems, ImportProblems::default());
        let published = cache.published_layouts(context(0));
        assert_eq!(names(&layout_rows(&published)), ["My UI", "Pad", "Hero"]);
        assert_eq!(active(&cache, 0), 4.0, "{profile:?}");
        assert_eq!(active_in(&cache, gamepad(0)), 5.0, "{profile:?}");
        assert_eq!(active(&cache, 2), 6.0, "{profile:?}");
    }
}

/// The worked example of item 72: two presets, then the Account and Character layouts.
#[test]
fn retail_file_slots_select_presets_then_account_then_character_layouts() {
    let load_example = |slots: &str| {
        let mut cache = EditModeCacheState::new(EditModeProfile::Retail);
        let character = format!("2 {slots} 1 C 0\0");
        let problems = load_files(&mut cache, "2 0 1 A 0 1 B 0\0", &character);
        assert_eq!(problems, ImportProblems::default());
        cache
    };
    let mut cache = load_example("0 1 2 3 4");
    let published = cache.published_layouts(context(0));
    assert_eq!(names(&layout_rows(&published)), ["A", "B", "C"]);
    let indices = [0, 1, 2, 3, 4].map(|spec| active(&cache, spec));
    assert_eq!(indices, [1.0, 2.0, 3.0, 4.0, 5.0]);
    assert_eq!(active(&load_example("-1 -1 -1 -1 -1"), 0), 1.0);

    assert!(cache.accept_added_layout(3.0, false, context(0)));
    assert_eq!(cache.character_slots, [0, 1, 3, 4, 5]);
    assert!(cache.delete_layout(3.0, false));
    assert_eq!(cache.character_slots, [0, 1, 2, 3, 4]);
}

/// The character file is intact, so its slots stay for a later complete import.
#[test]
fn a_damaged_account_file_does_not_reset_the_retail_slots() {
    let mut cache = EditModeCacheState::new(EditModeProfile::Retail);
    load(&mut cache, "9 0", "2 3 0 1 -1");
    cache.apply_copies(None, None);
    assert_eq!(cache.character_slots, [2, 3, 0, 1, UNSET_SLOT]);
    assert_eq!(active(&cache, 0), 1.0, "no layout for the slot");
    let account = EditModeCacheState::new(EditModeProfile::Retail).account_copy();
    cache.apply_copies(Some(account), None);
    assert_eq!(cache.character_slots, [0, 0, 0, 1, UNSET_SLOT]);
}

#[test]
fn default_layout_is_the_gamepad_preset_for_the_gamepad_interface() {
    let mut cache = EditModeCacheState::new(EditModeProfile::Ptr);
    cache.seed_default_layout_fixture(1);
    let numbers = [false, true].map(|gamepad| cache.default_layout_number(gamepad));
    assert_eq!(numbers, [1.0, 2.0]);
}

fn assert_copies_restore(profile: EditModeProfile) {
    let mut cache = saved(profile, &[("C", CHARACTER), ("A", ACCOUNT)]);
    cache.layouts[1].spec_byte = 1.0;
    cache.character_slots = [UNSET_SLOT, 3, UNSET_SLOT, 0, 1];
    cache.gamepad_slots = [3, UNSET_SLOT, UNSET_SLOT, UNSET_SLOT, UNSET_SLOT];
    cache.set_account_setting(2.0, 0.0, Vec::new());
    let (account, character) = (cache.account_copy(), cache.character_copy());

    let mut restored = saved(profile, &[("Imported", ACCOUNT)]);
    restored.account_settings = Some(vec![setting_record(2.0, 1.0), setting_record(99.0, 7.0)]);
    restored.apply_copies(Some(account), Some(character.clone()));

    assert_eq!(restored.character_copy(), character, "{profile:?}");
    assert_eq!(restored.gamepad_slots, cache.gamepad_slots, "{profile:?}");
    let published = restored.published_layouts(context(0));
    assert_eq!(names(&layout_rows(&published)), ["A", "C"]);
    assert_eq!(restored.layouts[0].spec_byte, 1.0);
    let settings = setting_pairs(&restored.account_settings(Vec::new()));
    assert!(settings.contains(&(2.0, 0.0)), "the copy wins");
    assert!(settings.contains(&(99.0, 7.0)), "a new setting stays");
}

#[test]
fn copies_restore_slots_and_layouts_of_both_kinds() {
    for profile in PROFILES {
        assert_copies_restore(profile);
    }
}

/// The copy holds the raw slot, not the default of the client.
#[test]
fn copies_keep_unset_slots_unset() {
    for profile in PROFILES {
        let character = EditModeCacheState::new(profile).character_copy();
        let mut restored = EditModeCacheState::new(profile);
        restored.character_slots = [0, 1, 0, 1, 0];
        restored.gamepad_slots = [2; 5];
        restored.apply_copies(None, Some(character));
        assert_eq!(restored.character_slots, [UNSET_SLOT; 5], "{profile:?}");
        assert_eq!(restored.gamepad_slots, [UNSET_SLOT; 5], "{profile:?}");
        assert_eq!(active(&restored, 0), unset_index(profile), "{profile:?}");
    }
}

/// A new world entry in the same process loads the files again.
#[test]
fn a_file_load_resets_both_slot_banks() {
    for profile in STYLED {
        let mut cache = EditModeCacheState::new(profile);
        cache.character_slots = [1; 5];
        cache.gamepad_slots = [2; 5];
        load(&mut cache, "2 0", "-1 -1 -1 -1 -1");
        assert_eq!(cache.character_slots, [UNSET_SLOT; 5], "{profile:?}");
        assert_eq!(cache.gamepad_slots, [UNSET_SLOT; 5], "{profile:?}");
    }
}

/// Each interface style selects from its own restored bank.
#[test]
fn copies_keep_the_selection_of_both_interface_styles() {
    for profile in STYLED {
        let mut cache = saved(profile, &[("A", ACCOUNT), ("B", ACCOUNT)]);
        cache.layouts[1].spec_byte = 1.0;
        cache.set_active_layout(4.0, context(0));
        cache.set_active_layout(5.0, gamepad(0));
        let mut restored = EditModeCacheState::new(profile);
        restored.apply_copies(Some(cache.account_copy()), Some(cache.character_copy()));
        assert_eq!(active(&restored, 0), 4.0, "{profile:?}");
        assert_eq!(active_in(&restored, gamepad(0)), 5.0, "{profile:?}");
    }
}

#[test]
fn an_account_copy_alone_keeps_the_imported_slots() {
    let account = saved(EditModeProfile::Retail, &[("A", ACCOUNT)]).account_copy();
    let mut cache = saved(EditModeProfile::Retail, &[("X", ACCOUNT), ("Y", ACCOUNT)]);
    cache.character_slots = [1, 2, 3, UNSET_SLOT, 0];
    cache.apply_copies(Some(account), None);
    assert_eq!(cache.character_slots, [1, 2, 0, UNSET_SLOT, 0]);
}
