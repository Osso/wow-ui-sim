//! Taint boundary for explicitly secure, forbidden-partition XML delegates.
#![cfg(feature = "forbidden-aspects")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn secure_xml_delegate_preserves_callback_and_caller_taint() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local frame = CreateFrame('Frame')
        local child = CreateFrame('Cooldown', nil, frame)
        local private = (__secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable)(frame)
        local privateChild = (__secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable)(child)
        -- R12: secretwrap ignores Lua taint and follows global secret marking.
        local secretMarkingEnabled = issecretvalue(secretwrap(17))
        local observedCallback = false
        local function delegate(self, argument, callback, trailing)
            assert(issecure(), 'native delegate must enter without caller taint')
            assert(self == private and argument == privateChild)
            assert(trailing == nil)
            local wrapped = secretwrap(17)
            assert(issecretvalue(wrapped) == secretMarkingEnabled,
                'native delegate must follow global secret marking state')
            securecallfunction(callback)
            assert(issecure(), 'callback taint must not leak into native delegate')
            return 'native-result', nil, 17
        end
        debug.getregistry().__wow_apply_xml_mixin(frame, {Run=delegate}, 'public', 'forbidden', true)
        debug.getregistry().__wow_apply_xml_mixin(frame, {Ordinary=delegate}, 'public', 'forbidden', false)
        local function callback()
            assert(not issecure(), 'addon callback must keep its closure taint')
            assert(debug.getstacktaint() == 'DelegateProbe')
            observedCallback = true
        end
        debug.setobjecttaint(callback, 'DelegateProbe')
        local function caller()
            assert(not issecure())
            local first, middle, last = frame:Run(child, callback, nil)
            assert(first == 'native-result' and middle == nil and last == 17)
            assert(observedCallback)
            assert(not issecure() and debug.getstacktaint() == 'DelegateProbe',
                'native delegate must restore caller taint')
            local allowed, wrapped = pcall(secretwrap, 17)
            assert(allowed, 'tainted secretwrap must succeed (R12)')
            assert(issecretvalue(wrapped) == secretMarkingEnabled,
                'tainted secretwrap must follow global secret marking state')
            local ordinary, err = pcall(frame.Ordinary, frame, child, callback, nil)
            assert(not ordinary, 'receiver-only delegate must not gain a secure boundary')
            assert(tostring(err):find('native delegate must enter without caller taint', 1, true),
                'receiver-only delegate must fail at the issecure entry assert')
        end
        debug.setobjecttaint(caller, 'DelegateProbe')
        assert(securecall(pcall, caller))
        assert(issecure())
        "#,
    )
    .expect("explicit secure XML delegates isolate caller taint without sanitizing callbacks");
}

#[test]
fn secure_xml_delegate_restores_caller_after_error() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local frame = CreateFrame('Frame')
        debug.getregistry().__wow_apply_xml_mixin(frame, {Fail=function()
            assert(issecure())
            error('delegate failure')
        end}, 'public', 'forbidden', true)
        local function caller()
            local ok, err = pcall(frame.Fail, frame)
            assert(not ok and tostring(err):find('delegate failure', 1, true))
            assert(not issecure() and debug.getstacktaint() == 'DelegateErrorProbe')
        end
        debug.setobjecttaint(caller, 'DelegateErrorProbe')
        assert(securecall(pcall, caller))
        assert(issecure())
        "#,
    )
    .expect("secure delegate errors propagate without losing caller taint");
}
