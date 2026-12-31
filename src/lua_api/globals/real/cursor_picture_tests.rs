use super::*;
use crate::lua_api::WowLuaEnv;
use crate::lua_api::globals::real::cursor_presentation::CUSTOM;
use rilua::LuaApiMut;

fn picture(env: &WowLuaEnv) -> CursorPicture {
    cursor_picture(&env.state().borrow(), 1.0).expect("a pointer")
}

fn hold(env: &WowLuaEnv, cursor: CursorInfo) {
    env.state().borrow_mut().cursor_item = Some(cursor);
}

/// The state's selector as the name of its picture.
fn name(env: &WowLuaEnv) -> Option<String> {
    picture_name(env.state().borrow().cursor_storage.presentation_display)
}

#[test]
fn the_modes_have_the_native_numbers() {
    assert_eq!(picture_name(0), None);
    assert_eq!(picture_name(1).as_deref(), Some("Point"));
    assert_eq!(picture_name(23).as_deref(), Some("CampaignQuest"));
    assert_eq!(picture_name(46).as_deref(), Some("UI-Cursor-Size"));
    let first_error = match ACTIVE {
        ClientProfile::Ptr | ClientProfile::WowForever => {
            assert_eq!(picture_name(47).as_deref(), Some("GamepadInteract"));
            48
        }
        _ => 47,
    };
    assert_eq!(picture_name(first_error).as_deref(), Some("UnablePoint"));
    let last_error = first_error + 43;
    assert_eq!(
        picture_name(last_error).as_deref(),
        Some("UnableGrabbingHand")
    );
    assert_eq!(last_error + 1, CUSTOM);
    assert_eq!(picture_name(CUSTOM), None);
}

#[test]
fn a_name_of_set_cursor_selects_its_picture() {
    let env = WowLuaEnv::new().unwrap();
    for (selector, expected) in [
        ("BUY_CURSOR", "Buy"),
        ("BUY_ERROR_CURSOR", "UnableBuy"),
        ("cast_cursor", "Cast"),
        ("REPAIRNPC_CURSOR", "RepairNPC"),
        ("QUEST_LEGENDARY_TURNIN_CURSOR", "LegendaryQuestTurnIn"),
        ("VEHICLE_ERROR_CURSOR", "UnablevehichleCursor"),
        ("UI_MOVE_CURSOR", "UI-Cursor-Move"),
        ("UI_RESIZE_CURSOR", "UI-Cursor-Size"),
    ] {
        env.exec(&format!("assert(SetCursor('{selector}') == true)"))
            .unwrap();
        assert_eq!(name(&env).as_deref(), Some(expected), "{selector}");
    }
    env.exec("ResetCursor()").unwrap();
    assert_eq!(name(&env).as_deref(), Some("Point"));
    let has_gamepad = matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever);
    let gamepad = selector_by_name("GAMEPAD_INTERACT_CURSOR");
    assert_eq!(gamepad.is_some(), has_gamepad);
}

#[test]
fn any_other_text_is_a_file_until_the_next_change() {
    let env = WowLuaEnv::new().unwrap();
    for file in [
        r"Interface\CURSOR\Driver",
        "UI-Cursor-Size",
        "UI_MOVE_ERROR_CURSOR",
        "NO_CURSOR",
        "BOGUS_626",
    ] {
        let code = format!("assert(SetCursor([[{file}]]) == true)");
        env.exec(&code).unwrap();
        assert_eq!(picture(&env).paths, [file]);
    }
    env.exec("SetCursor(nil)").unwrap();
    assert_eq!(name(&env).as_deref(), Some("Point"));
    assert_ne!(picture(&env).paths, ["BOGUS_626"]);
}

/// The payload is the held content; an unchanged selector sends nothing.
#[test]
fn only_a_new_selector_sends_cursor_changed() {
    let env = WowLuaEnv::new().unwrap();
    let count: i32 = env
        .eval(
            r#"
        local count = 0
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('CURSOR_CHANGED')
        frame:SetScript('OnEvent', function(_, _, isDefault, newType, oldType)
            assert(isDefault == true and newType == 0 and oldType == 0)
            count = count + 1
        end)
        SetCursor('BUY_CURSOR')
        SetCursor('BUY_CURSOR')
        SetCursor(nil)
        SetCursor(nil)
        return count
        "#,
        )
        .unwrap();
    assert_eq!(count, 2);
}

