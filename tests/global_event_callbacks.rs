#![cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const EVENT: &str = "CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX";
const UNIT_EVENT: &str = "MINIMAP_PING";

fn fire_unit_from_rust(env: &WowLuaEnv, unit: &str) {
    env.fire_event_with_args(
        UNIT_EVENT,
        &[
            env.lua_string(unit),
            rilua::Val::Num(17.0),
            rilua::Val::Bool(false),
        ],
    )
    .expect("fire unit event from Rust");
}

fn fire_unit_from_lua(env: &WowLuaEnv, unit: &str) {
    env.exec(&format!(
        "A_Admin.FireEvent('{UNIT_EVENT}', '{unit}', 17, false)"
    ))
    .expect("fire unit event from Lua");
}

fn unit_helper_env() -> WowLuaEnv {
    let env = event_helper_env();
    env.exec(
        r#"
        playerCalls, targetCalls = 0, 0
        local function checkPayload(expected, ...)
            assert(select('#', ...) == 3, 'wrapper must strip only nil owner')
            local unit, amount, flag = ...
            assert(unit == expected and amount == 17 and flag == false,
                'unit payload must remain unchanged')
        end
        playerHandle = Event.RegisterUnitCallback('MINIMAP_PING', function(...)
            checkPayload('player', ...)
            playerCalls = playerCalls + 1
        end, 'player')
        targetHandle = Event.RegisterUnitCallback('MINIMAP_PING', function(...)
            checkPayload('target', ...)
            targetCalls = targetCalls + 1
        end, 'target')
        "#,
    )
    .expect("register actual Event.lua unit callbacks");
    env
}

fn assert_unit_lifecycle(fire: fn(&WowLuaEnv, &str)) {
    let env = unit_helper_env();
    // Exact first-payload token matching is simulator policy, not alias evidence.
    fire(&env, "player");
    env.exec("assert(playerCalls == 1 and targetCalls == 0)")
        .unwrap();
    fire(&env, "target");
    env.exec("assert(playerCalls == 1 and targetCalls == 1)")
        .unwrap();
    fire(&env, "player");
    env.exec("assert(playerCalls == 2 and targetCalls == 1); playerHandle:Unregister()")
        .unwrap();
    fire(&env, "player");
    fire(&env, "target");
    env.exec("assert(playerCalls == 2 and targetCalls == 2); targetHandle:Unregister()")
        .unwrap();
    fire(&env, "target");
    env.exec("assert(targetCalls == 2)").unwrap();
}

#[test]
fn unit_event_callback_actual_wrapper_rust_lifecycle() {
    assert_unit_lifecycle(fire_unit_from_rust);
}

#[test]
fn unit_event_callback_actual_wrapper_lua_lifecycle() {
    assert_unit_lifecycle(fire_unit_from_lua);
}

const UNIT_CONTAINER_SETUP: &str = r#"
        playerCalls, targetCalls = 0, 0
        container = C_FunctionContainers.CreateCallback(function(...)
            assert(select('#', ...) == 4, 'direct callback retains nil owner')
            local owner, unit, amount, flag = ...
            assert(owner == nil and amount == 17 and flag == false)
            if unit == 'player' then playerCalls = playerCalls + 1
            elseif unit == 'target' then targetCalls = targetCalls + 1
            else error('unexpected unit') end
        end)
        assert(select('#', RegisterUnitEventCallback('MINIMAP_PING', container, 'player')) == 1)
        assert(select('#', RegisterUnitEventCallback('MINIMAP_PING', container, 'target')) == 1)
        "#;
const UNIT_CONTAINER_REMOVE: &str = r#"
        assert(playerCalls == 1 and targetCalls == 1)
        local other = C_FunctionContainers.CreateCallback(function() end)
        UnregisterUnitEventCallback('MINIMAP_PING', other, 'player')
        assert(select('#', UnregisterUnitEventCallback('MINIMAP_PING', container, 'player')) == 1)
        "#;

