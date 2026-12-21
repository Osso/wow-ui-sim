//! Temporary `C_UnitAuras` compatibility surface.
//!
//! Aura lookup and blocked-aura/provider-switch state are Rust-backed in
//! `globals::auras`. Private warning placement is owned by
//! `c_api::private_aura_anchors`.

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const UNIT_AURAS_STATE_LUA: &str = r#"
if type(C_UnitAuras) ~= "table" then
    C_UnitAuras = {}
end

local unitAurasRegistry = debug.getregistry()
local groupBuffVisualAlertsKey = "__wow_C_UnitAuras_groupBuffVisualAlerts"
local hiddenGroupBuffsKey = "__wow_C_UnitAuras_hiddenGroupBuffs"

if modernGroupBuffSettings then
    if type(unitAurasRegistry[groupBuffVisualAlertsKey]) ~= "table" then
        unitAurasRegistry[groupBuffVisualAlertsKey] = {}
    end
    if rawget(C_UnitAuras, "GetGroupBuffVisualAlerts") == nil then
        function C_UnitAuras.GetGroupBuffVisualAlerts()
            return unitAurasRegistry[groupBuffVisualAlertsKey]
        end
    end
    if rawget(C_UnitAuras, "SetGroupBuffVisualAlerts") == nil then
        function C_UnitAuras.SetGroupBuffVisualAlerts(alerts)
            unitAurasRegistry[groupBuffVisualAlertsKey] = type(alerts) == "table" and alerts or {}
        end
    end
end

if hiddenGroupBuffRead then
    if type(unitAurasRegistry[hiddenGroupBuffsKey]) ~= "table" then
        unitAurasRegistry[hiddenGroupBuffsKey] = {}
    end
    if rawget(C_UnitAuras, "GetHiddenGroupBuffs") == nil then
        function C_UnitAuras.GetHiddenGroupBuffs()
            return unitAurasRegistry[hiddenGroupBuffsKey]
        end
    end
    if modernGroupBuffSettings and rawget(C_UnitAuras, "SetHiddenGroupBuffs") == nil then
        function C_UnitAuras.SetHiddenGroupBuffs(hiddenBuffs)
            unitAurasRegistry[hiddenGroupBuffsKey] = type(hiddenBuffs) == "table" and hiddenBuffs or {}
        end
    end
end
"#;

pub(crate) fn apply_bootstrap(_lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    {
        let modern = cfg!(feature = "retail-12-1-0");
        let hidden_read = cfg!(any(
            feature = "retail-12-1-0",
            feature = "client-wowforever"
        ));
        _lua.exec(&format!(
            "local modernGroupBuffSettings = {modern}\nlocal hiddenGroupBuffRead = {hidden_read}\n{UNIT_AURAS_STATE_LUA}"
        ))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn installs_private_warning_text_anchor_without_replacing_aura_state() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(PRIVATE_WARNING_ANCHOR_PROBE)
            .expect("unit aura compatibility probe should run");

        assert_eq!(result, "ok");
    }

    const PRIVATE_WARNING_ANCHOR_PROBE: &str = r#"
                if type(C_UnitAuras.SetPrivateWarningTextAnchor) ~= "function" then
                    return "missing_warning_anchor"
                end
                if type(C_UnitAuras.AddBlockedAura) ~= "function" then
                    return "missing_blocked_aura"
                end
                local registry = debug.getregistry()
                if type(registry.__wow_C_UnitAuras_blockedAuras) ~= "table" then
                    return "missing_blocked_state"
                end
                if registry.__wow_C_UnitAuras_providerSwitched ~= false then
                    return "bad_provider_state"
                end
                local parent = CreateFrame("Frame")
                C_UnitAuras.SetPrivateWarningTextAnchor(parent, {
                    point = "TOP", relativeTo = parent, relativePoint = "TOP",
                    offsetX = 1, offsetY = 2,
                })
                return "ok"
                "#;
}
