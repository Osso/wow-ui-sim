//! Frames use the callback functions of their own XML mixin.

use wow_ui_sim::lua_api::WowLuaEnv;

fn assert_no_lua_errors(env: &WowLuaEnv) {
    let state = env.state().borrow();
    assert!(state.lua_errors.is_empty(), "{:?}", state.lua_errors);
}

post_wrath_ui_fixture! {
#[test]
fn runtime_template_child_event_frame_runs_its_intrinsic() {
    let env = super::env_with_shared_xml();
    env.exec(
        r#"
        local box = CreateFrame('Frame', nil, UIParent, 'WowScrollBoxList')
        local target = box:GetScrollTarget()
        assert(target.intrinsic == 'EventFrame', tostring(target.intrinsic))
        assert(type(target.OnLoad_Intrinsic) == 'function', 'mixin missing')
        assert(type(target.callbackTables) == 'table', 'intrinsic OnLoad did not run')

        local calls, owner = {}, {}
        for _, event in ipairs({'OnHide', 'OnShow'}) do
            target:RegisterCallback(event, function(self)
                assert(self == owner)
                calls[#calls + 1] = event
            end, owner)
        end
        target:Hide()
        target:Show()
        target:UnregisterCallback('OnHide', owner)
        target:Hide()
        assert(table.concat(calls, ',') == 'OnHide,OnShow', table.concat(calls, ','))
    "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}
}

post_wrath_ui_fixture! {
#[test]
fn xml_mixin_callback_registry_passes_registered_arguments() {
    let env = super::env_with_shared_xml();
    env.exec(
        r#"
        local box = CreateFrame('Frame', nil, UIParent, 'WowScrollBoxList')
        local event = ScrollBoxListMixin.Event.OnScroll
        local owner, received = {}, nil
        local returned = box:RegisterCallback(event, function(...) received = {...} end, owner, 'extra')
        assert(returned == owner)
        box:TriggerEvent(event, 0.25)
        assert(received[1] == owner and received[2] == 'extra' and received[3] == 0.25)

        local ok, message = pcall(box.TriggerEvent, box, 'NotAnEvent')
        assert(not ok and message:find("doesn't exist", 1, true), tostring(message))
    "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}
}

/// The shape of Blizzard's UIExpandingButtonMixin: one function, no event name.
const OWN_CALLBACK_XML: &str = r#"
<Ui>
    <Script>
        OwnCallbackMixin = {}
        function OwnCallbackMixin:RegisterCallback(callback) self.callback = callback end
    </Script>
    <Button name="OwnCallbackTemplate" mixin="OwnCallbackMixin" virtual="true"/>
    <Button name="OwnCallbackXmlButton" inherits="OwnCallbackTemplate"/>
</Ui>
"#;

#[test]
fn xml_mixin_register_callback_replaces_the_frame_method() {
    let env = super::script_bindings::synthetic_bindings_env(OWN_CALLBACK_XML);
    env.exec(
        r#"
        local runtime = CreateFrame('Button', nil, UIParent, 'OwnCallbackTemplate')
        for _, button in ipairs({OwnCallbackXmlButton, runtime}) do
            local callback = function() end
            button:RegisterCallback(callback)
            assert(button.callback == callback)
        end
    "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}
