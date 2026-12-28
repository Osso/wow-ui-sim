//! Event callbacks of a frame (clean-room 406). VERIFIED on Retail, PTR, Forever and Mists;
//! INFERRED on Era and Anniversary.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const CLASSIC: bool = cfg!(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
));

fn environment(script: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(script).expect("event callback contract");
    env
}

#[test]
fn only_the_fixed_set_has_callbacks() {
    environment(&format!(
        r#"
        local frame = CreateFrame('Frame')
        local function refused(method, event, ...)
            local ok, message = pcall(frame[method], frame, event, function() end, ...)
            return not ok
                and message:find('Attempt to register unknown event "' .. event .. '"', 1, true) ~= nil
        end
        for _, event in ipairs({{
            'COMBAT_LOG_APPLY_FILTER_SETTINGS', 'COMBAT_LOG_EVENT', 'COMBAT_LOG_EVENT_UNFILTERED',
            'COMBAT_LOG_REFILTER_ENTRIES', 'ENCOUNTER_STATE_CHANGED', 'MINIMAP_PING',
            'TOOLTIP_SHOW_ITEM_COMPARISON',
        }}) do
            assert(pcall(frame.RegisterEventCallback, frame, event, function() end), event)
            assert(refused('RegisterUnitEventCallback', event, 'player') == (event ~= 'MINIMAP_PING'), event)
        end
        for _, event in ipairs({{
            'CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX', 'CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_NAME',
            'CLASS_TALENTS_SWITCH_TO_SPECIALIZATION_BY_INDEX',
            'CLASS_TALENTS_SWITCH_TO_SPECIALIZATION_BY_NAME',
        }}) do
            assert(refused('RegisterEventCallback', event) == {CLASSIC}, event)
        end
        assert(refused('RegisterEventCallback', 'PLAYER_LOGIN'))
        assert(refused('RegisterUnitEventCallback', 'UNIT_HEALTH', 'player'))
    "#
    ));
}

#[test]
fn a_callback_is_no_listener() {
    environment(
        r#"
        local event, scripts, callbacks = 'ENCOUNTER_STATE_CHANGED', 0, 0
        local frame = CreateFrame('Frame')
        frame:SetScript('OnEvent', function() scripts = scripts + 1 end)
        frame:RegisterEventCallback(event, function(owner, state)
            assert(owner == frame and state == 7)
            callbacks = callbacks + 1
        end)
        assert(frame:IsEventRegistered(event) == false)
        A_Admin.FireEvent(event, 7)
        assert(scripts == 0 and callbacks == 1, scripts .. ' ' .. callbacks)
        frame:RegisterEvent(event)
        assert(frame:IsEventRegistered(event) == true)
        A_Admin.FireEvent(event, 7)
        assert(scripts == 1 and callbacks == 2, scripts .. ' ' .. callbacks)
    "#,
    );
}

#[test]
fn is_event_registered_reads_only_the_registrations_of_the_event() {
    environment(
        r#"
        local usage = 'Usage: local isRegistered, (units)* = self:IsEventRegistered(eventName)'
        local frame = CreateFrame('Frame')
        for _, call in ipairs({
            function() frame:IsEventRegistered() end,
            function() frame:IsEventRegistered({}) end,
        }) do
            local ok, message = pcall(call)
            assert(not ok and message:find(usage, 1, true), tostring(message))
        end
        assert(frame:IsEventRegistered('NO_SUCH_EVENT') == false)
        frame:RegisterAllEvents()
        assert(frame:IsEventRegistered('PLAYER_LOGIN') == false)
        frame:RegisterUnitEvent('UNIT_HEALTH', 'player')
        assert(frame:IsEventRegistered('UNIT_HEALTH') == true)
    "#,
    );
}

#[test]
fn unregister_all_events_removes_the_callbacks_of_this_frame() {
    environment(
        r#"
        local calls = { frame = 0, other = 0 }
        local frame, other = CreateFrame('Frame'), CreateFrame('Frame')
        local function count(name) return function() calls[name] = calls[name] + 1 end end
        frame:RegisterEventCallback('ENCOUNTER_STATE_CHANGED', count('frame'))
        frame:RegisterUnitEventCallback('MINIMAP_PING', count('frame'), 'player')
        other:RegisterEventCallback('ENCOUNTER_STATE_CHANGED', count('other'))
        frame:UnregisterAllEvents()
        A_Admin.FireEvent('ENCOUNTER_STATE_CHANGED')
        A_Admin.FireEvent('MINIMAP_PING', 'player')
        assert(calls.frame == 0 and calls.other == 1, calls.frame .. ' ' .. calls.other)
    "#,
    );
}

