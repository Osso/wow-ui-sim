//! Temporary private-aura state surface.
//!
//! Private aura data uses the Lua compatibility store only on legacy profiles.
//! Anchor registration/placement belongs to c_api::private_aura_anchors;
//! callback lifecycle and authored dispatch belong to c_api::private_aura_callbacks.

const PRIVATE_AURA_STATE_LUA: &str = r#"
if type(C_UnitAuras) ~= "table" then C_UnitAuras = {} end
if type(C_UnitAurasPrivate) ~= "table" then C_UnitAurasPrivate = {} end
if type(C_UnitAurasPrivate._state) ~= "table" then C_UnitAurasPrivate._state = {} end
local C_UnitAurasPrivate = C_UnitAurasPrivate -- only secure code has the global later

if rawget(C_UnitAurasPrivate, "SetShowDispelTypeCallback") == nil then
    function C_UnitAurasPrivate.SetShowDispelTypeCallback(callback)
        C_UnitAurasPrivate._showDispelTypeCallback = callback
    end
end
"#;

// Legacy profiles retain the Lua-owned compatibility store.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const LEGACY_PRIVATE_AURA_DATA_LUA: &str = r#"
local C_UnitAurasPrivate = C_UnitAurasPrivate
local function PrivateAuraState()
    local state = C_UnitAurasPrivate._state
    if type(state.privateAurasByUnit) ~= "table" then
        state.privateAurasByUnit = {}
    end
    if type(state.auraDataByUnit) ~= "table" then
        state.auraDataByUnit = {}
    end
    return state
end

PrivateAuraState()

local function CopyPrivateAuraValue(value, seen)
    if type(value) ~= "table" then
        return value
    end
    seen = seen or {}
    if seen[value] ~= nil then
        return seen[value]
    end
    local copy = {}
    seen[value] = copy
    for key, nested in pairs(value) do
        copy[CopyPrivateAuraValue(key, seen)] = CopyPrivateAuraValue(nested, seen)
    end
    local mt = getmetatable(value)
    if mt ~= nil then
        setmetatable(copy, mt)
    end
    return copy
end

local function CopyPrivateAuraList(list)
    local copy = {}
    for index = 1, #(list or {}) do
        copy[index] = CopyPrivateAuraValue(list[index])
    end
    return copy
end

if rawget(C_UnitAurasPrivate, "GetAllPrivateAuras") == nil then
    function C_UnitAurasPrivate.GetAllPrivateAuras(unitToken)
        local state = PrivateAuraState()
        return CopyPrivateAuraList(state.privateAurasByUnit[tostring(unitToken or "")] or {})
    end
end

if rawget(C_UnitAurasPrivate, "GetAuraDataByAuraInstanceIDPrivate") == nil then
    function C_UnitAurasPrivate.GetAuraDataByAuraInstanceIDPrivate(unitToken, auraInstanceID)
        local state = PrivateAuraState()
        local byUnit = state.auraDataByUnit[tostring(unitToken or "")]
        if type(byUnit) ~= "table" then
            return nil
        end
        local aura = byUnit[auraInstanceID]
        if aura == nil and auraInstanceID ~= nil then
            aura = byUnit[tonumber(auraInstanceID)]
        end
        if aura == nil then
            return nil
        end
        return CopyPrivateAuraValue(aura)
    end
end
"#;

// Retail, PTR and Forever do not have the public trigger.
#[cfg(not(modern_retail_api))]
const SHOW_DISPEL_TYPE_TRIGGER_LUA: &str = r#"
local C_UnitAurasPrivate = C_UnitAurasPrivate
if rawget(C_UnitAuras, "TriggerPrivateAuraShowDispelType") == nil then
    function C_UnitAuras.TriggerPrivateAuraShowDispelType(showDispelType)
        local state = C_UnitAurasPrivate._state
        state.lastShowDispelType = showDispelType
        local callback = C_UnitAurasPrivate._showDispelTypeCallback
        if callback ~= nil then
            callback:Invoke(showDispelType)
        end
    end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec(PRIVATE_AURA_STATE_LUA)?;
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    lua.exec(LEGACY_PRIVATE_AURA_DATA_LUA)?;
    #[cfg(not(modern_retail_api))]
    lua.exec(SHOW_DISPEL_TYPE_TRIGGER_LUA)?;
    Ok(())
}

