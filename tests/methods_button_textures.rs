//! Texture-focused tests for button methods.

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn test_get_normal_texture_nil_on_fresh_button() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(r#"local btn = CreateFrame("Button", "TestGetNormTex", UIParent)"#)
        .unwrap();

    let is_nil: bool = env
        .eval("return TestGetNormTex:GetNormalTexture() == nil")
        .unwrap();
    assert!(is_nil, "Fresh button GetNormalTexture should return nil");
}

#[test]
fn test_get_normal_texture_after_set() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local btn = CreateFrame("Button", "TestGetNormTex2", UIParent)
        btn:SetNormalTexture("Interface\\Buttons\\UI-Panel-Button-Up")
    "#,
    )
    .unwrap();

    let obj_type: String = env
        .eval("return TestGetNormTex2:GetNormalTexture():GetObjectType()")
        .unwrap();
    assert_eq!(
        obj_type, "Texture",
        "GetNormalTexture should return a Texture after Set"
    );
}

#[test]
fn test_get_texture_returns_child_of_button() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local btn = CreateFrame("Button", "TestTexChild", UIParent)
        btn:SetNormalTexture("Interface\\Buttons\\UI-Panel-Button-Up")
    "#,
    )
    .unwrap();

    let parent_name: String = env
        .eval("return TestTexChild:GetNormalTexture():GetParent():GetName()")
        .unwrap();
    assert_eq!(
        parent_name, "TestTexChild",
        "Texture child should have button as parent"
    );
}

#[test]
fn test_set_normal_texture_with_path() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local btn = CreateFrame("Button", "TestSetNormTex", UIParent)
        btn:SetNormalTexture("Interface\\Buttons\\UI-Panel-Button-Up")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let btn_id = state.widgets.get_id_by_name("TestSetNormTex").unwrap();
    let btn = state.widgets.get(btn_id).unwrap();

    assert!(
        btn.normal_texture.is_some(),
        "Button normal_texture should be set after SetNormalTexture with path"
    );
    assert!(
        btn.normal_texture
            .as_ref()
            .unwrap()
            .contains("UI-Panel-Button-Up"),
        "normal_texture should contain the texture path"
    );
}

#[test]
fn test_set_pushed_texture_with_path() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local btn = CreateFrame("Button", "TestSetPushTex", UIParent)
        btn:SetPushedTexture("Interface\\Buttons\\UI-Panel-Button-Down")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let btn_id = state.widgets.get_id_by_name("TestSetPushTex").unwrap();
    let btn = state.widgets.get(btn_id).unwrap();

    assert!(
        btn.pushed_texture.is_some(),
        "Button pushed_texture should be set after SetPushedTexture with path"
    );
}

#[test]
fn test_set_highlight_texture_with_path() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local btn = CreateFrame("Button", "TestSetHlTex", UIParent)
        btn:SetHighlightTexture("Interface\\Buttons\\UI-Panel-Button-Highlight")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let btn_id = state.widgets.get_id_by_name("TestSetHlTex").unwrap();
    let btn = state.widgets.get(btn_id).unwrap();

    assert!(
        btn.highlight_texture.is_some(),
        "Button highlight_texture should be set after SetHighlightTexture with path"
    );
}

#[test]
fn test_set_disabled_texture_with_path() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local btn = CreateFrame("Button", "TestSetDisTex", UIParent)
        btn:SetDisabledTexture("Interface\\Buttons\\UI-Panel-Button-Disabled")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let btn_id = state.widgets.get_id_by_name("TestSetDisTex").unwrap();
    let btn = state.widgets.get(btn_id).unwrap();

    assert!(
        btn.disabled_texture.is_some(),
        "Button disabled_texture should be set after SetDisabledTexture with path"
    );
}

