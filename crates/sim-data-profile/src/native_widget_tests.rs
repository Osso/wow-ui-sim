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
    let widget = NativeWidget::find(widget).unwrap();
    widget.all_methods().contains(method)
}

#[test]
fn lookup_finds_every_widget_parent_and_method() {
    for widget in WIDGETS {
        assert_eq!(NativeWidget::find(widget.name), Some(widget));
        for parent in widget.parents {
            assert!(NativeWidget::find(parent).is_some(), "{parent}");
        }
        let all_methods = widget.all_methods();
        for method in widget.methods {
            assert!(all_methods.contains(method), "{}:{method}", widget.name);
        }
        for script in widget.scripts {
            assert_eq!(widget.script(script), Some(*script), "{}", widget.name);
            let upper = script.to_ascii_uppercase();
            assert_eq!(widget.script(&upper), Some(*script), "{}", widget.name);
            assert_eq!(NativeWidget::any_script(script), Some(*script));
        }
    }
    assert_eq!(NativeWidget::find("NoSuchWidget"), None);
    assert_eq!(NativeWidget::find("MOVIEFRAME"), None);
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

#[test]
fn a_widget_has_its_own_and_inherited_scripts_only() {
    let script = |widget: &str, name| NativeWidget::find(widget).unwrap().script(name);
    assert_eq!(script("Button", "onclick"), Some("OnClick"));
    assert_eq!(script("CheckButton", "OnClick"), Some("OnClick"));
    assert_eq!(script("Button", "OnEvent"), Some("OnEvent"));
    assert_eq!(script("Texture", "OnEnter"), Some("OnEnter"));
    assert_eq!(script("Alpha", "OnFinished"), Some("OnFinished"));
    assert_eq!(script("Alpha", "OnLoop"), None);
    assert_eq!(script("Frame", "OnClick"), None);
    assert_eq!(script("Texture", "OnEvent"), None);
    assert_eq!(NativeWidget::any_script("ONCLICK"), Some("OnClick"));
    assert_eq!(NativeWidget::any_script("OnNoSuchScript"), None);
}

/// Clean-room answer 187.
#[test]
fn the_retail_clients_have_three_tooltip_scripts() {
    let tooltip = NativeWidget::find("GameTooltip").unwrap();
    let retail = cfg!(any(
        feature = "profile-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ));
    assert_eq!(tooltip.scripts.len(), if retail { 3 } else { 10 });
    assert!(tooltip.script("OnTooltipCleared").is_some());
    assert_eq!(tooltip.script("OnTooltipSetItem").is_none(), retail);
}