#[cfg(all(
    test,
    not(any(feature = "retail-12-1-5", feature = "client-wowforever"))
))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    const PRIVATE_AURA_STATE_PROBE: &str = r#"
                local addedID, removedID, dispel, updateSpell
                private.SetPrivateAuraAnchorAddedCallback(function(anchor)
                    addedID = anchor.anchorID
                    anchor.unitToken = "mutated"
                end)
                private.SetPrivateAuraAnchorRemovedCallback(function(anchorID)
                    removedID = anchorID
                end)
                local anchorID = C_UnitAuras.AddPrivateAuraAnchor({
                    unitToken = "player",
                    auraIndex = 1,
                    parent = CreateFrame("Frame"),
                })
                if anchorID ~= 1 or addedID ~= 1 then
                    return "bad_anchor_add"
                end
                local anchors = private.GetPrivateAuraAnchors("player")
                if #anchors ~= 1 or anchors[1].unitToken ~= "player" then
                    return "bad_anchor_copy"
                end
                anchors[1].unitToken = "mutated"
                if private.GetPrivateAuraAnchors("player")[1].unitToken ~= "player" then
                    return "leaked_anchor_copy"
                end
                if select('#', C_UnitAuras.RemovePrivateAuraAnchor(anchorID)) ~= 0 or removedID ~= anchorID then
                    return "bad_anchor_remove"
                end
                local warning = CreateFrame("Frame")
                private.SetPrivateWarningTextFrame(warning)
                if C_UnitAurasPrivate._state.warningTextFrame ~= warning then
                    return "bad_warning_frame"
                end
                if rawget(C_UnitAuras, "TriggerPrivateAuraShowDispelType") ~= nil then
                    C_UnitAurasPrivate.SetShowDispelTypeCallback(C_FunctionContainers.CreateCallback(function(value)
                        dispel = value
                    end))
                    C_UnitAuras.TriggerPrivateAuraShowDispelType(true)
                    if dispel ~= true or C_UnitAurasPrivate._state.lastShowDispelType ~= true then
                        return "bad_dispel"
                    end
                end
                private.AddPrivateAuraUpdateCallback("player", C_FunctionContainers.CreateCallback(function(info)
                    updateSpell = info.spellID
                    info.spellID = 0
                end))
                local fired = A_Admin.TriggerPrivateAuraUpdate("player", { name = "source" }, { spellID = 123 })
                if fired ~= 1 or updateSpell ~= 123 then
                    return "bad_update"
                end
                C_UnitAurasPrivate._state.privateAurasByUnit.player = {
                    { auraInstanceID = 7, spellID = 321 },
                }
                local privateAuras = private.GetAllPrivateAuras("player")
                privateAuras[1].spellID = 0
                if private.GetAllPrivateAuras("player")[1].spellID ~= 321 then
                    return "bad_private_aura_copy"
                end
                C_UnitAurasPrivate._state.auraDataByUnit.player = {
                    [7] = { auraInstanceID = 7, spellID = 456 },
                }
                local aura = private.GetAuraDataByAuraInstanceIDPrivate("player", "7")
                aura.spellID = 0
                if private.GetAuraDataByAuraInstanceIDPrivate("player", 7).spellID ~= 456 then
                    return "bad_aura_data_copy"
                end
                return "ok"
                "#;

    #[test]
    fn installs_private_aura_state_and_callbacks() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let private_namespace = if cfg!(feature = "client-wrath") {
            "C_UnitAurasPrivate"
        } else {
            "__secureenv.C_UnitAurasPrivate"
        };
        let script = format!(
            "local C_UnitAurasPrivate = {private_namespace}\nlocal private = C_UnitAurasPrivate\n{}",
            PRIVATE_AURA_STATE_PROBE
        );
        let result: String = env.eval(&script).expect("private aura probe should run");
        assert_eq!(result, "ok");
    }
}
