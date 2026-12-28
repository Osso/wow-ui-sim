//! The lists of global and frame event callbacks. VERIFIED on Retail, PTR, Forever and Mists
//! (clean-room 411, static); container rules from the wowless suite; INFERRED on Era and
//! Anniversary.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// `Case(steps, expected)` runs the steps, fires the event and compares the callbacks that ran.
/// A step is `{ owner, callback, action }`. `ft*` is a container, `fn*` a plain function.
const CASES: &str = r#"
    Event = 'ENCOUNTER_STATE_CHANGED'
    Fire = function() A_Admin.FireEvent(Event, 12345) end

    function Case(steps, expected)
        local calls, frames, names, callbacks = {}, {}, {}, {}
        local function callback(name)
            if not callbacks[name] then
                local function run(...)
                    local owner, value = ...
                    assert(select('#', ...) == 2 and value == 12345)
                    calls[#calls + 1] = (owner == nil and 'global' or names[owner]) .. ':' .. name
                end
                callbacks[name] = name:sub(1, 2) == 'ft'
                    and C_FunctionContainers.CreateCallback(run) or run
            end
            return callbacks[name]
        end
        local function frame(name)
            if not frames[name] then
                frames[name] = CreateFrame('Frame')
                names[frames[name]] = name
            end
            return frames[name]
        end
        for _, step in ipairs(steps) do
            local owner, name, action = unpack(step, 1, 3)
            if action == 'UnregisterAllEvents' then
                assert(select('#', frame(owner):UnregisterAllEvents()) == 0)
            elseif action == 'UnregisterEvent' then
                assert(frame(owner):UnregisterEvent(Event) == true)
            elseif action == 'remove' then
                assert(UnregisterEventCallback(Event, callback(name)) == true)
            elseif owner == 'global' then
                assert(RegisterEventCallback(Event, callback(name)) == true)
            else
                assert(frame(owner):RegisterEventCallback(Event, callback(name)) == true)
            end
        end
        Fire()
        local actual = table.concat(calls, ' ')
        assert(actual == expected, 'expected "' .. expected .. '", got "' .. actual .. '"')
        -- The next case starts with empty lists.
        for name, value in pairs(callbacks) do UnregisterEventCallback(Event, value) end
        for _, object in pairs(frames) do object:UnregisterAllEvents() end
    end
"#;

const CONTAINER_CASES: &str = r#"
    Case({ {'f1', 'ft1'}, {'f1', 'ft1'} }, 'f1:ft1')
    Case({ {'global', 'ft1'}, {'global', 'ft1'} }, 'global:ft1')
    Case({ {'f1', 'ft1'}, {'f2', 'ft1'}, {'global', 'ft1'} }, 'global:ft1 f1:ft1 f2:ft1')
    Case({ {'f1', 'ft1'}, {'f1', 'ft2'}, {'f1', 'ft3'}, {'f1', 'ft1'} }, 'f1:ft1 f1:ft2 f1:ft3')
    Case({ {'global', 'ft1'}, {'global', 'ft2'}, {'global', 'ft3'}, {'global', 'ft1'} },
        'global:ft1 global:ft2 global:ft3')
    -- The last entry moves into the place of the removed one.
    Case({ {'global', 'ft1'}, {'global', 'ft2'}, {'global', 'ft3'}, {'global', 'ft1', 'remove'} },
        'global:ft3 global:ft2')
    Case({ {'global', 'ft1'}, {'global', 'ft2', 'remove'} }, 'global:ft1')
    -- A global removal leaves the lists of frames alone.
    Case({ {'f1', 'ft1'}, {'global', 'ft1', 'remove'} }, 'f1:ft1')
    Case({ {'f1', 'ft1'}, {'global', 'ft1'}, {'global', 'ft1', 'remove'} }, 'f1:ft1')
    Case({ {'f1', 'ft1'}, {'f1', nil, 'UnregisterAllEvents'} }, '')
    Case({ {'f1', 'ft1'}, {'f1', nil, 'UnregisterEvent'} }, '')
    Case({ {'f1', 'ft1'}, {'global', 'ft2'}, {'f2', 'ft3'}, {'f1', 'ft4'}, {'global', 'ft5'},
        {'f2', 'ft6'} }, 'global:ft2 global:ft5 f1:ft1 f1:ft4 f2:ft3 f2:ft6')
"#;

fn env_with(script: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(script).expect("callback list contract");
    env
}

#[test]
fn containers_are_in_a_list_once_and_run_in_list_order() {
    let env = env_with(CASES);
    env.exec(CONTAINER_CASES).expect("container cases");
}

/// The path of the wowless cases. The command of Forever does not fire the event yet.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_class_talent_command_runs_the_lists() {
    let env = env_with(CASES);
    env.exec(
        r#"
        Event = 'CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX'
        Fire = function()
            assert(select('#', C_ClassTalents.SwitchToLoadoutByIndex(12345)) == 0)
        end
        "#,
    )
    .unwrap();
    env.exec(CONTAINER_CASES).expect("container cases");
}