#[test]
fn test_set_texture_with_userdata_does_not_overwrite_path() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local btn = CreateFrame("Button", "TestSetTexUD", UIParent)
        btn:SetNormalTexture("Interface\\Buttons\\UI-Panel-Button-Up")
        local tex = btn:GetNormalTexture()
        btn:SetNormalTexture(tex)
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let btn_id = state.widgets.get_id_by_name("TestSetTexUD").unwrap();
    let btn = state.widgets.get(btn_id).unwrap();

    assert!(
        btn.normal_texture.is_some(),
        "normal_texture should still be set after SetNormalTexture with userdata"
    );
    assert!(
        btn.normal_texture
            .as_ref()
            .unwrap()
            .contains("UI-Panel-Button-Up"),
        "normal_texture should still contain original path after userdata set"
    );
}

#[test]
fn test_set_checked_texture() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local cb = CreateFrame("CheckButton", "TestSetChkTex", UIParent)
        cb:SetCheckedTexture("Interface\\Buttons\\CheckButtonCheck")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let cb_id = state.widgets.get_id_by_name("TestSetChkTex").unwrap();
    let cb = state.widgets.get(cb_id).unwrap();

    assert!(
        cb.checked_texture.is_some(),
        "checked_texture should be set after SetCheckedTexture"
    );

    let tex_id = cb.children_keys.get("CheckedTexture").unwrap();
    let tex = state.widgets.get(*tex_id).unwrap();
    assert!(!tex.visible, "CheckedTexture child should start hidden");
}

#[test]
fn test_set_disabled_checked_texture() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local cb = CreateFrame("CheckButton", "TestSetDisChkTex", UIParent)
        cb:SetDisabledCheckedTexture("Interface\\Buttons\\CheckButtonCheckDisabled")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let cb_id = state.widgets.get_id_by_name("TestSetDisChkTex").unwrap();
    let cb = state.widgets.get(cb_id).unwrap();

    assert!(
        cb.disabled_checked_texture.is_some(),
        "disabled_checked_texture should be set after SetDisabledCheckedTexture"
    );

    let tex_id = cb.children_keys.get("DisabledCheckedTexture").unwrap();
    let tex = state.widgets.get(*tex_id).unwrap();
    assert!(
        !tex.visible,
        "DisabledCheckedTexture child should start hidden"
    );
}

#[test]
fn test_get_disabled_checked_texture_nil_when_unset() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local cb = CreateFrame("CheckButton", "TestGetDisChkTexNil", UIParent)
    "#,
    )
    .unwrap();

    let is_nil: bool = env
        .eval("return TestGetDisChkTexNil:GetDisabledCheckedTexture() == nil")
        .unwrap();
    assert!(is_nil, "Fresh checkbutton getter should return nil");
}

#[test]
fn test_get_disabled_checked_texture_returns_child_texture() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local cb = CreateFrame("CheckButton", "TestGetDisChkTex", UIParent)
        cb:SetDisabledCheckedTexture("Interface\\Buttons\\CheckButtonCheckDisabled")
    "#,
    )
    .unwrap();

    let obj_type: String = env
        .eval("return TestGetDisChkTex:GetDisabledCheckedTexture():GetObjectType()")
        .unwrap();
    assert_eq!(
        obj_type, "Texture",
        "Getter should return the disabled checked texture child"
    );

    let parent_name: String = env
        .eval("return TestGetDisChkTex:GetDisabledCheckedTexture():GetParent():GetName()")
        .unwrap();
    assert_eq!(
        parent_name, "TestGetDisChkTex",
        "Disabled checked texture child should stay parented to the checkbutton"
    );
}

#[cfg(feature = "client-wrath")]
#[test]
fn test_set_left_texture() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local btn = CreateFrame("Button", "TestLeftTex", UIParent)
        btn:SetLeftTexture("Interface\\Buttons\\Left")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let btn_id = state.widgets.get_id_by_name("TestLeftTex").unwrap();
    let btn = state.widgets.get(btn_id).unwrap();

    assert!(btn.left_texture.is_some(), "left_texture should be set");
    assert!(btn.left_texture.as_ref().unwrap().contains("Left"));
}

