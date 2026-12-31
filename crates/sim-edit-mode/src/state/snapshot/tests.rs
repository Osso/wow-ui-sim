use super::*;
use crate::EditModeProfile;
use crate::value::setting_record;

const FIRST_SPEC: LayoutContext = LayoutContext {
    spec_index: 1,
    gamepad: false,
    rule_14: false,
};
const NO_FILES: AbsentCaches = AbsentCaches {
    account: true,
    character: true,
};

fn text(value: &str) -> EditModeValue {
    EditModeValue::String(value.to_owned())
}

fn layout(name: &str, layout_type: f64) -> EditModeValue {
    EditModeValue::object([
        ("layoutName", text(name)),
        ("layoutType", EditModeValue::Number(layout_type)),
    ])
}

/// The API gives the Account layouts first.
fn capture(active_index: f64, active_name: &str) -> LayoutSnapshot {
    let names = vec![text("Raid"), text("Ultrawide"), text("Healer")];
    let layouts = vec![
        layout("Raid", 1.0),
        layout("Ultrawide", 1.0),
        layout("Healer", 2.0),
    ];
    LayoutSnapshot::from_capture(&EditModeValue::object([
        ("activeLayout", EditModeValue::Number(active_index)),
        ("activeLayoutName", text(active_name)),
        ("layoutNames", EditModeValue::array(names)),
        ("layouts", EditModeValue::array(layouts)),
        (
            "accountSettings",
            EditModeValue::array(vec![setting_record(2.0, 1.0)]),
        ),
    ]))
}

fn defaults() -> Vec<EditModeValue> {
    vec![setting_record(1.0, 0.0), setting_record(2.0, 0.0)]
}

fn active(cache: &EditModeCacheState) -> Option<f64> {
    let published = cache.published_layouts(FIRST_SPEC);
    published
        .field("activeLayout")
        .and_then(EditModeValue::number)
}

#[test]
fn a_capture_without_cache_files_gives_layouts_settings_and_the_active_one() {
    let mut cache = EditModeCacheState::new(EditModeProfile::Retail);
    let snapshot = capture(4.0, "Ultrawide");
    assert!(cache.apply_snapshot(&snapshot, NO_FILES, defaults(), FIRST_SPEC));
    assert_eq!(cache.visible_layouts(false).len(), 3);
    assert_eq!(active(&cache), Some(4.0));
    assert_eq!(
        cache.account_settings(Vec::new()),
        [setting_record(1.0, 0.0), setting_record(2.0, 1.0)]
    );
}

#[test]
fn a_cache_file_keeps_its_layouts_and_the_captured_name_selects_one() {
    let mut cache = EditModeCacheState::new(EditModeProfile::Retail);
    let from_file = ["Ultrawide", "New"].map(|name| LayoutRow {
        value: layout(name, 1.0),
        spec_byte: 0.0,
    });
    cache.replace_rows_of_kind(false, from_file.to_vec());
    let absent = AbsentCaches {
        account: false,
        character: true,
    };
    let snapshot = capture(4.0, "Ultrawide");
    assert!(cache.apply_snapshot(&snapshot, absent, defaults(), FIRST_SPEC));
    let names: Vec<_> = cache
        .visible_layouts(false)
        .iter()
        .map(|row| row.field("layoutName").cloned())
        .collect();
    assert_eq!(
        names,
        ["Ultrawide", "New", "Healer"].map(|name| Some(text(name)))
    );
    assert_eq!(active(&cache), Some(3.0));
}

#[test]
fn a_captured_preset_is_selected_by_its_index() {
    let mut cache = EditModeCacheState::new(EditModeProfile::Retail);
    let snapshot = capture(2.0, "Klassisch");
    assert!(cache.apply_snapshot(&snapshot, NO_FILES, defaults(), FIRST_SPEC));
    assert_eq!(active(&cache), Some(2.0));
}

#[test]
fn a_deleted_layout_leaves_the_selection() {
    let mut cache = EditModeCacheState::new(EditModeProfile::Retail);
    let before = active(&cache);
    let absent = AbsentCaches::default();
    let snapshot = capture(4.0, "Ultrawide");
    assert!(!cache.apply_snapshot(&snapshot, absent, defaults(), FIRST_SPEC));
    assert_eq!(active(&cache), before);
}
