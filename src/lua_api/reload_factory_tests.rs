//! Observable contracts for the constant HookScript and attribute dispatch factories.

use super::WowLuaEnv;
use std::rc::Rc;

#[test]
fn reload_drops_font_links_of_the_old_environment() {
    let mut env = WowLuaEnv::new().unwrap();
    env.set_reload_loader(|_, _| Ok(()));
    env.exec("UIParent:CreateFontString():SetFontObject(CreateFont('ReloadLinkFont'))")
        .unwrap();
    let old = linked_font_strings(&env);
    assert!(!old.is_empty());

    env.exec("ReloadUI()").unwrap();
    assert!(env.service_reload(&mut None).unwrap());

    let new = linked_font_strings(&env);
    assert!(old.iter().all(|id| !new.contains(id)), "{old:?} {new:?}");
}

fn linked_font_strings(env: &WowLuaEnv) -> Vec<u64> {
    let state = env.state().borrow();
    state.font_dependents.values().flatten().copied().collect()
}

#[test]
fn reload_factory_hooks_preserve_order_arguments_returns_and_private_upvalues() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local create, luaType = CreateFrame, type
        local log = {}
        local payload = {}
        local function callback(label, expected)
            local count = 0
            return function(self, ...)
                count = count + 1
                assert(self == expected)
                assert(select('#', ...) == 3)
                local object, missing, number = ...
                assert(object == payload and missing == nil and number == 7)
                log[#log + 1] = label .. count
                return label, nil, count
            end
        end
        local first, second = create('Frame'), create('Frame')
        for index, frame in ipairs({first, second}) do
            frame:SetScript('OnEvent', callback(index .. ':base:', frame))
            assert(frame:HookScript('OnEvent', callback(index .. ':hook:', frame)) == true)
            assert(frame:HookScript('OnEvent', callback(index .. ':last:', frame)) == true)
        end
        local firstChain, secondChain = first:GetScript('OnEvent'), second:GetScript('OnEvent')
        assert(firstChain ~= secondChain)
        assert(select('#', firstChain(first, payload, nil, 7)) == 0)
        secondChain(second, payload, nil, 7)
        firstChain(first, payload, nil, 7)
        assert(table.concat(log, ',') ==
            '1:base:1,1:hook:1,1:last:1,2:base:1,2:hook:1,2:last:1,1:base:2,1:hook:2,1:last:2')

        local solo = create('Frame')
        local soloCalls = 0
        local hook = function(self, value)
            assert(self == solo and value == payload)
            soloCalls = soloCalls + 1
            return 'solo', nil, 13
        end
        assert(solo:HookScript('OnEvent', hook) == true)
        assert(solo:GetScript('OnEvent') == hook, 'HookScript without a script installs the hook')
        local function assertHookReturns(...)
            assert(select('#', ...) == 3)
            local name, middle, number = ...
            assert(name == 'solo' and middle == nil and number == 13)
        end
        assertHookReturns(solo:GetScript('OnEvent')(solo, payload))
        assert(soloCalls == 1)
        assert(CreateFrame == create and type == luaType)
        "#,
    )
    .unwrap();
}