#[cfg(feature = "client-wrath")]
#[test]
fn test_set_middle_texture() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local btn = CreateFrame("Button", "TestMidTex", UIParent)
        btn:SetMiddleTexture("Interface\\Buttons\\Middle")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let btn_id = state.widgets.get_id_by_name("TestMidTex").unwrap();
    let btn = state.widgets.get(btn_id).unwrap();

    assert!(btn.middle_texture.is_some(), "middle_texture should be set");
}

#[cfg(feature = "client-wrath")]
#[test]
fn test_set_right_texture() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local btn = CreateFrame("Button", "TestRightTex", UIParent)
        btn:SetRightTexture("Interface\\Buttons\\Right")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let btn_id = state.widgets.get_id_by_name("TestRightTex").unwrap();
    let btn = state.widgets.get(btn_id).unwrap();

    assert!(btn.right_texture.is_some(), "right_texture should be set");
}

#[cfg(feature = "client-wrath")]
#[test]
fn test_set_three_slice_nil_clears() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local btn = CreateFrame("Button", "TestSliceNil", UIParent)
        btn:SetLeftTexture("Interface\\Buttons\\Left")
        btn:SetLeftTexture(nil)
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let btn_id = state.widgets.get_id_by_name("TestSliceNil").unwrap();
    let btn = state.widgets.get(btn_id).unwrap();

    assert!(
        btn.left_texture.is_none(),
        "left_texture should be nil after setting nil"
    );
}

#[test]
fn test_set_highlight_atlas_creates_texture() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local btn = CreateFrame("Button", "TestHlAtlas", UIParent)
        btn:SetHighlightAtlas("checkbox-minimal")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let btn_id = state.widgets.get_id_by_name("TestHlAtlas").unwrap();
    let btn = state.widgets.get(btn_id).unwrap();
    assert!(
        btn.children_keys.contains_key("HighlightTexture"),
        "SetHighlightAtlas should create HighlightTexture child"
    );
}

#[test]
fn test_texture_children_have_fill_parent_anchors() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local btn = CreateFrame("Button", "TestTexAnchors", UIParent)
        btn:SetSize(100, 30)
        btn:SetNormalTexture("Interface\\Buttons\\UI-Panel-Button-Up")
        btn:SetPushedTexture("Interface\\Buttons\\UI-Panel-Button-Down")
        btn:SetHighlightTexture("Interface\\Buttons\\UI-Panel-Button-Highlight")
        btn:SetDisabledTexture("Interface\\Buttons\\UI-Panel-Button-Disabled")
    "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let btn_id = state.widgets.get_id_by_name("TestTexAnchors").unwrap();
    let btn = state.widgets.get(btn_id).unwrap();

    for key in &[
        "NormalTexture",
        "PushedTexture",
        "HighlightTexture",
        "DisabledTexture",
    ] {
        let tex_id = btn
            .children_keys
            .get(*key)
            .unwrap_or_else(|| panic!("{} should exist", key));
        let tex = state.widgets.get(*tex_id).unwrap();
        assert!(
            !tex.anchors.is_empty(),
            "{} should have fill-parent anchors",
            key
        );
    }
}

#[test]
fn test_set_normal_texture_same_atlas_does_not_mark_render_dirty() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local btn = CreateFrame("Button", "TestRepeatAtlas", UIParent)
        btn:SetNormalTexture("128-RedButton-Exit")
        assert(btn:GetNormalTexture():GetTexture() ~= nil, "the atlas gives a file")
    "#,
    )
    .unwrap();

    let (btn_id, tex_id) = {
        let state = env.state().borrow();
        let btn_id = state.widgets.get_id_by_name("TestRepeatAtlas").unwrap();
        let tex_id = state.widgets.get(btn_id).unwrap().children_keys["NormalTexture"];
        (btn_id, tex_id)
    };

    let _ = env.state().borrow().widgets.take_render_dirty_with_ids();

    env.exec(r#"TestRepeatAtlas:SetNormalTexture("128-RedButton-Exit")"#)
        .unwrap();

    let (dirty_mask, dirty_ids) = env.state().borrow().widgets.take_render_dirty_with_ids();
    let dirty_ids = dirty_ids.unwrap_or_default();

    assert_eq!(
        dirty_mask, 0,
        "repeating the same atlas-backed SetNormalTexture should not dirty rendering"
    );
    assert!(
        !dirty_ids.contains(&btn_id) && !dirty_ids.contains(&tex_id),
        "repeat SetNormalTexture should not mark button or texture child dirty (got {:?})",
        dirty_ids
    );
}