#[test]
fn the_preference_or_the_display_scale_selects_the_size() {
    let env = WowLuaEnv::new().unwrap();
    let index = |scale| size_index(&env.state().borrow(), scale);
    let automatic = [1.3, 1.31, 2.0, 2.1, 3.1, 4.0, 4.1].map(index);
    if ACTIVE.shares_retail_12_api() {
        assert_eq!(automatic, [0, 1, 1, 2, 3, 3, 4]);
    } else {
        assert_eq!(automatic, [0, 1, 1, 1, 1, 1, 1]);
    }
    for wanted in 0..SIZES.len() {
        let state = env.state().borrow();
        state
            .cvars
            .set_temporary("cursorSizePreferred", &wanted.to_string());
        assert_eq!(size_index(&state, 1.0), wanted);
    }
}

#[cfg(modern_retail_api)]
#[test]
fn the_atlas_has_a_picture_of_each_size() {
    for (index, size) in SIZES.into_iter().enumerate() {
        let (path, shown) = named_picture("UnablePing", index);
        assert!(path.contains("@crop:"), "{path}");
        assert_eq!(shown, size);
    }
}

#[test]
fn a_picture_without_an_atlas_member_is_the_small_file() {
    let expected = (r"Interface\Cursor\QuestRepeatable".to_owned(), 32);
    assert_eq!(named_picture("QuestRepeatable", 4), expected);
}

#[test]
fn held_content_lies_below_the_item_mask_and_replaces_the_pointer() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("SetCursor('BUY_CURSOR')").unwrap();
    hold(&env, CursorInfo::Spell { spell_id: 19750 });
    let (mask, _) = named_picture("Item", 0);
    let shown = picture(&env);
    assert_eq!(shown.paths[1..], [mask]);
    assert_eq!(shown.size, 32);

    let large = cursor_picture(&env.state().borrow(), 5.0).unwrap();
    let (mask, size) = named_picture("Item", LARGE_MASK);
    assert_eq!(large.paths[1..], [mask]);
    assert_eq!(large.size, size);
}

#[test]
fn an_item_and_a_macro_show_their_icons() {
    let env = WowLuaEnv::new().unwrap();
    // The Hearthstone.
    hold(&env, CursorInfo::ActionBar { item_id: 6948 });
    let item = picture(&env).paths.remove(0);
    assert_eq!(Some(item.clone()), icon_path(134414));

    env.state().borrow_mut().macros = vec![crate::lua_api::state::MacroInfo {
        name: "Home".into(),
        icon: "134414".into(),
        ..Default::default()
    }];
    hold(&env, CursorInfo::Macro { macro_index: 1 });
    assert_eq!(picture(&env).paths.remove(0), item);
}

#[test]
fn a_flyout_shows_its_supplied_icon() {
    let env = WowLuaEnv::new().unwrap();
    let flyout = crate::lua_api::state::SpellFlyoutInfo {
        name: "Portals".into(),
        description: String::new(),
        is_known: true,
        texture_id: Some(134414),
        slots: Vec::new(),
    };
    env.state().borrow_mut().spell_flyouts.insert(1, flyout);
    hold(&env, CursorInfo::Flyout { flyout_id: 1 });
    assert_eq!(Some(picture(&env).paths.remove(0)), icon_path(134414));
}

#[test]
fn money_leaves_only_the_pointer() {
    let env = WowLuaEnv::new().unwrap();
    hold(&env, CursorInfo::Money { copper: 5 });
    assert_eq!(picture(&env).paths, [named_picture("Point", 0).0]);
}

#[test]
fn hide_cursor_hides_the_pointer_and_keeps_the_held_content() {
    let env = WowLuaEnv::new().unwrap();
    assert!(cursor_picture(&env.state().borrow(), 1.0).is_some());
    hold(&env, CursorInfo::Spell { spell_id: 19750 });
    let set_visible = |visible| {
        let mut lua = env.lua.borrow_mut();
        crate::lua_api::globals::real::mouse_probes::set_cursor_visibility(
            lua.state_mut(),
            visible,
        )
        .unwrap();
    };
    set_visible(false);
    assert_eq!(cursor_picture(&env.state().borrow(), 1.0), None);
    assert!(env.state().borrow().cursor_item.is_some());
    set_visible(true);
    assert_eq!(picture(&env).paths.len(), 2);
}