#[test]
fn unit_event_callback_container_unit_removal_and_return_arities() {
    let env = event_helper_env();
    env.exec(UNIT_CONTAINER_SETUP).unwrap();
    fire_unit_from_rust(&env, "player");
    fire_unit_from_lua(&env, "target");
    env.exec(UNIT_CONTAINER_REMOVE).unwrap();
    fire_unit_from_lua(&env, "player");
    fire_unit_from_rust(&env, "target");
    env.exec("assert(playerCalls == 1 and targetCalls == 2)")
        .unwrap();
}

#[test]
fn unit_event_callback_environments_are_isolated() {
    let first = unit_helper_env();
    let second = unit_helper_env();
    fire_unit_from_rust(&first, "player");
    first
        .exec("assert(playerCalls == 1 and targetCalls == 0)")
        .unwrap();
    second
        .exec("assert(playerCalls == 0 and targetCalls == 0)")
        .unwrap();
    fire_unit_from_lua(&second, "target");
    first
        .exec("playerHandle:Unregister(); assert(targetCalls == 0)")
        .unwrap();
    fire_unit_from_lua(&first, "player");
    fire_unit_from_rust(&second, "player");
    first
        .exec("assert(playerCalls == 1 and targetCalls == 0)")
        .unwrap();
    second
        .exec("assert(playerCalls == 1 and targetCalls == 1)")
        .unwrap();
}

fn registered_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create callback environment");
    env.exec(
        r#"
        calls = 0
        -- Only a container can be unregistered again (clean-room 411).
        callback = C_FunctionContainers.CreateCallback(function(...)
            calls = calls + 1
            receivedCount = select('#', ...)
            receivedOwner, receivedIndex, receivedLabel, receivedFlag = ...
        end)
        RegisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', callback)
        "#,
    )
    .expect("register global callback");
    env
}

fn fire_from_rust(env: &WowLuaEnv) {
    env.fire_event_with_args(
        EVENT,
        &[
            rilua::Val::Num(3.0),
            env.lua_string("raid"),
            rilua::Val::Bool(false),
        ],
    )
    .expect("fire callback event from Rust");
}

fn fire_from_lua(env: &WowLuaEnv) {
    env.exec("A_Admin.FireEvent('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', 3, 'raid', false)")
        .expect("fire callback event from Lua");
}

fn assert_lifecycle(fire: fn(&WowLuaEnv)) {
    let env = registered_env();
    fire(&env);
    env.exec(
        r#"
        assert(calls == 1, 'registered callback must run once')
        assert(receivedCount == 4, 'nil owner plus exact payload arity')
        assert(receivedOwner == nil, 'global callback owner must be nil')
        assert(receivedIndex == 3 and receivedLabel == 'raid' and receivedFlag == false,
            'callback must receive unchanged payload')
        UnregisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', function() end)
        "#,
    )
    .expect("check payload and remove different callback identity");
    fire(&env);
    env.exec(
        r#"
        assert(calls == 2, 'removing another identity must preserve callback')
        UnregisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', callback)
        "#,
    )
    .expect("remove exact registered callback");
    fire(&env);
    assert_eq!(env.eval::<i64>("return calls").unwrap(), 2);
}

#[test]
fn global_event_callback_rust_dispatch_lifecycle() {
    assert_lifecycle(fire_from_rust);
}

#[test]
fn global_event_callback_lua_dispatch_lifecycle() {
    assert_lifecycle(fire_from_lua);
}

fn event_helper_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create Event.lua environment");
    let path = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("synced Blizzard cache")
        .join("Blizzard_SharedXMLBase/Event.lua");
    let source = std::fs::read_to_string(&path).expect("read actual pinned Event.lua");
    env.exec(&source).expect("load actual pinned Event.lua");
    env
}

