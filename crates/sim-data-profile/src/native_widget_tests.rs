#![cfg(any(
    feature = "profile-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use super::{NativeWidget, WIDGETS};

fn has(widget: &str, method: &str) -> bool {
    NativeWidget::find(widget).unwrap().has_method(method)
}

#[test]
fn lookup_finds_every_widget_parent_and_method() {
    for widget in WIDGETS {
        assert_eq!(NativeWidget::find(widget.name), Some(widget));
        for parent in widget.parents {
            assert!(NativeWidget::find(parent).is_some(), "{parent}");
        }
        for method in widget.methods {
            assert!(widget.has_method(method), "{}:{method}", widget.name);
        }
    }
    assert_eq!(NativeWidget::find("NoSuchWidget"), None);
    assert_eq!(NativeWidget::find("MOVIEFRAME"), None);
    let movie_frame = NativeWidget::find_ignoring_case("MOVIEFRAME").unwrap();
    assert_eq!(movie_frame.name, "MovieFrame");
}

#[test]
fn a_widget_has_its_own_and_inherited_methods_only() {
    assert!(has("Button", "Click"));
    assert!(has("Button", "RegisterEvent"));
    assert!(has("Button", "SetPoint"));
    assert!(!has("Frame", "Click"));
    assert!(!has("Button", "SetScrollChild"));
    assert!(has("GameTooltip", "AddLine"));
    assert!(!has("Button", "AddLine"));
}

#[test]
fn mouse_script_methods_separate_the_12_1_5_and_12_1_7_clients() {
    let expected = cfg!(any(feature = "client-ptr", feature = "client-wowforever"));
    assert_eq!(has("Frame", "MouseDown"), expected);
    assert_eq!(has("Minimap", "SetUsingSoftCursor"), expected);
}

#[test]
fn projected_texture_methods_are_on_the_ptr_actor_only() {
    let method = "SetShowFloatingProjectedTextures";
    assert_eq!(has("Actor", method), cfg!(feature = "client-ptr"));
    assert!(!has("GameTooltip", method));
}
