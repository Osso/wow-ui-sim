//! Temporary compatibility helpers for profile-specific combat-log APIs.
//!
//! Retail, PTR, Forever and Mists history is modeled in `c_api::combat_log_history`; other
//! profiles retain this Lua-backed history fixture.

const COMBAT_LOG_INBOUND_PROFILE_FALLBACK_LUA: &str = r#"
CombatLogInbound = CombatLogInbound or {
    GenerateMessage = function()
        return "", 1, 1, 1
    end,
}
"#;

const COMBAT_LOG_STATE_LUA: &str = r#"
if type(C_CombatLog) ~= "table" then
    C_CombatLog = {}
end
local secureCombatLog = C_CombatLogSecure
if type(secureCombatLog) ~= "table" then
    secureCombatLog = {}
    C_CombatLogSecure = secureCombatLog
end

local state = rawget(_G, "__wow_combat_log_state")
if type(state) ~= "table" then
    state = {
        filterSettings = nil,
    }
    state.createdMessages = {}
    state.retentionTime = 300
    state.filteredEventsEnabled = false
    state.messageLimit = 300
    state.currentEntry = 0
    state.numEntries = 0
    state.entries = {}
    state.currentIndex = nil
    rawset(_G, "__wow_combat_log_state", state)
end

local function CombatLogState()
    if type(state.entries) ~= "table" then
        state.entries = {}
    end
    if type(state.createdMessages) ~= "table" then
        state.createdMessages = {}
    end
    return state
end

local function CountEntries(currentState)
    local entries = currentState.entries
    if type(entries) ~= "table" then
        return tonumber(currentState.numEntries) or 0
    end
    return #entries
end

local function CurrentEntry(currentState)
    local entries = currentState.entries
    if type(entries) ~= "table" or #entries == 0 then
        return nil
    end
    local index = currentState.currentIndex
    if type(index) ~= "number" or index < 1 or index > #entries then
        index = #entries
    end
    return entries[index], index
end

local function ClearEntries(currentState)
    currentState.entries = {}
    currentState.currentIndex = nil
    currentState.currentEntry = 0
    currentState.numEntries = 0
end

local function StoreMessage(currentState, message, red, green, blue, order)
    local entry = {
        message = tostring(message or ""),
        red = tonumber(red) or 0,
        green = tonumber(green) or 0,
        blue = tonumber(blue) or 0,
        order = order,
    }
    local newest = Enum.CombatLogMessageOrder and Enum.CombatLogMessageOrder.Newest
    if order == newest then
        table.insert(currentState.createdMessages, 1, entry)
    else
        table.insert(currentState.createdMessages, entry)
    end
end

C_CombatLog._state = CombatLogState()
secureCombatLog._state = C_CombatLog._state

if rawget(C_CombatLog, "AddEventFilter") == nil then
    function C_CombatLog.AddEventFilter(_filter)
        return true
    end
end

if rawget(C_CombatLog, "ClearEventFilters") == nil then
    function C_CombatLog.ClearEventFilters()
        C_CombatLog.SetFilteredEventsEnabled(false)
        return true
    end
end

if rawget(C_CombatLog, "DoesObjectMatchFilter") == nil then
    function C_CombatLog.DoesObjectMatchFilter(objectType, mask)
        local object = math.max(0, tonumber(objectType) or 0)
        local filter = math.max(0, tonumber(mask) or 0)
        while object > 0 and filter > 0 do
            if object % 2 == 1 and filter % 2 == 1 then
                return true
            end
            object = math.floor(object / 2)
            filter = math.floor(filter / 2)
        end
        return false
    end
end

if rawget(C_CombatLog, "GetEntryCount") == nil then
    function C_CombatLog.GetEntryCount()
        return CountEntries(CombatLogState())
    end
end

if rawget(C_CombatLog, "GetCurrentEntryInfo") == nil then
    function C_CombatLog.GetCurrentEntryInfo()
        local currentState = CombatLogState()
        if CountEntries(currentState) == 0 then
            -- No event exists. A cursor value (including zero) is not a valid
            -- timestamp/event tuple for the original Classic refilter.
            return
        end
        return currentState.currentEntry
    end
end