/// Clean-room answer 449, part 7B.
#[test]
fn another_normal_texture_object_hides_the_old_one() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local button, other = CreateFrame("Button"), CreateFrame("Button")
        local old = button:CreateTexture()
        local new = other:CreateTexture(nil, "OVERLAY", nil, 3)
        button:SetNormalTexture(old)
        assert(old:GetNumPoints() > 0, "a texture without points covers the button")
        other:SetNormalTexture(new)
        new:ClearAllPoints()
        new:SetPoint("LEFT", 5, 0)
        new:SetDrawLayer("OVERLAY", 3)

        button:SetNormalTexture(new)
        assert(button:GetNormalTexture() == new and new:GetParent() == button and new:IsShown())
        assert(not old:IsShown() and old:GetParent() == button)
        assert(other:GetNormalTexture() == nil, "the previous button forgets it")
        local layer, sublevel = new:GetDrawLayer()
        assert(layer == "ARTWORK" and sublevel == 0)
        assert(new:GetNumPoints() == 1 and new:GetPoint(1) == "LEFT", "the points stay")

        new:SetDrawLayer("OVERLAY", 3)
        new:Hide()
        button:SetNormalTexture(new)
        assert(new:GetDrawLayer() == "OVERLAY" and not new:IsShown(), "the same object: no change")

        local ok, message = pcall(button.SetNormalTexture, button, other)
        assert(not ok and message:find("Usage: self:SetNormalTexture(asset)", 1, true), message)
    "#,
        )
        .unwrap();
}

/// Clean-room answer 470, 3.1 to 3.4.
#[test]
fn a_state_change_sets_the_shown_flags_of_the_state_textures() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local FILE = "Interface\\Buttons\\WHITE8X8"
        local function expect(button, wanted, message)
            local shown = {}
            for _, state in ipairs({"Normal", "Pushed", "Disabled"}) do
                local texture = button["Get" .. state .. "Texture"](button)
                if texture and texture:IsShown() then shown[#shown + 1] = state end
            end
            shown = table.concat(shown, " ")
            assert(shown == wanted, message .. ": " .. shown)
        end

        local full = CreateFrame("Button")
        full:SetNormalTexture(FILE) full:SetPushedTexture(FILE) full:SetDisabledTexture(FILE)
        expect(full, "Normal", "a new button")
        full:SetButtonState("PUSHED") expect(full, "Pushed", "pushed")
        full:Disable() expect(full, "Disabled", "disabled")
        full:SetButtonState("PUSHED") expect(full, "Pushed", "disabled to pushed")
        full:SetButtonState("NORMAL") expect(full, "Normal", "normal")

        local plain = CreateFrame("Button")
        plain:SetNormalTexture(FILE)
        plain:Disable() expect(plain, "Normal", "disabled without a texture")
        plain:Enable()
        plain:SetButtonState("PUSHED") expect(plain, "Normal", "pushed without a texture")

        local half = CreateFrame("Button")
        half:SetNormalTexture(FILE) half:SetDisabledTexture(FILE)
        half:SetButtonState("PUSHED")
        half:Disable() expect(half, "Normal Disabled", "pushed without a texture, then disabled")

        full:GetNormalTexture():Hide()
        full:SetButtonState("NORMAL") expect(full, "", "the same state changes nothing")
        full:SetNormalTexture("Interface\\Buttons\\UI-Panel-Button-Up")
        expect(full, "", "a file keeps the shown state")
    "#,
        )
        .unwrap();
}

