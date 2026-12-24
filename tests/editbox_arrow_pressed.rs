use wow_ui_sim::loader::{LoadTiming, create_frame_from_xml};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::xml::{XmlElement, parse_xml_file};

fn focused_editbox() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        arrowBox = CreateFrame("EditBox", "ArrowInputBox", UIParent)
        arrowBox:SetText("abcd")
        arrowBox:SetCursorPosition(2)
        arrowBox:SetFocus()
        arrowCalls = {}
        "#,
    )
    .unwrap();
    env
}

// 12340 reconstructed source authority, independently checked by laptop;
// these are simulator assertions, not a native-run receipt.
fn wrath_arrow_script_is_unknown() {
    let env = focused_editbox();
    env.exec(
        r#"
        assert(select('#', arrowBox:HasScript('OnArrowPressed')) == 1)
        assert(arrowBox:HasScript('OnArrowPressed') == nil)
        assert(not pcall(arrowBox.GetScript, arrowBox, 'OnArrowPressed'))
        assert(not pcall(arrowBox.SetScript, arrowBox, 'OnArrowPressed', function() end))
        assert(not pcall(arrowBox.SetScript, arrowBox, 'OnArrowPressed', nil))
    "#,
    )
    .unwrap();
}

fn wrath_arrows_move_caret_and_lines() {
    let env = focused_editbox();
    for (key, cursor) in [("LEFT", 1), ("RIGHT", 2)] {
        env.send_key_press(key, None).unwrap();
        assert_eq!(
            env.eval::<i32>("return arrowBox:GetCursorPosition()")
                .unwrap(),
            cursor
        );
    }
    env.exec("arrowBox:SetMultiLine(true); arrowBox:SetText('aaaa\\naaaa\\naaaa'); arrowBox:SetCursorPosition(7)").unwrap();
    for (key, cursor) in [("UP", 2), ("DOWN", 7), ("DOWN", 12)] {
        env.send_key_press(key, None).unwrap();
        assert_eq!(
            env.eval::<i32>("return arrowBox:GetCursorPosition()")
                .unwrap(),
            cursor
        );
    }
    env.exec("assert(arrowBox:GetText() == 'aaaa\\naaaa\\naaaa')")
        .unwrap();
}

fn wrath_arrow_alt_mode_controls_engine_motion() {
    let env = focused_editbox();
    env.exec("arrowBox:SetAltArrowKeyMode(true)").unwrap();
    env.send_key_press("LEFT", None).unwrap();
    env.exec("assert(arrowBox:GetCursorPosition() == 2)")
        .unwrap();
    env.send_key_press("ALT-LEFT", None).unwrap();
    env.exec("assert(arrowBox:GetCursorPosition() == 1); A_Admin.SetAltKeyDown(true)")
        .unwrap();
    env.send_key_press("RIGHT", None).unwrap();
    env.exec("A_Admin.SetAltKeyDown(false); assert(arrowBox:GetCursorPosition() == 2); arrowBox:SetAltArrowKeyMode(false)").unwrap();
    env.send_key_press("LEFT", None).unwrap();
    env.exec("assert(arrowBox:GetCursorPosition() == 1)")
        .unwrap();
}

#[test]
fn wrath_xml_ignore_arrows_aliases_alt_mode_before_onload() {
    if wow_ui_sim::client_profile::ACTIVE != wow_ui_sim::client_profile::ClientProfile::Wrath {
        return;
    }
    let env = WowLuaEnv::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("Arrow.xml"),
        r#"<Ui>
        <EditBox name="WrathArrowTemplate" virtual="true" ignoreArrows="true">
            <Scripts><OnLoad>self.altAtLoad=self:GetAltArrowKeyMode()</OnLoad></Scripts>
        </EditBox>
        <EditBox name="WrathArrowEnabled" inherits="WrathArrowTemplate"/>
        <EditBox name="WrathArrowDisabled" inherits="WrathArrowTemplate" ignoreArrows="false"/>
    </Ui>"#,
    )
    .unwrap();
    let toc = dir.path().join("Arrow.toc");
    std::fs::write(&toc, "## Title: Wrath arrow mode\nArrow.xml\n").unwrap();
    let loaded = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    assert!(loaded.warnings.is_empty(), "SETUP: {:?}", loaded.warnings);
    env.exec(
        r#"
        assert(WrathArrowEnabled:GetAltArrowKeyMode() and WrathArrowEnabled.altAtLoad)
        assert(not WrathArrowDisabled:GetAltArrowKeyMode() and not WrathArrowDisabled.altAtLoad)
        WrathArrowEnabled:SetText('abcd'); WrathArrowEnabled:SetCursorPosition(2)
        WrathArrowEnabled:SetFocus()
    "#,
    )
    .unwrap();
    env.send_key_press("LEFT", None).unwrap();
    env.exec("assert(WrathArrowEnabled:GetCursorPosition()==2)")
        .unwrap();
    env.send_key_press("ALT-LEFT", None).unwrap();
    env.exec("assert(WrathArrowEnabled:GetCursorPosition()==1)")
        .unwrap();
}