fn assert_event_helper_lifecycle(fire: fn(&WowLuaEnv)) {
    let env = event_helper_env();
    env.exec(
        r#"
        calls = 0
        handle = Event.RegisterCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', function(...)
            calls = calls + 1
            assert(select('#', ...) == 3, 'Event.lua strips exactly the nil owner')
            local index, label, flag = ...
            assert(index == 3 and label == 'raid' and flag == false)
            collectgarbage('collect')
        end)
        assert(calls == 0, 'validation must not execute callback')
        collectgarbage('collect')
        "#,
    )
    .expect("register through actual Event.lua");
    fire(&env);
    assert_eq!(env.eval::<i64>("return calls").unwrap(), 1);
    env.exec("handle:Unregister(); handle = nil; collectgarbage('collect')")
        .unwrap();
    fire(&env);
    assert_eq!(env.eval::<i64>("return calls").unwrap(), 1);
}

#[test]
fn global_event_callback_event_lua_rust_lifecycle() {
    assert_event_helper_lifecycle(fire_from_rust);
}

#[test]
fn global_event_callback_event_lua_synchronous_lifecycle() {
    assert_event_helper_lifecycle(fire_from_lua);
}

const CONTAINER_EVENT_SETUP: &str = r#"
        calls = 0
        local function callback(...)
            calls = calls + 1
            assert(select('#', ...) == 4)
            local owner, index, label, flag = ...
            assert(owner == nil and index == 3 and label == 'raid' and flag == false)
            collectgarbage('collect')
        end
        container = C_FunctionContainers.CreateCallback(callback)
        other = C_FunctionContainers.CreateCallback(callback)
        RegisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', container)
        UnregisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', other)
        assert(calls == 0, 'validation must not invoke a container')
        collectgarbage('collect')
        "#;

const CONTAINER_EVENT_REMOVE: &str = r#"
        assert(calls == 1, 'cancelled container must not deliver')
        UnregisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', container)
        RegisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', other)
        UnregisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', other)
        "#;

const CONTAINER_EVENT_REREGISTER: &str = r#"
        assert(calls == 1, 'removal of an uncancelled container must suppress delivery')
        RegisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', other)
        container, other = nil, nil
        collectgarbage('collect')
        "#;

#[test]
fn global_event_callback_container_identity_cancellation_and_roots() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(CONTAINER_EVENT_SETUP).unwrap();
    fire_from_rust(&env);
    env.exec("assert(calls == 1); container:Cancel()").unwrap();
    fire_from_lua(&env);
    env.exec(CONTAINER_EVENT_REMOVE).unwrap();
    fire_from_rust(&env);
    env.exec(CONTAINER_EVENT_REREGISTER).unwrap();
    fire_from_lua(&env);
    assert_eq!(env.eval::<i64>("return calls").unwrap(), 2);
}

#[test]
fn global_event_callback_rejects_unbranded_userdata_without_invoking() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local reads = 0
        local fake = newproxy(true)
        getmetatable(fake).__index = function()
            reads = reads + 1
            return function() error('must not execute') end
        end
        assert(not pcall(RegisterEventCallback, 'CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', fake))
        assert(not pcall(UnregisterEventCallback, 'CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', fake))
        assert(reads == 0, 'validation must not duck-type userdata')
        "#,
    )
    .unwrap();
}

