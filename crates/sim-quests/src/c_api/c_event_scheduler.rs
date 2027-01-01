//! `C_EventScheduler` Lua-owned host state and detached query DTOs.
//!
//! Retains existing demo inputs; host updates the registry state lists before publishing an event.

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::c_api::helpers::ensure_namespace;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use rilua::vm::state::LuaState;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use rilua::{LuaApiMut, LuaResult, Val};

const EVENT_SCHEDULER_STATE_LUA: &str = r#"
if type(C_EventScheduler) ~= "table" then
    C_EventScheduler = {}
end

local useRetailEventDisplayInfo =
    rawget(_G, "__wow_event_scheduler_retail_display_info") == true
rawset(_G, "__wow_event_scheduler_retail_display_info", nil)
local startsWithoutEvents = rawget(_G, "__wow_event_scheduler_without_events") == true
rawset(_G, "__wow_event_scheduler_without_events", nil)

local function EventSchedulerDisplayInfo()
    if not useRetailEventDisplayInfo then
        return {}
    end
    return {
        hideDescription = false,
        hideTimeLeft = false,
        overrideAtlas = nil,
        overrideTooltipWidgetSetID = nil,
    }
end

-- Returned DTOs never expose mutable host state or nested display records.
local function Snapshot(value)
    if type(value) ~= "table" then return value end
    local copy = {}
    for key, child in pairs(value) do copy[key] = Snapshot(child) end
    return copy
end

-- INFERRED: retain simulator demo events, not live server records.
local function EventSchedulerSeedState()
    if startsWithoutEvents then
        return { suppressDisplay = false, ongoingEvents = {}, scheduledEvents = {}, reminders = {} }
    end
    local now = time()
    return {
        canShowEvents = nil,
        suppressDisplay = false,
        ongoingEvents = {
            {
                areaPoiID = 1001,
                eventID = 1001,
                eventKey = "warsong-gulch",
                displayInfo = EventSchedulerDisplayInfo(),
                rewardsClaimed = false,
            },
            {
                areaPoiID = 1002,
                eventID = 1002,
                eventKey = "cinderbrew-meadery",
                displayInfo = EventSchedulerDisplayInfo(),
                rewardsClaimed = false,
            },
        },
        scheduledEvents = {
            {
                areaPoiID = 1001,
                eventID = 2001,
                eventKey = "pvp-brawl-blitz",
                startTime = now + 3600,
                endTime = now + 7200,
                duration = 3600,
                hasReminder = false,
                rewardsClaimed = false,
                displayInfo = EventSchedulerDisplayInfo(),
            },
            {
                areaPoiID = 1004,
                eventID = 2002,
                eventKey = "darkmoon-island",
                startTime = now + 7200,
                endTime = now + 10800,
                duration = 3600,
                hasReminder = true,
                rewardsClaimed = false,
                displayInfo = EventSchedulerDisplayInfo(),
            },
        },
        reminders = {},
    }
end

local eventSchedulerRegistry = debug.getregistry()
local EVENT_SCHEDULER_STATE_KEY = "__wow_C_EventScheduler_state"

local function EventSchedulerState()
    return eventSchedulerRegistry[EVENT_SCHEDULER_STATE_KEY]
end

local function ResetEventSchedulerState()
    local state = EventSchedulerSeedState()
    eventSchedulerRegistry[EVENT_SCHEDULER_STATE_KEY] = state
    return state
end

if type(EventSchedulerState()) ~= "table" then
    ResetEventSchedulerState()
end

if rawget(C_EventScheduler, "CanShowEvents") == nil then
    function C_EventScheduler.CanShowEvents()
        local state = EventSchedulerState()
        if type(state) ~= "table" then
            return false
        end
        if state.canShowEvents ~= nil then
            return state.canShowEvents == true
        end
        if state.suppressDisplay == true then
            return false
        end
        return #(state.ongoingEvents or {}) > 0 or #(state.scheduledEvents or {}) > 0
    end
end

if rawget(C_EventScheduler, "RequestEvents") == nil then
    function C_EventScheduler.RequestEvents()
        ResetEventSchedulerState()
    end
end

if rawget(C_EventScheduler, "GetOngoingEvents") == nil then
    function C_EventScheduler.GetOngoingEvents()
        return Snapshot(EventSchedulerState().ongoingEvents)
    end
end

if rawget(C_EventScheduler, "GetScheduledEvents") == nil then
    function C_EventScheduler.GetScheduledEvents()
        return Snapshot(EventSchedulerState().scheduledEvents)
    end
end

if rawget(C_EventScheduler, "HasData") == nil then
    function C_EventScheduler.HasData()
        local state = EventSchedulerState()
        return #(state.ongoingEvents or {}) > 0 or #(state.scheduledEvents or {}) > 0
    end
end

if rawget(C_EventScheduler, "GetEventZoneName") == nil then
    function C_EventScheduler.GetEventZoneName(areaPoiID)
        local poi = C_AreaPoiInfo.GetAreaPOIInfo(nil, areaPoiID)
        return poi and poi.name or ""
    end
end

if rawget(C_EventScheduler, "GetEventUiMapID") == nil then
    function C_EventScheduler.GetEventUiMapID(areaPoiID)
        local poi = C_AreaPoiInfo.GetAreaPOIInfo(nil, areaPoiID)
        return (poi and poi.uiMapID) or 0
    end
end

if rawget(C_EventScheduler, "HasSavedReminders") == nil then
    function C_EventScheduler.HasSavedReminders()
        local reminders = EventSchedulerState().reminders or {}
        return next(reminders) ~= nil
    end
end

if rawget(C_EventScheduler, "SetReminder") == nil then
    function C_EventScheduler.SetReminder(eventKey)
        if eventKey ~= nil then
            EventSchedulerState().reminders[tostring(eventKey)] = true
        end
    end
end

if rawget(C_EventScheduler, "ClearReminder") == nil then
    function C_EventScheduler.ClearReminder(eventKey)
        if eventKey ~= nil then
            EventSchedulerState().reminders[tostring(eventKey)] = nil
        end
    end
end

"#;

pub fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    if crate::client_profile::ACTIVE.uses_retail_model() {
        lua.exec("rawset(_G, '__wow_event_scheduler_retail_display_info', true)")?;
    }
    // The demo events are Retail events; no WoW Forever table has them.
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        lua.exec("rawset(_G, '__wow_event_scheduler_without_events', true)")?;
    }
    lua.exec(EVENT_SCHEDULER_STATE_LUA)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    {
        let state = lua.state_mut();
        let namespace = ensure_namespace(state, "C_EventScheduler")?;
        table_set_rust_fn_static(
            state,
            namespace,
            "GetActiveContinentName",
            get_active_continent_name,
        )?;
    }
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetActiveEventContinentName", set_active_continent_name)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_active_continent_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = borrow_state(state)?.active_event_continent_name.clone();
    let result = match name {
        Some(name) => create_string(state, &name),
        None => Val::Nil,
    };
    state.push(result);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_active_continent_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = Option::<String>::from_stack(state, 1)?;
    borrow_state_mut(state)?.active_event_continent_name = name;
    Ok(0)
}