/// Each call with a plain function makes a new entry, so the function is never found again.
#[test]
fn a_plain_function_is_added_each_time_and_cannot_be_unregistered() {
    let env = env_with(CASES);
    env.exec("Case({ {'f1', 'fn1'}, {'f1', 'fn1'} }, 'f1:fn1 f1:fn1')")
        .expect("frame list");
    env.exec(
        "Case({ {'global', 'fn1'}, {'global', 'fn1'}, {'global', 'fn1', 'remove'} }, \
         'global:fn1 global:fn1')",
    )
    .expect("global list");
}

const LOG: &str = r#"
    Event = 'ENCOUNTER_STATE_CHANGED'
    Log = {}
    function Note(text) Log[#Log + 1] = text end
    function Container(name, extra)
        return C_FunctionContainers.CreateCallback(function(owner, value)
            Note(name)
            if extra then extra(owner, value) end
        end)
    end
    function Expect(expected)
        Log = {}
        A_Admin.FireEvent(Event, 1)
        local actual = table.concat(Log, ' ')
        assert(actual == expected, 'expected "' .. expected .. '", got "' .. actual .. '"')
    end
"#;

#[test]
fn changes_of_a_running_list_wait_until_its_pass_ends() {
    env_with(LOG)
        .exec(
            r#"
            local added, removed = Container('added'), Container('removed')
            RegisterEventCallback(Event, Container('first', function()
                RegisterEventCallback(Event, added)
                UnregisterEventCallback(Event, removed)
            end))
            RegisterEventCallback(Event, removed)
            Expect('first removed')
            Expect('first added')

            local frame = CreateFrame('Frame')
            frame:RegisterEventCallback(Event, Container('clears', function()
                frame:UnregisterAllEvents()
            end))
            frame:RegisterEventCallback(Event, Container('cleared'))
            Expect('first added clears cleared')
            Expect('first added')
            "#,
        )
        .expect("changes during a pass");
}

/// INFERRED (clean-room 411): the rule is per list, not per event.
#[test]
fn a_list_that_did_not_run_yet_takes_a_change_at_once() {
    env_with(LOG)
        .exec(
            r#"
            local frame, late = CreateFrame('Frame'), Container('late')
            local done
            RegisterEventCallback(Event, Container('global', function()
                if not done then frame:RegisterEventCallback(Event, late) end
                done = true
            end))
            Expect('global late')
            Expect('global late')
            "#,
        )
        .expect("a global callback adds to a frame list");
}

/// INFERRED (clean-room 411): the inner pass neither sees nor applies the waiting changes.
#[test]
fn a_nested_event_sees_the_list_without_the_waiting_changes() {
    env_with(LOG)
        .exec(
            r#"
            local depth, removed = 0, Container('removed')
            RegisterEventCallback(Event, Container('outer', function()
                if depth > 0 then return end
                depth = depth + 1
                UnregisterEventCallback(Event, removed)
                A_Admin.FireEvent(Event, 1)
                Note('back')
            end))
            RegisterEventCallback(Event, removed)
            Expect('outer outer removed back removed')
            Expect('outer')
            "#,
        )
        .expect("nested event");
}

#[test]
fn a_failing_callback_stays_registered_and_the_others_run() {
    env_with(LOG)
        .exec(
            r#"
            seterrorhandler(function(message) Note(message) end)
            local function fail() error('failed', 0) end
            RegisterEventCallback(Event, C_FunctionContainers.CreateCallback(fail))
            RegisterEventCallback(Event, Container('global'))
            local frame = CreateFrame('Frame')
            frame:RegisterEventCallback(Event, fail)
            frame:RegisterEventCallback(Event, Container('frame'))
            Expect('failed global failed frame')
            Expect('failed global failed frame')
            "#,
        )
        .expect("errors in callbacks");
}

/// The unit lists run after the lists without a unit, the global list first in both groups.
#[test]
fn unit_callbacks_run_after_the_callbacks_without_a_unit() {
    env_with(LOG)
        .exec(
            r#"
            local frame, log = CreateFrame('Frame'), {}
            local function add(name) return function() log[#log + 1] = name end end
            frame:RegisterUnitEventCallback('MINIMAP_PING', add('frame-unit'), 'player')
            RegisterUnitEventCallback('MINIMAP_PING', add('global-unit'), 'player')
            RegisterUnitEventCallback('MINIMAP_PING', add('other-unit'), 'target')
            frame:RegisterEventCallback('MINIMAP_PING', add('frame'))
            RegisterEventCallback('MINIMAP_PING', add('global'))
            A_Admin.FireEvent('MINIMAP_PING', 'player', 0, 0)
            local order = table.concat(log, ' ')
            assert(order == 'global frame global-unit frame-unit', order)
            "#,
        )
        .expect("unit order");
}