/// Clean-room answer 470, 3.5 to 3.7.
#[test]
fn a_disabled_check_button_without_a_texture_for_it_shows_the_checked_texture() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local FILE = "Interface\\Buttons\\WHITE8X8"
        local button = CreateFrame("CheckButton")
        button:SetCheckedTexture(FILE)
        local checked = button:GetCheckedTexture()
        assert(not checked:IsShown(), "not checked")
        button:Disable()
        button:SetChecked(true)
        assert(checked:IsShown(), "disabled, no texture for it")
        button:SetDisabledCheckedTexture(FILE)
        local disabled = button:GetDisabledCheckedTexture()
        assert(disabled:IsShown() and not checked:IsShown(), "a new texture in the slot of the state")
        button:SetChecked(false)
        assert(not checked:IsShown() and not disabled:IsShown())
        button:SetChecked(true)
        assert(not checked:IsShown() and disabled:IsShown())
        button:Enable()
        assert(checked:IsShown() and not disabled:IsShown())

        checked:Hide()
        button:SetChecked(true)
        assert(not checked:IsShown(), "the present value does nothing")
        button:SetEnabled(true)
        assert(checked:IsShown(), "SetEnabled applies the rule again")
    "#,
        )
        .unwrap();
}

/// INFERRED from the thumb and from `Texture:SetTexture`.
#[test]
fn a_file_name_gives_a_button_and_a_bar_the_value_of_set_texture() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local button, bar = CreateFrame("CheckButton"), CreateFrame("StatusBar")
        local reference = UIParent:CreateTexture()
        for _, file in ipairs({"Interface\\Buttons\\WHITE8X8", "Interface\\No\\Such\\File", "134400"}) do
            reference:SetTexture(file)
            local expected = reference:GetTexture()
            assert(expected ~= nil, file)
            for _, slot in ipairs({"Normal", "Pushed", "Disabled", "Highlight", "Checked", "DisabledChecked"}) do
                button["Set" .. slot .. "Texture"](button, file)
                local value = button["Get" .. slot .. "Texture"](button):GetTexture()
                assert(value == expected, slot .. " " .. tostring(value))
            end
            assert(bar:SetStatusBarTexture(file) == true)
            local value = bar:GetStatusBarTexture():GetTexture()
            assert(value == expected, "bar " .. tostring(value))
        end
    "#,
        )
        .unwrap();
}

/// Clean-room answer 479, parts 1, 2, 4 and 5.
#[test]
fn a_state_texture_setter_leaves_the_other_slots() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local FILE = "Interface\\Buttons\\WHITE8X8"
        local function check(slot, state, asset, image)
            local button = CreateFrame("Button")
            button:SetNormalTexture(FILE)
            local normal = button:GetNormalTexture()
            local get, set = "Get" .. slot .. "Texture", "Set" .. slot .. "Texture"
            local function expect(normal_shown, shown, message)
                assert(normal:IsShown() == normal_shown, slot .. " normal, " .. message)
                assert(button[get](button):IsShown() == shown, slot .. ", " .. message)
            end
            button:SetButtonState(state)
            button[set](button, asset)
            local texture = button[get](button)
            expect(true, true, "the first texture in the present state")
            assert((texture:GetTexture() ~= nil) == image, slot .. " image")
            button:SetButtonState("NORMAL") expect(true, false, "back to normal")
            button:SetButtonState(state) expect(false, true, "the next change")
            button[set](button, nil)
            assert(button[get](button) == texture and texture:GetTexture() == nil, slot .. " nil")
            expect(false, true, "nil on the filled slot")
            button:SetButtonState("NORMAL") expect(true, false, "normal after nil")
        end
        for slot, state in pairs({Pushed = "PUSHED", Disabled = "DISABLED"}) do
            local object = UIParent:CreateTexture()
            object:SetTexture(FILE)
            object:Hide()
            check(slot, state, FILE, true)
            check(slot, state, object, true)
            check(slot, state, nil, false)
        end

        local button = CreateFrame("Button")
        button:SetNormalTexture(FILE)
        button:SetDisabledTexture(FILE)
        button:SetButtonState("PUSHED")
        button:SetPushedTexture(FILE)
        button:Disable()
        assert(not button:GetPushedTexture():IsShown(), "pushed to disabled")
        assert(button:GetNormalTexture():IsShown() and button:GetDisabledTexture():IsShown())
    "#,
        )
        .unwrap();
}

