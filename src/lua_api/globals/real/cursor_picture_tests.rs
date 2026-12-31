use super::*;
use crate::lua_api::WowLuaEnv;

fn layers(env: &WowLuaEnv) -> Vec<CursorLayer> {
    cursor_layers(&env.state().borrow())
}

fn paths(env: &WowLuaEnv) -> Vec<String> {
    layers(env).into_iter().map(|layer| layer.path).collect()
}

fn hold(env: &WowLuaEnv, cursor: CursorInfo) {
    env.state().borrow_mut().cursor_item = Some(cursor);
}

#[test]
fn the_cursor_state_selects_the_pointer_picture() {
    let env = WowLuaEnv::new().unwrap();
    assert_eq!(paths(&env), [r"Interface\Cursor\Point"]);
    for (name, path) in [
        ("BUY_CURSOR", r"Interface\Cursor\Buy"),
        ("BUY_ERROR_CURSOR", r"Interface\Cursor\UnableBuy"),
        ("CAST_CURSOR", r"Interface\Cursor\Cast"),
        ("CAST_ERROR_CURSOR", r"Interface\Cursor\UnableCast"),
        ("INTERACT_CURSOR", r"Interface\Cursor\Interact"),
        ("REPAIR_CURSOR", r"Interface\Cursor\Repair"),
        ("UI_MOVE_CURSOR", r"Interface\Cursor\UI-Cursor-Move"),
        ("UI_RESIZE_CURSOR", r"Interface\Cursor\UI-Cursor-Size"),
    ] {
        env.exec(&format!("SetCursor('{name}')")).unwrap();
        assert_eq!(paths(&env), [path], "{name}");
    }
    env.exec("ResetCursor()").unwrap();
    assert_eq!(paths(&env), [r"Interface\Cursor\Point"]);
}

#[test]
fn a_path_of_set_cursor_is_the_picture_until_the_next_change() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r"SetCursor('Interface\\CURSOR\\Driver')").unwrap();
    assert_eq!(paths(&env), [r"Interface\CURSOR\Driver"]);
    env.exec("SetCursor(nil)").unwrap();
    assert_eq!(paths(&env), [r"Interface\Cursor\Point"]);
}

/// `GrabbingHandErrorCursor` is the last member that has a picture.
#[cfg(modern_retail_api)]
#[test]
fn each_cursor_mode_has_a_picture() {
    assert_eq!(pointer_path(0), None);
    for selector in 1..=ERROR_OFFSET + 44 {
        assert!(pointer_path(selector).is_some(), "selector {selector}");
    }
    let ping = pointer_path(ERROR_OFFSET + 38).unwrap();
    assert!(ping.to_lowercase().contains(r"interface\cursor\"), "{ping}");
    assert!(ping.contains("@crop:"), "{ping}");
    assert_ne!(Some(ping), pointer_path(38));
}

#[test]
fn held_content_lies_below_the_pointer_at_the_hot_spot() {
    let env = WowLuaEnv::new().unwrap();
    hold(&env, CursorInfo::Spell { spell_id: 19750 });
    let shown = layers(&env);
    assert_eq!(shown.len(), 2);
    assert_eq!(
        (shown[0].left, shown[0].top, shown[0].size),
        (-16.0, -16.0, 32.0)
    );
    assert_eq!(shown[1].path, r"Interface\Cursor\Point");
    assert_eq!(
        (shown[1].left, shown[1].top, shown[1].size),
        (0.0, 0.0, 32.0)
    );
}

#[test]
fn an_item_and_a_macro_show_their_icons() {
    let env = WowLuaEnv::new().unwrap();
    // The Hearthstone.
    hold(&env, CursorInfo::ActionBar { item_id: 6948 });
    let item = layers(&env).remove(0).path;
    assert_eq!(Some(item.clone()), icon_path(134414));

    env.state().borrow_mut().macros = vec![crate::lua_api::state::MacroInfo {
        name: "Home".into(),
        icon: "134414".into(),
        body: String::new(),
    }];
    hold(&env, CursorInfo::Macro { macro_index: 1 });
    assert_eq!(layers(&env).remove(0).path, item);
}

#[test]
fn money_leaves_only_the_pointer() {
    let env = WowLuaEnv::new().unwrap();
    hold(&env, CursorInfo::Money { copper: 5 });
    assert_eq!(paths(&env), [r"Interface\Cursor\Point"]);
}