#[test]
fn editbox_arrow_pressed_accepts_set_hook_get_has_and_clearing() {
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Wrath {
        return wrath_arrow_script_is_unknown();
    }
    let env = focused_editbox();
    env.exec(
        r#"
        assert(arrowBox:HasScript("OnArrowPressed"))
        assert(arrowBox:GetScript("OnArrowPressed") == nil)
        local handler = function(self, key)
            assert(self == arrowBox)
            table.insert(arrowCalls, "set:" .. key)
        end
        arrowBox:SetScript("OnArrowPressed", handler)
        assert(arrowBox:GetScript("OnArrowPressed") == handler)
        -- EllesmereUI's deferred options initialization uses this HookScript pattern.
        C_Timer.After(0, function()
            arrowBox:HookScript("OnArrowPressed", function(self, key)
                assert(self == arrowBox)
                table.insert(arrowCalls, "hook:" .. key)
            end)
        end)
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.send_key_press("UP", None).unwrap();
    assert_eq!(
        env.eval::<String>("return table.concat(arrowCalls, ',')")
            .unwrap(),
        "set:UP,hook:UP"
    );
    env.exec("arrowBox:SetScript('OnArrowPressed', nil); assert(arrowBox:GetScript('OnArrowPressed') == nil)").unwrap();
    assert!(
        !env.eval::<bool>("return CreateFrame('Frame'):HasScript('OnArrowPressed')")
            .unwrap()
    );
}

#[test]
fn editbox_arrow_pressed_dispatches_four_keys_and_preserves_cursor_editing() {
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Wrath {
        return wrath_arrows_move_caret_and_lines();
    }
    let env = focused_editbox();
    env.exec(
        r#"
        assert(arrowBox:GetAltArrowKeyMode() == false)
        arrowBox:SetScript("OnArrowPressed", function(self, key, ...)
            assert(self == arrowBox and select('#', ...) == 0)
            table.insert(arrowCalls, key)
        end)
        "#,
    )
    .unwrap();
    for (key, cursor) in [("LEFT", 1), ("RIGHT", 2), ("UP", 2), ("DOWN", 2)] {
        env.send_key_press(key, None).unwrap();
        assert_eq!(
            env.eval::<i32>("return arrowBox:GetCursorPosition()")
                .unwrap(),
            cursor
        );
    }
    env.send_key_press("HOME", None).unwrap();
    env.send_key_press("END", None).unwrap();
    assert_eq!(
        env.eval::<String>("return table.concat(arrowCalls, ',')")
            .unwrap(),
        "LEFT,RIGHT,UP,DOWN"
    );
    assert_eq!(
        env.eval::<String>("return arrowBox:GetText()").unwrap(),
        "abcd"
    );
}

#[test]
fn editbox_arrow_pressed_alt_mode_requires_alt_and_releases_plain_arrows_to_bindings() {
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Wrath {
        return wrath_arrow_alt_mode_controls_engine_motion();
    }
    let env = focused_editbox();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="TOGGLEBACKPACK">ToggleBackpack()</Binding>"#,
    );
    env.exec(
        r#"
        arrowBox:SetAltArrowKeyMode(true)
        arrowBox:SetScript("OnArrowPressed", function(_, key)
            table.insert(arrowCalls, key)
        end)
        bindingCalls = 0
        SetBinding("LEFT", "TOGGLEBACKPACK")
        function ToggleBackpack() bindingCalls = bindingCalls + 1 end
        "#,
    )
    .unwrap();
    env.send_key_press("LEFT", None).unwrap();
    assert_eq!(
        env.eval::<(i32, i32, i32)>(
            "return #arrowCalls, arrowBox:GetCursorPosition(), bindingCalls"
        )
        .unwrap(),
        (0, 2, 1)
    );
    env.send_key_press("ALT-LEFT", None).unwrap();
    assert_eq!(
        env.eval::<(String, i32)>("return arrowCalls[1], arrowBox:GetCursorPosition()")
            .unwrap(),
        ("LEFT".into(), 1)
    );
    env.exec("A_Admin.SetAltKeyDown(true)").unwrap();
    env.send_key_press("RIGHT", None).unwrap();
    env.exec("A_Admin.SetAltKeyDown(false); arrowBox:SetAltArrowKeyMode(false)")
        .unwrap();
    env.send_key_press("LEFT", None).unwrap();
    assert_eq!(
        env.eval::<String>("return table.concat(arrowCalls, ',')")
            .unwrap(),
        "LEFT,RIGHT,LEFT"
    );
    env.exec("arrowBox:ClearFocus()").unwrap();
    env.send_key_press("DOWN", None).unwrap();
    assert_eq!(env.eval::<i32>("return #arrowCalls").unwrap(), 3);
}