const ORDER: &str = r#"
    Order = {}
    local function note(name) return function() Order[#Order + 1] = name end end
    local function receiver(name, event)
        local frame = CreateFrame('Frame')
        frame:SetScript('OnEvent', note(name .. ' script'))
        frame:RegisterEventCallback(event, note(name .. ' callback'))
        return frame
    end
    -- The callbacks and the all-events frame exist before the registrations.
    local all = CreateFrame('Frame')
    all:SetScript('OnEvent', function(_, event)
        if event == 'ENCOUNTER_STATE_CHANGED' or event == 'COMBAT_LOG_EVENT' or event == 'MINIMAP_PING' then
            note('all')()
        end
    end)
    all:RegisterAllEvents()
    for _, event in ipairs({ 'ENCOUNTER_STATE_CHANGED', 'COMBAT_LOG_EVENT' }) do
        local first, second = receiver('first', event), receiver('second', event)
        first:RegisterEvent(event)
        second:RegisterEvent(event)
    end
    CreateFrame('Frame'):RegisterEventCallback('MINIMAP_PING', note('ping callback'))
    function TakeOrder()
        local order = table.concat(Order, ', ')
        Order = {}
        return order
    end
"#;

/// Both senders of the simulator: the Lua and model dispatch, and the host dispatch.
#[test]
fn all_callbacks_run_after_all_listeners() {
    let env = environment(ORDER);
    let listeners_then_callbacks = [
        (
            "ENCOUNTER_STATE_CHANGED",
            "first script, second script, all, first callback, second callback",
        ),
        // INFERRED: the combat log events do not reach RegisterAllEvents frames.
        (
            "COMBAT_LOG_EVENT",
            "first script, second script, first callback, second callback",
        ),
        ("MINIMAP_PING", "ping callback"),
    ];
    for (event, expected) in listeners_then_callbacks {
        env.exec(&format!("A_Admin.FireEvent('{event}')")).unwrap();
        let order: String = env.eval("return TakeOrder()").unwrap();
        assert_eq!(order, expected, "{event} from Lua");
        env.fire_event(event).unwrap();
        let order: String = env.eval("return TakeOrder()").unwrap();
        assert_eq!(order, expected, "{event} from the host");
    }
}

/// The callers are the stock `Event.lua` helpers, which every client with event callbacks loads.
#[test]
fn global_callbacks_of_the_stock_helpers_run_until_they_are_unregistered() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    let path = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("synced Blizzard cache")
        .join("Blizzard_SharedXMLBase/Event.lua");
    env.exec(&std::fs::read_to_string(path).expect("read the stock Event.lua"))
        .expect("load the stock Event.lua");
    env.exec(
        r#"
        local states, pings = {}, {}
        local state = Event.RegisterCallback('ENCOUNTER_STATE_CHANGED', function(...)
            assert(select('#', ...) == 1)
            states[#states + 1] = ...
        end)
        local ping = Event.RegisterUnitCallback('MINIMAP_PING', function(unit, x)
            pings[#pings + 1] = unit .. x
        end, 'player')
        local function fire(value)
            A_Admin.FireEvent('ENCOUNTER_STATE_CHANGED', value)
            A_Admin.FireEvent('MINIMAP_PING', 'player', value)
            A_Admin.FireEvent('MINIMAP_PING', 'target', value)
        end
        fire(1)
        fire(2)
        state:Unregister()
        ping:Unregister()
        fire(3)
        assert(table.concat(states, ',') == '1,2', table.concat(states, ','))
        assert(table.concat(pings, ',') == 'player1,player2', table.concat(pings, ','))

        local ok, message = pcall(Event.RegisterCallback, 'PLAYER_LOGIN', function() end)
        assert(not ok and message:find('Attempt to register unknown event "PLAYER_LOGIN"', 1, true), message)
    "#,
    )
    .expect("stock global callback helpers");
}