/// Clean-room answer 479, part 3, 4.4 and 5.3.
#[test]
fn a_checked_texture_setter_updates_both_checked_textures() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local FILE = "Interface\\Buttons\\WHITE8X8"
        for _, case in ipairs({"file", "object", "nil"}) do
            local button = CreateFrame("CheckButton")
            button:SetCheckedTexture(FILE)
            button:SetChecked(true)
            button:Disable()
            local checked = button:GetCheckedTexture()
            assert(checked:IsShown(), case)
            local asset
            if case == "file" then asset = FILE end
            if case == "object" then asset = button:CreateTexture() end
            button:SetDisabledCheckedTexture(asset)
            local disabled = button:GetDisabledCheckedTexture()
            assert(disabled:IsShown() and not checked:IsShown(), case)

            checked:Show()
            button:SetDisabledCheckedTexture(disabled)
            assert(checked:IsShown(), "the present object changes nothing")
            button:SetDisabledCheckedTexture(nil)
            assert(button:GetDisabledCheckedTexture() == disabled, "nil keeps the object")
            assert(disabled:IsShown() and not checked:IsShown(), "nil ends with the update")

            disabled:Hide()
            button:SetCheckedTexture(FILE)
            assert(disabled:IsShown() and not checked:IsShown(), "SetCheckedTexture updates both")
        end
    "#,
        )
        .unwrap();
}

/// Clean-room answer 470, part 4.
#[test]
fn a_highlight_setter_sets_the_blend_mode_and_shows_the_texture() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local FILE = "Interface\\Buttons\\WHITE8X8"
        local button = CreateFrame("Button")
        button:SetHighlightTexture(FILE)
        local texture = button:GetHighlightTexture()
        assert(texture:GetBlendMode() == "ADD" and texture:IsShown())
        texture:SetAlpha(0.5)
        local half = texture:GetAlpha() -- a texture stores its alpha as one byte
        assert(half > 0 and half < 1)

        for method, asset in pairs({SetHighlightTexture = FILE, SetHighlightAtlas = "checkbox-minimal"}) do
            texture:Hide()
            texture:SetDesaturated(true)
            texture:SetDrawLayer("OVERLAY", 3)
            button[method](button, asset, "BLEND")
            assert(button:GetHighlightTexture() == texture and texture:IsShown(), method)
            assert(texture:GetBlendMode() == "BLEND" and texture:GetDrawLayer() == "HIGHLIGHT", method)
            assert(texture:GetAlpha() == half and texture:IsDesaturated(), method)
            button[method](button, asset)
            assert(texture:GetBlendMode() == "ADD", method)
        end

        texture:Hide()
        button:SetHighlightTexture(texture, "MOD")
        assert(texture:GetBlendMode() == "MOD" and not texture:IsShown(), "the present object")

        button:SetHighlightTexture(nil)
        assert(button:GetHighlightTexture() == texture and texture:GetTexture() == nil)
        assert(texture:GetBlendMode() == "MOD" and not texture:IsShown(), "nil")
    "#,
        )
        .unwrap();
}

/// Clean-room answer 470, 1.3.
#[test]
fn a_checked_texture_is_in_the_overlay_layer() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        for _, slot in ipairs({"CheckedTexture", "DisabledCheckedTexture"}) do
            for _, object in ipairs({false, true}) do
                local button = CreateFrame("CheckButton")
                button["Set" .. slot](button, object and button:CreateTexture() or 134400)
                local layer, sublevel = button["Get" .. slot](button):GetDrawLayer()
                assert(layer == "OVERLAY" and sublevel == 0, slot .. ": " .. layer)
            end
        end
    "#,
        )
        .unwrap();
}

/// A key alone does not put a texture in the slot.
#[test]
fn a_child_with_the_key_of_a_slot_enters_it_through_the_setter() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local button = CreateFrame("Button")
        button.HighlightTexture = button:CreateTexture()
        button:SetHighlightTexture(button.HighlightTexture)
        assert(button:GetHighlightTexture() == button.HighlightTexture)
        assert(button.HighlightTexture:GetDrawLayer() == "HIGHLIGHT")
    "#,
        )
        .unwrap();
}