// Audited all seven shipped caches on 2026-10-18. Wrath has neither
// AutoCompleteEditBox_OnArrowPressed nor its XML binding.
fn has_original_arrow_consumer() -> bool {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
            | ClientProfile::WowForever
    )
}

fn load_original_arrow_lua(env: &WowLuaEnv, root: &std::path::Path) {
    for path in [
        "Blizzard_SharedXMLBase/Compat.lua",
        "Blizzard_AutoComplete/AutoComplete.lua",
    ] {
        let lua = std::fs::read_to_string(root.join(path)).unwrap();
        env.exec(&lua).unwrap();
    }
}

fn load_original_arrow_template(env: &WowLuaEnv) {
    let root = wow_ui_sim::paths::default_blizzard_ui_addons_path().unwrap();
    load_original_arrow_lua(env, &root);
    let ui = parse_xml_file(&root.join("Blizzard_AutoComplete/AutoComplete.xml")).unwrap();
    let template = ui
        .elements
        .iter()
        .find_map(|element| match element {
            XmlElement::EditBox(frame)
                if frame.name.as_deref() == Some("AutoCompleteEditBoxTemplate") =>
            {
                Some(frame)
            }
            _ => None,
        })
        .expect("original Blizzard EditBox template");
    create_frame_from_xml(
        &env.loader_env(),
        template,
        "EditBox",
        None,
        None,
        None,
        &mut LoadTiming::default(),
    )
    .unwrap();
}

const ORIGINAL_ARROW_SETUP: &str = r#"
        arrowBox = CreateFrame("EditBox", "OriginalArrowConsumer", UIParent, "AutoCompleteEditBoxTemplate")
        assert(arrowBox:GetScript("OnArrowPressed") == AutoCompleteEditBox_OnArrowPressed)
        -- R88h259: creation queues a programmatic OnTextChanged. The original
        -- AutoComplete.lua:367-377 hides attached results for blank text.
        -- Supply a query before presenting its three results.
        arrowBox:SetText("Ma")
        AutoCompleteBox = CreateFrame("Frame", nil, UIParent)
        AutoCompleteBox.parent = arrowBox
        AutoCompleteBox.numResults = 3
        for i = 1, AUTOCOMPLETE_MAX_BUTTONS do
            _G["AutoCompleteButton" .. i] = CreateFrame("Button", nil, AutoCompleteBox)
        end
        AutoComplete_SetSelectedIndex(AutoCompleteBox, 1)
        AutoCompleteBox:Show()
        arrowBox:SetFocus()
"#;

#[test]
fn editbox_arrow_pressed_original_blizzard_xml_and_autocomplete_consumer() {
    if !has_original_arrow_consumer() {
        return;
    }
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_color_globals(&env);
    load_original_arrow_template(&env);
    env.exec(ORIGINAL_ARROW_SETUP).unwrap();
    env.exec("assert(AutoCompleteBox:IsShown())").unwrap();
    for (key, selected) in [("DOWN", 2), ("UP", 1), ("UP", 3)] {
        env.send_key_press(key, None).unwrap();
        assert_eq!(
            env.eval::<i32>("return AutoComplete_GetSelectedIndex(AutoCompleteBox)")
                .unwrap(),
            selected
        );
    }
    env.exec("arrowBox:SetText('')").unwrap();
    env.exec("assert(not AutoCompleteBox:IsShown())").unwrap();
}
