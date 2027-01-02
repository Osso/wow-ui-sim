//! When an edit box sends its events: in the frame update after `OnUpdate`, before a key and at a
//! mouse down, not at the end of a Lua call (clean-room answer 332).

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn a_tick_inside_a_script_sends_the_text_change_after_the_update_script() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetManualClock(0)
        local box = CreateFrame("EditBox", nil, UIParent)
        box:SetSize(100, 20)
        box:SetPoint("CENTER")
        local sent
        box:SetScript("OnTextChanged", function(self) sent = self:GetText() end)
        box:SetScript("OnUpdate", function(self)
            self:SetText("from the tick")
            assert(sent ~= "from the tick")
        end)
        A_Admin.AdvanceTime(0.1)
        assert(sent == "from the tick", tostring(sent))
        "#,
    )
    .unwrap();
}

/// Each box sends its events directly after its own `OnUpdate`, before the next frame.
#[test]
fn a_box_sends_its_text_change_before_the_update_script_of_the_next_box() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetManualClock(0)
        local order, write = {}, false
        for index = 1, 2 do
            local box = CreateFrame("EditBox", nil, UIParent)
            box:SetSize(100, 20)
            box:SetPoint("CENTER")
            box:SetScript("OnTextChanged", function()
                if write then table.insert(order, "text" .. index) end
            end)
            box:SetScript("OnUpdate", function(self)
                if write then
                    table.insert(order, "update" .. index)
                    self:SetText("new")
                end
            end)
        end
        A_Admin.AdvanceTime(0.1)
        write = true
        A_Admin.AdvanceTime(0.1)
        local seen = table.concat(order, ",")
        assert(seen == "update1,text1,update2,text2" or seen == "update2,text2,update1,text1", seen)
        "#,
    )
    .unwrap();
}

/// A focused box with an anchor, after its first update; `sent` holds its later events.
fn env_with_focused_box() -> WowLuaEnv {
    let env = crate::common::new_headless_cursor_env();
    env.exec(
        r#"
        sent = {}
        box = CreateFrame("EditBox", "EventBox", UIParent)
        box:SetAutoFocus(false)
        box:SetSize(100, 20)
        box:SetPoint("CENTER")
        assert(box:SetFont("Fonts\\FRIZQT__.TTF", 14))
        box:SetFocus()
        "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        for script, name in pairs({
            OnCursorChanged = "cursor", OnTextChanged = "text", OnMouseDown = "mouse",
        }) do
            box:SetScript(script, function() table.insert(sent, name) end)
        end
        "#,
    )
    .unwrap();
    assert!(!env.state().borrow().widgets.has_editbox_event());
    env
}

fn sent(env: &WowLuaEnv) -> String {
    env.eval("return table.concat(sent, ',')").unwrap()
}

#[test]
fn a_mouse_down_sends_the_text_change_and_leaves_the_cursor_for_the_update() {
    let env = env_with_focused_box();
    env.exec("box:SetText('new')").unwrap();
    assert_eq!(sent(&env), "");
    let id = env
        .state()
        .borrow()
        .widgets
        .get_id_by_name("EventBox")
        .unwrap();
    let button = env.lua_string("LeftButton");
    env.fire_mouse_down(id, button).unwrap();
    assert_eq!(sent(&env), "mouse,text");
    assert!(env.state().borrow().widgets.has_editbox_event());
    env.fire_on_update(0.016).unwrap();
    assert_eq!(sent(&env), "mouse,text,cursor");
    assert!(!env.state().borrow().widgets.has_editbox_event());
}

#[test]
fn a_new_focus_sends_the_cursor_and_a_kept_focus_does_not() {
    let env = env_with_focused_box();
    env.exec("box:SetFocus()").unwrap();
    env.fire_on_update(0.016).unwrap();
    assert_eq!(sent(&env), "");
    env.exec("box:ClearFocus(); box:SetFocus()").unwrap();
    assert_eq!(sent(&env), "");
    env.fire_on_update(0.016).unwrap();
    assert_eq!(sent(&env), "cursor");
}