/// Clean-room answer 453, part C: size, points and relative coordinates stay.
#[test]
fn an_atlas_setter_keeps_the_coordinates_of_the_slot_texture() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local function coords(texture)
            return table.concat({texture:GetTexCoord()}, " ")
        end
        local button = CreateFrame("Button")
        button:SetSize(200, 100)
        for _, state in ipairs({"Normal", "Pushed", "Disabled", "Highlight"}) do
            local own = state == "Highlight" and "HIGHLIGHT" or "ARTWORK"
            local texture = button:CreateTexture()
            button["Set" .. state .. "Texture"](button, texture)
            texture:SetTexCoord(0.5, 0, 0.25, 1)
            texture:ClearAllPoints()
            texture:SetPoint("CENTER")
            texture:SetSize(11, 12)
            local kept = coords(texture)
            local function check(atlas, layer, message)
                message = state .. ": " .. message
                assert(button["Get" .. state .. "Texture"](button) == texture, message)
                assert(texture:GetAtlas() == atlas and coords(texture) == kept, message)
                assert(texture:GetDrawLayer() == layer, message)
                assert(texture:GetWidth() == 11 and texture:GetNumPoints() == 1, message)
            end
            local setAtlas = button["Set" .. state .. "Atlas"]
            texture:SetDrawLayer("OVERLAY", 3)
            setAtlas(button, "checkbox-minimal")
            check("checkbox-minimal", own, "a new atlas sets the layer again")
            texture:SetDrawLayer("OVERLAY", 3)
            setAtlas(button, "checkbox-minimal")
            check("checkbox-minimal", state == "Highlight" and own or "OVERLAY", "the same atlas")
            setAtlas(button, "sim-no-such-atlas")
            check("checkbox-minimal", own, "an unknown name")
            button["Set" .. state .. "Texture"](button, "Interface\\Buttons\\WHITE8X8")
            check(nil, own, "a file")
        end
    "#,
        )
        .unwrap();
}

/// Clean-room answer 453, part C3.
#[test]
fn an_atlas_setter_makes_the_texture_of_an_empty_slot() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        for _, atlas in ipairs({"checkbox-minimal", "sim-no-such-atlas"}) do
            local button = CreateFrame("Button")
            button:SetNormalAtlas(atlas)
            local texture = button:GetNormalTexture()
            assert(table.concat({texture:GetTexCoord()}, " ") == "0 0 0 1 1 0 1 1", atlas)
            assert(texture:GetDrawLayer() == "ARTWORK" and texture:GetNumPoints() == 2)
            assert(texture:GetAtlas() == (atlas == "checkbox-minimal" and atlas or nil))
            assert((texture:GetTexture() == nil) == (atlas ~= "checkbox-minimal"))
        end
    "#,
        )
        .unwrap();
}

/// Clean-room answer 449, 7B.5 and 7B.7: an atlas name is an asset, and nil clears the image but
/// keeps the object, or makes an empty one.
#[test]
fn every_button_slot_takes_an_atlas_name_and_nil() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local slots = {
            "NormalTexture", "PushedTexture", "HighlightTexture", "DisabledTexture",
            "CheckedTexture", "DisabledCheckedTexture",
        }
        for _, slot in ipairs(slots) do
            local button = CreateFrame("CheckButton")
            local set, get = button["Set" .. slot], button["Get" .. slot]
            set(button, nil)
            local texture = get(button)
            assert(texture and not texture:GetTexture() and not texture:GetAtlas(), slot)
            for _, asset in ipairs({"checkbox-minimal", "Interface\\Buttons\\WHITE8X8", 134400}) do
                set(button, asset)
                assert(texture:GetTexture(), slot)
                assert(texture:GetAtlas() == (asset == "checkbox-minimal" and asset or nil), slot)
                set(button, nil)
                assert(get(button) == texture, slot)
                assert(not texture:GetTexture() and not texture:GetAtlas(), slot)
            end
        end
    "#,
        )
        .unwrap();
}

