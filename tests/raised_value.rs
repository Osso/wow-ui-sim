//! Raised value of a frame (clean-room answer 208, section 5).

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
fn set_parent_copies_the_raised_value_of_the_new_parent() {
    let env = env_with_window();
    env.exec(
        r#"
        local moved = CreateFrame("Frame", "RaisedMoved")
        moved:SetParent(RaisedMember)
    "#,
    )
    .unwrap();
    assert_eq!(raised(&env, "RaisedMoved"), raised(&env, "RaisedWindow"));

    env.exec("RaisedMoved:SetParent(nil)").unwrap();
    assert_eq!(raised(&env, "RaisedMoved"), 0);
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