#[test]
fn reload_factory_hook_errors_abort_the_chain_but_not_other_event_listeners() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        HookFailureLog = {}
        local bad, good = CreateFrame('Frame'), CreateFrame('Frame')
        bad:RegisterEvent('PLAYER_ENTERING_WORLD')
        good:RegisterEvent('PLAYER_ENTERING_WORLD')
        bad:SetScript('OnEvent', function()
            HookFailureLog[#HookFailureLog + 1] = 'base'
            error('factory old-handler failure')
        end)
        bad:HookScript('OnEvent', function() error('unreachable hook') end)
        good:SetScript('OnEvent', function(self, event)
            assert(self == good and event == 'PLAYER_ENTERING_WORLD')
            HookFailureLog[#HookFailureLog + 1] = 'other-frame'
        end)
        local ok, message = pcall(bad:GetScript('OnEvent'), bad, 'manual')
        assert(not ok and tostring(message):find('factory old-handler failure', 1, true))
        assert(table.concat(HookFailureLog, ',') == 'base')
        HookFailureLog = {}

        local hooked = CreateFrame('Frame')
        hooked:SetScript('OnEvent', function() end)
        hooked:HookScript('OnEvent', function() error('factory hook failure') end)
        local lastHookRan = false
        hooked:HookScript('OnEvent', function() lastHookRan = true end)
        assert(pcall(hooked:GetScript('OnEvent'), hooked), 'a hook error must not propagate')
        assert(lastHookRan, 'outer hook levels must continue after a hook error')
        "#,
    )
    .unwrap();
    env.fire_event("PLAYER_ENTERING_WORLD").unwrap();
    assert!(
        env.eval::<bool>(
            "return #HookFailureLog == 2 and \
             ((HookFailureLog[1] == 'base' and HookFailureLog[2] == 'other-frame') or \
              (HookFailureLog[2] == 'base' and HookFailureLog[1] == 'other-frame'))"
        )
        .unwrap()
    );
    let state = env.state().borrow();
    for message in ["factory hook failure", "factory old-handler failure"] {
        assert!(
            state.lua_errors.iter().any(|error| error.contains(message)),
            "{message} must be reported"
        );
    }
}

#[test]
fn reload_factory_attribute_dispatch_preserves_arguments_returns_and_frame_isolation() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local frames = {CreateFrame('Frame'), CreateFrame('Frame')}
        local log = {}
        for index, frame in ipairs(frames) do
            local count = 0
            local expected = frame
            local function changed(self, ...)
                count = count + 1
                assert(self == expected and select('#', ...) == 2)
                local key, value = ...
                assert(key == 'probe')
                log[#log + 1] = {index, count, value, self:GetAttribute(key)}
                return 'discarded', nil, 41
            end
            frame:SetScript('OnAttributeChanged', changed)
        end
        assert(select('#', frames[1]:SetAttribute('probe', 73)) == 0)
        frames[2]:SetAttribute('probe', 'second')
        frames[1]:SetAttribute('probe', false)
        assert(frames[1]:GetAttribute('probe') == false)
        frames[1]:SetAttribute('probe', nil)
        assert(#log == 4)
        assert(log[1][1] == 1 and log[1][2] == 1 and log[1][3] == 73 and log[1][4] == 73)
        assert(log[2][1] == 2 and log[2][2] == 1 and log[2][3] == 'second')
        assert(log[3][1] == 1 and log[3][2] == 2 and log[3][3] == false and log[3][4] == false)
        assert(log[4][1] == 1 and log[4][2] == 3 and log[4][3] == nil and log[4][4] == nil)
        "#,
    )
    .unwrap();
}

#[test]
fn reload_factory_attribute_errors_are_reported_without_escaping_set_attribute() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        AttributeFactoryErrors = {}
        seterrorhandler(function(message)
            AttributeFactoryErrors[#AttributeFactoryErrors + 1] = tostring(message)
        end)
        local bad, good = CreateFrame('Frame'), CreateFrame('Frame')
        local function fail(self, key, value)
            assert(self == bad and key == 'probe' and value == 19)
            error('factory attribute failure')
        end
        bad:SetScript('OnAttributeChanged', fail)
        local ok = pcall(bad.SetAttribute, bad, 'probe', 19)
        assert(ok and bad:GetAttribute('probe') == 19)
        good:SetScript('OnAttributeChanged', function(self, key, value)
            assert(self == good and key == 'probe' and value == 23)
            self.observed = value
        end)
        good:SetAttribute('probe', 23)
        assert(good.observed == 23)
        assert(#AttributeFactoryErrors == 1)
        for _, message in ipairs(AttributeFactoryErrors) do
            assert(message:find('factory attribute failure', 1, true))
        end
        "#,
    )
    .unwrap();
}