-- Missing system: Classic combat-log records and cursor/traversal policy.
-- Only empty validity/advance is defined; populated replay is policy-blocked.
local function SeekEmptyHistory()
    if CountEntries(CombatLogState()) == 0 then
        return false
    end
end
if rawget(C_CombatLog, "SeekToNewestEntry") == nil then
    C_CombatLog.SeekToNewestEntry = SeekEmptyHistory
end
if rawget(C_CombatLog, "SeekToPreviousEntry") == nil then
    C_CombatLog.SeekToPreviousEntry = SeekEmptyHistory
end

local function GetCurrentEventInfo()
    local entry = CurrentEntry(CombatLogState())
    if entry == nil then
        return nil
    end
    return unpack(entry)
end

if rawget(C_CombatLog, "GetCurrentEventInfo") == nil then
    C_CombatLog.GetCurrentEventInfo = GetCurrentEventInfo
end

if rawget(C_CombatLog, "ShouldShowCurrentEntry") == nil then
    function C_CombatLog.ShouldShowCurrentEntry()
        return CountEntries(CombatLogState()) > 0
    end
end

if rawget(C_CombatLog, "GetEntryRetentionTime") == nil then
    function C_CombatLog.GetEntryRetentionTime()
        return CombatLogState().retentionTime
    end
end

if rawget(C_CombatLog, "SetEntryRetentionTime") == nil then
    function C_CombatLog.SetEntryRetentionTime(retentionTime)
        CombatLogState().retentionTime = tonumber(retentionTime) or 0
    end
end

if rawget(C_CombatLog, "AreFilteredEventsEnabled") == nil then
    function C_CombatLog.AreFilteredEventsEnabled()
        return CombatLogState().filteredEventsEnabled == true
    end
end

if rawget(C_CombatLog, "SetFilteredEventsEnabled") == nil then
    function C_CombatLog.SetFilteredEventsEnabled(enabled)
        CombatLogState().filteredEventsEnabled = enabled == true
    end
end

if rawget(C_CombatLog, "GetMessageLimit") == nil then
    function C_CombatLog.GetMessageLimit()
        return CombatLogState().messageLimit or 300
    end
end

if rawget(C_CombatLog, "SetMessageLimit") == nil then
    function C_CombatLog.SetMessageLimit(limit)
        local currentState = CombatLogState()
        currentState.messageLimit = tonumber(limit) or 0
        A_Admin.FireEvent("COMBAT_LOG_MESSAGE_LIMIT_CHANGED", currentState.messageLimit)
    end
end

if rawget(C_CombatLog, "ClearEntries") == nil then
    function C_CombatLog.ClearEntries()
        ClearEntries(CombatLogState())
        A_Admin.FireEvent("COMBAT_LOG_ENTRIES_CLEARED")
    end
end

if rawget(C_CombatLog, "ApplyFilterSettings") == nil then
    function C_CombatLog.ApplyFilterSettings(settings)
        CombatLogState().filterSettings = settings
        A_Admin.FireEvent("COMBAT_LOG_APPLY_FILTER_SETTINGS", settings)
    end
end

if rawget(C_CombatLog, "RefilterEntries") == nil then
    function C_CombatLog.RefilterEntries()
        A_Admin.FireEvent("COMBAT_LOG_REFILTER_ENTRIES")
    end
end

if rawget(secureCombatLog, "GetEntryCount") == nil then
    function secureCombatLog.GetEntryCount()
        return CountEntries(CombatLogState())
    end
end

if rawget(secureCombatLog, "GetCurrentEntryInfo") == nil then
    function secureCombatLog.GetCurrentEntryInfo()
        local entry = CurrentEntry(CombatLogState())
        if entry == nil then
            return nil
        end
        return unpack(entry)
    end
end

if rawget(secureCombatLog, "SeekToNewestEntry") == nil then
    function secureCombatLog.SeekToNewestEntry()
        local currentState = CombatLogState()
        local count = CountEntries(currentState)
        if count == 0 then
            return false
        end
        currentState.currentIndex = count
        return true
    end
end

