//! Raised value of a frame (clean-room answers 208, section 5, and 210).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env_with_window() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local window = CreateFrame("Frame", "RaisedWindow", UIParent)
        window:SetToplevel(true)
        window:Hide()
        window:Show()
        CreateFrame("Frame", "RaisedMember", window)
        local high = CreateFrame("Frame", "RaisedHighMember", window)
        high:SetFrameStrata("HIGH")
        CreateFrame("Frame", "RaisedHighLeaf", high)
        local other = CreateFrame("Frame", "RaisedOther", UIParent)
        other:SetToplevel(true)
    "#,
    )
    .unwrap();
    env
}

fn raised(env: &WowLuaEnv, name: &str) -> u64 {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name(name).unwrap();
    state.widgets.get(id).unwrap().raised
}

#[test]
fn raise_targets_the_toplevel_window_and_skips_other_strata() {
    let env = env_with_window();
    env.exec("RaisedOther:Raise() RaisedMember:Raise()")
        .unwrap();

    let window = raised(&env, "RaisedWindow");
    assert!(window > raised(&env, "RaisedOther"));
    assert_eq!(raised(&env, "RaisedMember"), window);
    assert!(raised(&env, "RaisedHighMember") < window);
    assert!(raised(&env, "RaisedHighLeaf") < window);

    env.exec("RaisedWindow:Raise()").unwrap();
    assert_eq!(raised(&env, "RaisedWindow"), window, "already on top");

    env.exec("RaisedMember:Lower()").unwrap();
    assert_eq!(raised(&env, "RaisedWindow"), 0);
    assert_eq!(raised(&env, "RaisedMember"), 0);
}

#[test]
fn construction_and_set_parent_copy_the_value_of_the_parent() {
    let env = env_with_window();
    env.exec(
        r#"
        CreateFrame("Frame", "RaisedMade", RaisedWindow)
        local moved = CreateFrame("Frame", "RaisedMoved")
        CreateFrame("Frame", "RaisedMovedLeaf", moved)
        local high = CreateFrame("Frame", "RaisedMovedHigh", moved)
        high:SetFrameStrata("HIGH")
        CreateFrame("Frame", "RaisedMovedHighLeaf", high)
        moved:SetParent(RaisedMember)
    "#,
    )
    .unwrap();
    let window = raised(&env, "RaisedWindow");
    assert_eq!(raised(&env, "RaisedMade"), window);
    assert_eq!(raised(&env, "RaisedMoved"), window);
    assert_eq!(raised(&env, "RaisedMovedLeaf"), window);
    assert_eq!(raised(&env, "RaisedMovedHigh"), 0);
    assert_eq!(raised(&env, "RaisedMovedHighLeaf"), 0);
}

#[test]
fn set_parent_copies_zero_over_a_value() {
    let env = env_with_window();
    env.exec(
        r#"
        CreateFrame("Frame", "RaisedPlain", UIParent)
        RaisedMember:SetParent(RaisedPlain)
    "#,
    )
    .unwrap();
    assert_eq!(raised(&env, "RaisedMember"), 0);

    env.exec("RaisedMember:SetParent(RaisedWindow) RaisedMember:SetParent(nil)")
        .unwrap();
    assert_eq!(raised(&env, "RaisedMember"), 0);
}

#[test]
fn a_strata_change_writes_no_raised_value() {
    let env = env_with_window();
    let first = raised(&env, "RaisedWindow");

    env.exec(
        r#"
        RaisedMember:SetFrameStrata("HIGH")
        RaisedOther:Raise()
        RaisedWindow:Raise()
        RaisedMember:SetFrameStrata("MEDIUM")
        RaisedWindow:Raise()
        RaisedMember:SetParent(RaisedWindow)
    "#,
    )
    .unwrap();

    assert!(raised(&env, "RaisedWindow") > first);
    assert_eq!(raised(&env, "RaisedMember"), first);
}

#[test]
fn a_frame_that_holds_the_value_ends_the_walk() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local outer = CreateFrame("Frame", "RaisedOuter", UIParent)
        outer:SetToplevel(true)
        local inner = CreateFrame("Frame", "RaisedInner", outer)
        inner:SetToplevel(true)
        inner:Raise()
        outer:Lower()
    "#,
    )
    .unwrap();

    assert_eq!(raised(&env, "RaisedOuter"), 0);
    assert!(raised(&env, "RaisedInner") > 0);
}

#[test]
fn set_parent_raises_a_toplevel_frame_after_the_copy() {
    let env = env_with_window();
    env.exec(
        r#"
        local hidden = CreateFrame("Frame", nil, UIParent)
        hidden:Hide()
        local moved = CreateFrame("Frame", "RaisedPopup", hidden)
        moved:SetToplevel(true)
        -- A target that holds the last value of the counter does not raise.
        RaisedOther:Raise()
        moved:SetParent(RaisedWindow)
    "#,
    )
    .unwrap();

    assert!(raised(&env, "RaisedPopup") > raised(&env, "RaisedWindow"));
}

#[test]
fn toplevel_child_shows_then_its_parent_raises_above_it() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local parent = CreateFrame("Frame", "RaisedShowParent", UIParent)
        parent:SetToplevel(true)
        parent:Hide()
        local child = CreateFrame("Frame", "RaisedShowChild", parent)
        child:SetToplevel(true)
        child:SetFrameStrata("HIGH")
        parent:Show()
    "#,
    )
    .unwrap();
    assert!(raised(&env, "RaisedShowParent") > raised(&env, "RaisedShowChild"));
    assert!(raised(&env, "RaisedShowChild") > 0);
}

#[test]
fn a_show_raises_the_toplevel_frame_once() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local parent = CreateFrame("Frame", "RaisedOnceParent", UIParent)
        parent:SetToplevel(true)
        parent:Hide()
        local child = CreateFrame("Frame", "RaisedOnceChild", parent)
        child:SetToplevel(true)
        child:SetFrameStrata("HIGH")
        local other = CreateFrame("Frame", "RaisedOnceOther", UIParent)
        other:SetToplevel(true)
        other:Raise()
    "#,
    )
    .unwrap();
    let last = raised(&env, "RaisedOnceOther");
    env.exec("RaisedOnceParent:Show()").unwrap();

    assert_eq!(raised(&env, "RaisedOnceChild"), last + 1);
    assert_eq!(raised(&env, "RaisedOnceParent"), last + 2);
}

#[test]
fn hide_and_set_toplevel_write_no_raised_value() {
    let env = env_with_window();
    let window = raised(&env, "RaisedWindow");
    assert!(window > 0);
    env.exec("RaisedOther:Raise()").unwrap();

    for script in [
        "RaisedWindow:Hide()",
        "RaisedWindow:SetToplevel(false)",
        "RaisedWindow:Show()",
        "RaisedWindow:SetToplevel(true)",
    ] {
        env.exec(script).unwrap();
        assert_eq!(raised(&env, "RaisedWindow"), window, "{script}");
    }
}
