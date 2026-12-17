#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn frame_enumeration_tracks_each_registration_without_double_dispatch() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local event = 'CHAT_MSG_SYSTEM'
        local a,b = CreateFrame('Frame'),CreateFrame('Frame')
        local function snapshot()
            local ids = {}
            for _,frame in ipairs({GetFramesRegisteredForEvent(event)}) do
                if frame == a or frame == b then ids[#ids+1] = frame==a and 'a' or 'b' end
            end
            return table.concat(ids)
        end
        assert(snapshot() == '')
        a:RegisterEvent(event)
        b:RegisterAllEvents()
        b:RegisterEvent(event)
        assert(snapshot() == 'bab')
        b:UnregisterEvent(event)
        assert(snapshot() == 'ba')
        b:UnregisterAllEvents()
        assert(snapshot() == 'a')
    "#,
    )
    .unwrap();
}

#[test]
fn local_system_message_reaches_explicit_and_all_event_listeners() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local event, log = 'CHAT_MSG_SYSTEM', {}
        local a,b = CreateFrame('Frame'),CreateFrame('Frame')
        local function record(frame, ev, message)
            if ev == event then log[#log+1] = (frame==a and 'a' or 'b') .. message end
        end
        a:SetScript('OnEvent', record)
        b:SetScript('OnEvent', record)
        a:RegisterEvent(event)
        b:RegisterAllEvents()
        b:RegisterEvent(event)
        assert(select('#',SendSystemMessage('hi')) == 0)
        a:UnregisterAllEvents()
        SendSystemMessage(42)
        assert(table.concat(log, ',') == 'ahi,bhi,b42')
    "#,
    )
    .unwrap();
}

#[test]
fn event_and_message_arguments_follow_usage_contract() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local function invalid(fn, usage)
            for _,value in ipairs({false,{}}) do
                local ok, err = pcall(fn, value)
                assert(not ok and err:find(usage,1,true), tostring(err))
            end
            assert(not pcall(fn))
        end
        invalid(GetFramesRegisteredForEvent, 'Usage: GetFramesRegisteredForEvent("event")')
        invalid(SendSystemMessage, 'Usage: SendSystemMessage("message")')
        assert(pcall(GetFramesRegisteredForEvent, 3))
    "#,
    )
    .unwrap();
}