if rawget(secureCombatLog, "SeekToPreviousEntry") == nil then
    function secureCombatLog.SeekToPreviousEntry()
        local currentState = CombatLogState()
        local count = CountEntries(currentState)
        if count == 0 then
            return false
        end
        local index = currentState.currentIndex or count
        if index <= 1 then
            return false
        end
        currentState.currentIndex = index - 1
        return true
    end
end

if rawget(secureCombatLog, "CreateCombatLogMessage") == nil then
    function secureCombatLog.CreateCombatLogMessage(message, red, green, blue, order)
        StoreMessage(CombatLogState(), message, red, green, blue, order)
        A_Admin.FireEvent("COMBAT_LOG_MESSAGE", message, red, green, blue, order)
        return true
    end
end

if rawget(_G, "CombatLog_Object_IsA") == nil then
    CombatLog_Object_IsA = C_CombatLog.DoesObjectMatchFilter
end

if rawget(_G, "CombatLogAddFilter") == nil then
    CombatLogAddFilter = C_CombatLog.AddEventFilter
end

if rawget(_G, "CombatLogResetFilter") == nil then
    CombatLogResetFilter = C_CombatLog.ClearEventFilters
end

if rawget(_G, "CombatLogClearEntries") == nil then
    CombatLogClearEntries = C_CombatLog.ClearEntries
end

if rawget(_G, "CombatLogGetCurrentEntry") == nil then
    CombatLogGetCurrentEntry = C_CombatLog.GetCurrentEntryInfo
end

if rawget(_G, "CombatLogGetCurrentEventInfo") == nil then
    CombatLogGetCurrentEventInfo = C_CombatLog.GetCurrentEventInfo
end

if rawget(_G, "CombatLogGetNumEntries") == nil then
    CombatLogGetNumEntries = C_CombatLog.GetEntryCount
end

if rawget(_G, "CombatLogGetRetentionTime") == nil then
    CombatLogGetRetentionTime = C_CombatLog.GetEntryRetentionTime
end

if rawget(_G, "CombatLogSetRetentionTime") == nil then
    CombatLogSetRetentionTime = C_CombatLog.SetEntryRetentionTime
end

if rawget(_G, "CombatLogShowCurrentEntry") == nil then
    CombatLogShowCurrentEntry = C_CombatLog.ShouldShowCurrentEntry
end

if rawget(_G, "CombatLogAdvanceEntry") == nil then
    function CombatLogAdvanceEntry(step)
        local currentState = CombatLogState()
        if CountEntries(currentState) == 0 then
            return false
        end
        local amount = tonumber(step) or 0
        currentState.currentEntry = math.max(0, currentState.currentEntry + amount)
        return true
    end
end

if rawget(_G, "CombatLogSetCurrentEntry") == nil then
    function CombatLogSetCurrentEntry(entry)
        CombatLogState().currentEntry = math.max(0, tonumber(entry) or 0)
    end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    use crate::client_profile::{ACTIVE, ClientProfile::Mists};

    if ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    lua.exec(COMBAT_LOG_INBOUND_PROFILE_FALLBACK_LUA)?;
    if ACTIVE != Mists {
        lua.exec(COMBAT_LOG_STATE_LUA)?;
    }
    Ok(())
}