/// A file has the tiling, the wrap modes and the file size of its own, not of the image before it.
#[test]
fn a_file_on_a_slot_or_a_thumb_leaves_no_state_of_the_old_image() {
    let env = WowLuaEnv::new().unwrap();
    let addon = tempfile::tempdir().unwrap();
    std::fs::create_dir(addon.path().join("SlotAddon")).unwrap();
    for size in [8, 16] {
        image::RgbaImage::from_pixel(size, size, image::Rgba([255; 4]))
            .save(addon.path().join(format!("SlotAddon/file{size}.tga")))
            .unwrap();
    }
    env.state().borrow_mut().addon_base_paths = vec![addon.path().to_path_buf()];
    env.exec(
        r#"
        FileStepButton, FileStepSlider = CreateFrame("Button"), CreateFrame("Slider")
        FileStepButton:SetNormalTexture(FileStepButton:CreateTexture("FileStepSlot"))
        FileStepSlider:SetThumbTexture(FileStepSlider:CreateTexture("FileStepThumb"))
        CreateFrame("Frame"):CreateTexture("FileStepTexture")
        FileStepBar = CreateFrame("StatusBar")
        FileStepBar:SetStatusBarTexture(FileStepBar:CreateTexture("FileStepFill"))
    "#,
    )
    .unwrap();
    for (name, set) in [
        ("FileStepTexture", "FileStepTexture:SetTexture"),
        ("FileStepSlot", "FileStepButton:SetNormalTexture"),
        ("FileStepThumb", "FileStepSlider:SetThumbTexture"),
        ("FileStepFill", "FileStepBar:SetStatusBarTexture"),
    ] {
        let file = |size: u32| format!(r#"{set}("Interface\\AddOns\\SlotAddon\\file{size}")"#);
        env.exec(&format!(
            r#"{name}:SetAtlas("!minimal-scrollbar-track-middle") {}"#,
            file(8)
        ))
        .unwrap();
        let source = |env: &WowLuaEnv| {
            let state = env.state().borrow();
            let id = state.widgets.get_id_by_name(name).unwrap();
            let texture = state.widgets.get(id).unwrap();
            let tiles = [texture.horiz_tile, texture.vert_tile];
            (tiles, texture.wrap_modes, texture.texture_source_dimensions)
        };
        assert_eq!(
            source(&env),
            ([false; 2], Default::default(), None),
            "{name}"
        );

        env.exec(&format!(
            "{name}:SetTextureSliceMargins(2, 2, 2, 2) {name}:SetHorizTile(true) {}",
            file(16)
        ))
        .unwrap();
        let sliced = ([true, false], Default::default(), Some((16, 16)));
        assert_eq!(source(&env), sliced, "{name}: SetHorizTile stays");

        env.exec(&format!(
            r#"
            {name}:SetAtlas("!minimal-scrollbar-track-middle")
            {name}:SetTexCoord(0, 0.5, 0, 1)
            "#
        ))
        .unwrap();
        let (_, wrap_modes, _) = source(&env);
        assert_ne!(wrap_modes, sliced.1, "{name}: the atlas repeats");
        env.exec(&format!(
            r#"
            {name}:SetColorTexture(1, 0, 0)
            assert({name}:GetAtlas() == nil and select(5, {name}:GetTexCoord()) == 0.5)
            "#
        ))
        .unwrap();
        assert_eq!(source(&env).1, wrap_modes, "{name}: a colour keeps them");
        env.exec(&format!(
            r#"
            {set}("checkbox-minimal")
            assert(select(5, {name}:GetTexCoord()) == 0.5, "the image keeps the coordinates")
            "#
        ))
        .unwrap();
        let state = env.state().borrow();
        let id = state.widgets.get_id_by_name(name).unwrap();
        let color = state.widgets.get(id).unwrap().color_texture;
        assert!(color.is_none(), "{name}: the new image replaces the colour");
    }
}