/// In a script, level 2 is the C function that started it and level 3 its Lua caller
/// (clean-room 472).
#[test]
fn a_script_sees_the_c_function_and_then_the_lua_caller() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local seen
        local function look() seen = { getfenv(2), getfenv(3) } end
        local callerEnvironment = setmetatable({}, { __index = _G })
        local function check(call, level3)
            seen = nil
            setfenv(call, callerEnvironment)()
            assert(seen[1] == _G, "level 2")
            assert(seen[2] == level3, "level 3")
        end

        local frame = CreateFrame("Frame")
        frame:SetScript("OnAttributeChanged", look)
        check(function() frame:SetAttribute("probe", 1) end, callerEnvironment)
        check(function() pcall(frame.SetAttribute, frame, "probe", 1) end, _G)

        local slider = CreateFrame("Slider")
        slider:SetMinMaxValues(0, 10)
        slider:SetValue(1)
        slider:SetScript("OnValueChanged", look)
        check(function() slider:SetValue(5) end, callerEnvironment)

        local hidden = CreateFrame("Frame")
        hidden:Hide()
        hidden:SetScript("OnShow", look)
        check(function() hidden:Show() end, callerEnvironment)
        "#,
    )
    .unwrap();
}

#[test]
fn a_script_changes_the_environment_of_its_lua_caller_only() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local frame = CreateFrame("Frame")
        local message
        frame:SetScript("OnAttributeChanged", function()
            local ok
            ok, message = pcall(function() setfenv(4, {}) end)
            assert(not ok)
        end)
        local function caller()
            frame:SetAttribute("probe", 1)
            return marker
        end
        assert(caller() == nil)
        assert(message:find("'setfenv' cannot change environment of given object", 1, true), message)

        frame:SetScript("OnAttributeChanged", function() setfenv(3, { marker = 7 }) end)
        assert(caller() == 7)
        "#,
    )
    .unwrap();
}

const RELOAD_FACTORIES: &str = r#"
    FactoryReloadFrames = {}
    local function record(expected, label)
        local count = 0
        local callback = function(self, ...)
            assert(self == expected)
            count = count + 1
            self.calls[#self.calls + 1] = {label, count, debug.getstacktaint(), select('#', ...)}
        end
        debug.setobjecttaint(callback, 'ReloadFactoryOwner')
        return callback
    end
    for index = 1, 2 do
        local frame = CreateFrame('Frame')
        frame.calls = {}
        frame:RegisterEvent('PLAYER_ENTERING_WORLD')
        frame:SetScript('OnEvent', record(frame, 'base'))
        frame:HookScript('OnEvent', record(frame, 'hook'))
        frame:SetScript('OnAttributeChanged', record(frame, 'attribute'))
        FactoryReloadFrames[index] = frame
    end
"#;

fn exercise_reload_factories(env: &WowLuaEnv) {
    env.fire_event("PLAYER_ENTERING_WORLD").unwrap();
    env.exec(
        r#"
        assert(FactoryReloadFrames[1]:GetScript('OnEvent') ~= FactoryReloadFrames[2]:GetScript('OnEvent'))
        for _, frame in ipairs(FactoryReloadFrames) do
            frame:SetAttribute('probe', 7)
            assert(#frame.calls == 3)
            for index, label in ipairs({'base', 'hook', 'attribute'}) do
                local call = frame.calls[index]
                assert(call[1] == label and call[2] == 1)
                assert(call[3] == 'ReloadFactoryOwner')
                assert(call[4] == (label == 'attribute' and 2 or 1))
            end
        end
        "#,
    )
    .unwrap();
}

#[test]
fn reload_factory_rebuild_retires_old_closures_and_replays_fresh_tainted_handlers() {
    let mut env = WowLuaEnv::new().unwrap();
    env.set_reload_loader(|env, _| env.exec(RELOAD_FACTORIES));
    env.exec(RELOAD_FACTORIES).unwrap();
    exercise_reload_factories(&env);
    let old_lua = Rc::downgrade(&env.lua);
    env.exec(
        "FactoryOldSentinel = {}; C_Timer.After(0, function() FactoryOldTimer = true end); ReloadUI()",
    )
    .unwrap();
    assert!(env.service_reload(&mut None).unwrap());
    assert!(old_lua.upgrade().is_none(), "old Lua VM must be destroyed");
    env.process_timers().unwrap();
    assert!(
        env.eval::<bool>("return FactoryOldSentinel == nil and FactoryOldTimer == nil")
            .unwrap()
    );
    exercise_reload_factories(&env);
}