#[cfg(all(test, not(feature = "client-mists")))]
mod tests {
    #[cfg(not(feature = "client-mists"))]
    use crate::lua_api::WowLuaEnv;

    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    #[test]
    fn leaves_inbound_formatter_to_selected_blizzard_owner() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let fallback_present: bool = env
            .eval("return type(CombatLogInbound) == 'table' and type(CombatLogInbound.GenerateMessage) == 'function'")
            .expect("inbound formatter availability should be readable");
        assert!(
            !fallback_present,
            "selected profiles must not publish an empty formatter before Blizzard loads"
        );
    }

    #[cfg(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    #[test]
    fn installs_shared_combat_log_state_and_navigation() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(
                r#"
                if C_CombatLog.GetEntryCount() ~= 0 or C_CombatLogSecure.GetEntryCount() ~= 0 then
                    return "bad_default_count"
                end
                local message, red, green, blue = CombatLogInbound.GenerateMessage()
                if message ~= "" or red ~= 1 or green ~= 1 or blue ~= 1 then
                    return "bad_inbound_default"
                end
                if CombatLog_Object_IsA ~= C_CombatLog.DoesObjectMatchFilter then
                    return "bad_object_alias"
                end
                if CombatLogAddFilter ~= C_CombatLog.AddEventFilter then
                    return "bad_add_filter_alias"
                end
                if CombatLogClearEntries ~= C_CombatLog.ClearEntries then
                    return "bad_clear_alias"
                end
                if CombatLogGetCurrentEntry ~= C_CombatLog.GetCurrentEntryInfo then
                    return "bad_current_alias"
                end
                if CombatLogGetCurrentEventInfo ~= C_CombatLog.GetCurrentEventInfo then
                    return "bad_event_alias"
                end
                if CombatLogGetNumEntries ~= C_CombatLog.GetEntryCount then
                    return "bad_count_alias"
                end
                if CombatLogGetRetentionTime ~= C_CombatLog.GetEntryRetentionTime then
                    return "bad_retention_get_alias"
                end
                if CombatLogResetFilter ~= C_CombatLog.ClearEventFilters then
                    return "bad_reset_alias"
                end
                if CombatLogSetRetentionTime ~= C_CombatLog.SetEntryRetentionTime then
                    return "bad_retention_set_alias"
                end
                if CombatLogShowCurrentEntry ~= C_CombatLog.ShouldShowCurrentEntry then
                    return "bad_show_alias"
                end
                C_CombatLog._state.entries = {
                    { "first", 1 },
                    { "second", 2 },
                }
                if C_CombatLog.GetEntryCount() ~= 2 or C_CombatLogSecure.GetEntryCount() ~= 2 then
                    return "bad_count"
                end
                local currentEventNamespace = C_CombatLog
                if select(4, GetBuildInfo()) == 16001 then
                    currentEventNamespace = C_CombatLogInternal
                end
                local message, value = currentEventNamespace.GetCurrentEventInfo()
                if message ~= "second" or value ~= 2 then
                    return "bad_current_event"
                end
                if not C_CombatLogSecure.SeekToNewestEntry() then
                    return "seek_newest_failed"
                end
                if not C_CombatLogSecure.SeekToPreviousEntry() then
                    return "seek_previous_failed"
                end
                message, value = C_CombatLogSecure.GetCurrentEntryInfo()
                if message ~= "first" or value ~= 1 then
                    return "bad_secure_current"
                end
                C_CombatLog.SetEntryRetentionTime(45)
                C_CombatLog.SetFilteredEventsEnabled(true)
                C_CombatLog.SetMessageLimit(10)
                if C_CombatLog.GetEntryRetentionTime() ~= 45 then
                    return "bad_retention"
                end
                if not C_CombatLog.AreFilteredEventsEnabled() then
                    return "bad_filter_flag"
                end
                if C_CombatLog.GetMessageLimit() ~= 10 then
                    return "bad_limit"
                end
                if not C_CombatLogSecure.CreateCombatLogMessage("created", 0.1, 0.2, 0.3, nil) then
                    return "create_failed"
                end
                if C_CombatLog._state.createdMessages[1].message ~= "created" then
                    return "bad_created_message"
                end
                CombatLogSetCurrentEntry(5)
                if CombatLogGetCurrentEntry() ~= 5 then
                    return "bad_legacy_current_entry"
                end
                if not CombatLogAdvanceEntry(2) or CombatLogGetCurrentEntry() ~= 7 then
                    return "bad_legacy_advance"
                end
                if not CombatLogAddFilter("anything") then
                    return "bad_legacy_filter"
                end
                if not CombatLogResetFilter() then
                    return "bad_legacy_reset"
                end
                if not CombatLog_Object_IsA(0x21, 0x01) or CombatLog_Object_IsA(0x20, 0x01) then
                    return "bad_legacy_object_match"
                end
                C_CombatLog.ClearEntries()
                if C_CombatLog.GetEntryCount() ~= 0 or C_CombatLog.ShouldShowCurrentEntry() then
                    return "bad_clear"
                end
                if C_CombatLogSecure.SeekToNewestEntry() or C_CombatLogSecure.SeekToPreviousEntry() then
                    return "bad_empty_seek"
                end
                return "ok"
                "#,
            )
            .expect("combat log probe should run");

        assert_eq!(result, "ok");
    }
}