#[test]
fn global_event_callback_return_arities() {
    let env = WowLuaEnv::new().expect("create callback environment");
    env.exec(
        r#"
        local callback = function() end
        local function checkRegistration(...)
            assert(select('#', ...) == 1, 'register must return exactly one value')
            assert(type((...)) == 'boolean', 'register must return a boolean')
        end
        checkRegistration(RegisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', callback))
        assert(UnregisterEventCallback(
            'CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', callback) == true,
            'unregister success must return true')
        assert(UnregisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', callback) == true,
            'true also when nothing matches (wowless)')
        "#,
    )
    .expect("global callback return contract");
}

#[test]
fn unrestricted_callback_gate_registers_and_delivers() {
    let env = WowLuaEnv::new().expect("create callback environment");
    env.exec(
        r#"
        A_Admin.SetInCombat(false)
        for _, name in ipairs({
            'addonCombatRestrictionsForced', 'addonEncounterRestrictionsForced',
            'addonChallengeModeRestrictionsForced', 'addonPvPMatchRestrictionsForced',
            'addonMapRestrictionsForced', 'addonChatRestrictionsForced',
        }) do SetCVar(name, '0') end
        assert(not C_RestrictedActions.IsAddOnRestrictionActive(0))
        local pings, logs = 0, 0
        assert(RegisterEventCallback('MINIMAP_PING', function()
            pings = pings + 1
        end) == true)
        assert(RegisterEventCallback('COMBAT_LOG_EVENT_UNFILTERED', function()
            logs = logs + 1
        end) == true)
        A_Admin.FireEvent('MINIMAP_PING', 'player', 0.2, 0.4)
        A_Admin.FireEvent('COMBAT_LOG_EVENT_UNFILTERED', 'player')
        assert(pings == 1 and logs == 1, 'unrestricted registrations must deliver')
        "#,
    )
    .expect("unrestricted callback registrations succeed and deliver");
}

#[test]
fn global_event_callback_unknown_and_bad_arg_errors() {
    let env = WowLuaEnv::new().expect("create callback environment");
    env.exec(
        r#"
        local callback = function() end
        local function check(suffix)
            local function expectError(expected, fn, ...)
                local ok, message = pcall(fn, ...)
                assert(not ok, 'expected error: ' .. expected)
                assert(message == expected .. suffix, 'got: ' .. tostring(message))
            end
            expectError('RegisterEventCallback Attempt to register unknown event "NOPE_XYZ"',
                RegisterEventCallback, 'NOPE_XYZ', callback)
            expectError('RegisterUnitEventCallback Attempt to register unknown event "NOPE_XYZ"',
                RegisterUnitEventCallback, 'NOPE_XYZ', callback, 'player')
            expectError('UnregisterEventCallback Attempt to register unknown event "NOPE_XYZ"',
                UnregisterEventCallback, 'NOPE_XYZ', callback)
            expectError('UnregisterUnitEventCallback Attempt to unregister unknown event "NOPE_XYZ"',
                UnregisterUnitEventCallback, 'NOPE_XYZ', callback, 'player')
        end
        check('\nNo Lua Taint')
        local function fromAddon() check('\nLua Taint: CallbackProbe') end
        debug.setobjecttaint(fromAddon, 'CallbackProbe')
        fromAddon()
        assert(pcall(UnregisterEventCallback, {}, callback) == false,
            'unregister arg1 must be string or number')
        "#,
    )
    .expect("native unknown-event error texts");
}

#[test]
fn global_event_callback_duplicate_registration_returns_true() {
    let env = WowLuaEnv::new().expect("create callback environment");
    env.exec(
        r#"
        local callback = function() end
        assert(RegisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', callback) == true)
        assert(select('#', RegisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', callback)) == 1)
        assert(RegisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', callback) == true)
        "#,
    )
    .expect("clean-room 411: each registration of a function is a new entry");
}

#[test]
fn global_event_callback_eligibility_rejects_nonmembers() {
    let env = WowLuaEnv::new().expect("create callback environment");
    env.exec(
        r#"
        local callback = function() end
        local function expectError(expected, fn, ...)
            local ok, message = pcall(fn, ...)
            assert(not ok and message == expected, 'got: ' .. tostring(message))
        end
        expectError('RegisterEventCallback Attempt to register unknown event "PLAYER_ENTERING_WORLD"\nNo Lua Taint',
            RegisterEventCallback, 'PLAYER_ENTERING_WORLD', callback)
        expectError('RegisterEventCallback Attempt to register unknown event "UNIT_HEALTH"\nNo Lua Taint',
            RegisterEventCallback, 'UNIT_HEALTH', callback)
        expectError('UnregisterEventCallback Attempt to register unknown event "PLAYER_ENTERING_WORLD"\nNo Lua Taint',
            UnregisterEventCallback, 'PLAYER_ENTERING_WORLD', callback)
        expectError('RegisterUnitEventCallback Attempt to register unknown event "UNIT_HEALTH"\nNo Lua Taint',
            RegisterUnitEventCallback, 'UNIT_HEALTH', callback, 'player')
        expectError('RegisterUnitEventCallback Attempt to register unknown event "UNIT_SPELLCAST_SUCCEEDED"\nNo Lua Taint',
            RegisterUnitEventCallback, 'UNIT_SPELLCAST_SUCCEEDED', callback, 'party1')
        expectError('UnregisterUnitEventCallback Attempt to unregister unknown event "UNIT_HEALTH"\nNo Lua Taint',
            UnregisterUnitEventCallback, 'UNIT_HEALTH', callback, 'player')
        local frame = CreateFrame('Frame')
        expectError('Frame:RegisterEventCallback(): Attempt to register unknown event "UNIT_HEALTH"',
            frame.RegisterEventCallback, frame, 'UNIT_HEALTH', callback)
        expectError('Frame:RegisterUnitEventCallback(): Attempt to register unknown event "UNIT_HEALTH"',
            frame.RegisterUnitEventCallback, frame, 'UNIT_HEALTH', callback, 'player')
        "#,
    )
    .expect("only the 11 callback events; unit form only MINIMAP_PING");
}

#[test]
fn global_event_callback_accepts_lowercase_member_via_uppercase_folding() {
    let env = WowLuaEnv::new().expect("create callback environment");
    env.exec(
        r#"
        local callback = function() end
        assert(RegisterEventCallback('minimap_ping', callback) == true)
        assert(UnregisterEventCallback('minimap_ping', callback) == true)
        assert(RegisterUnitEventCallback('minimap_ping', callback, 'player') == true)
        assert(UnregisterUnitEventCallback('minimap_ping', callback, 'player') == true)
        "#,
    )
    .expect("lowercase members fold to uppercase before the gate");
}

#[test]
fn global_event_callback_restricted_member_returns_false() {
    let env = WowLuaEnv::new().expect("create callback environment");
    env.exec(
        r#"
        A_Admin.SetAddOnRestrictionActive(1, true)
        local callback = function() end
        local function denied(...)
            assert(select('#', ...) == 1)
            assert((...) == false)
        end
        denied(RegisterEventCallback('MINIMAP_PING', callback))
        denied(RegisterUnitEventCallback('MINIMAP_PING', callback, 'player'))
        "#,
    )
    .expect("restricted members return one false on register");
}

#[test]
fn restricted_registration_never_delivers() {
    let env = WowLuaEnv::new().expect("create callback environment");
    env.exec(
        r#"
        A_Admin.SetAddOnRestrictionActive(1, true)
        local n = 0
        local function denied(...)
            assert(select('#', ...) == 1)
            assert((...) == false)
        end
        denied(RegisterEventCallback('minimap_ping', function() n = n + 1 end))
        denied(RegisterUnitEventCallback(
            'minimap_ping', function() n = n + 1 end, 'player'))
        A_Admin.SetAddOnRestrictionActive(1, false)
        A_Admin.FireEvent('MINIMAP_PING', 'player', 0.2, 0.4)
        assert(n == 0, 'rejected registration must not deliver after restriction clears')
        "#,
    )
    .expect("restricted registration stores nothing");
}

#[test]
fn restricted_combat_log_callback_admits_secure_callers_only() {
    let env = WowLuaEnv::new().expect("create callback environment");
    env.exec(
        r#"
        local secureCalls, taintedCalls = 0, 0
        local registered = RegisterEventCallback('COMBAT_LOG_REFILTER_ENTRIES',
            function() secureCalls = secureCalls + 1 end)
        assert(registered == true, 'secure registration returns true')
        local function registerTainted()
            forceinsecure()
            return RegisterEventCallback('COMBAT_LOG_REFILTER_ENTRIES',
                function() taintedCalls = taintedCalls + 1 end)
        end
        assert(registerTainted() == false, 'tainted registration returns false')
        A_Admin.FireEvent('COMBAT_LOG_REFILTER_ENTRIES')
        assert(secureCalls == 1 and taintedCalls == 0, secureCalls .. '/' .. taintedCalls)
        "#,
    )
    .expect("only the secure caller is stored");
}

#[test]
fn combat_log_callback_denied_under_combat_lockdown() {
    let env = WowLuaEnv::new().expect("create callback environment");
    env.exec(
        r#"
        A_Admin.SetInCombat(false)
        SetCVar('addonCombatRestrictionsForced', '1')
        assert(not C_RestrictedActions.InCombatLockdown())
        assert(C_RestrictedActions.IsAddOnRestrictionActive(0))
        local n = 0
        local function denied(...)
            assert(select('#', ...) == 1)
            assert((...) == false)
        end
        denied(RegisterEventCallback('COMBAT_LOG_EVENT_UNFILTERED', function()
            n = n + 1
        end))
        SetCVar('addonCombatRestrictionsForced', '0')
        assert(not C_RestrictedActions.IsAddOnRestrictionActive(0))
        A_Admin.FireEvent('COMBAT_LOG_EVENT_UNFILTERED', 'player')
        assert(n == 0, 'denied combat-log registration stores nothing')
        "#,
    )
    .expect("combat-log callbacks use host restriction state");
}

#[test]
fn global_event_callbacks_environments_are_isolated() {
    let first = registered_env();
    let second = registered_env();
    fire_from_rust(&first);
    assert_eq!(first.eval::<i64>("return calls").unwrap(), 1);
    assert_eq!(second.eval::<i64>("return calls").unwrap(), 0);
    fire_from_lua(&second);
    assert_eq!(first.eval::<i64>("return calls").unwrap(), 1);
    assert_eq!(second.eval::<i64>("return calls").unwrap(), 1);
    first
        .exec("UnregisterEventCallback('CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', callback)")
        .unwrap();
    fire_from_lua(&first);
    fire_from_rust(&second);
    assert_eq!(first.eval::<i64>("return calls").unwrap(), 1);
    assert_eq!(second.eval::<i64>("return calls").unwrap(), 2);
}

fn assert_callback_error_reaches_the_handler(fire: fn(&WowLuaEnv, &str)) {
    let env = WowLuaEnv::new().expect("create environment");
    env.exec(
        r#"
        errors, stacks, calls = {}, {}, {}
        seterrorhandler(function(message)
            errors[#errors + 1] = message
            stacks[#stacks + 1] = debugstack(1)
        end)
        local function failingCallback() error('callback failed', 0) end
        assert(RegisterEventCallback('MINIMAP_PING', failingCallback))
        assert(RegisterEventCallback('MINIMAP_PING', function() calls[#calls + 1] = 'global' end))
        assert(RegisterUnitEventCallback('MINIMAP_PING', function() calls[#calls + 1] = 'unit' end,
            'player'))
        "#,
    )
    .unwrap();
    fire(&env, "player");
    env.exec(
        r#"
        assert(#errors == 1 and errors[1] == 'callback failed', tostring(errors[1]))
        assert(stacks[1]:find('failingCallback', 1, true) or stacks[1]:find("'error'", 1, true),
            stacks[1])
        assert(table.concat(calls, ',') == 'global,unit', table.concat(calls, ','))
        "#,
    )
    .unwrap();
}

#[test]
fn callback_error_of_a_rust_event_reaches_the_handler_and_the_next_callback_runs() {
    assert_callback_error_reaches_the_handler(fire_unit_from_rust);
}

#[test]
fn callback_error_of_a_lua_event_reaches_the_handler_and_the_next_callback_runs() {
    assert_callback_error_reaches_the_handler(fire_unit_from_lua);
}
