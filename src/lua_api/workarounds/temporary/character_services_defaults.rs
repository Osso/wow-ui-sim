//! Temporary `C_CharacterServices` service/display defaults.
//!
//! Active boost, class-trial, and queued-upgrade presence probes are state-backed
//! in Rust. These functions preserve the inert startup shape for remaining
//! service entitlement, VAS distribution and assignment gaps.

const CHARACTER_SERVICES_DEFAULTS_LUA: &str = r#"
C_CharacterServices = C_CharacterServices or __wow_namespace()

if rawget(C_CharacterServices, "HasRequiredServiceForCharacterUpgrade") == nil then
    function C_CharacterServices.HasRequiredServiceForCharacterUpgrade()
        return false
    end
end

if rawget(C_CharacterServices, "HasRequiredBoostForClassTrial") == nil then
    function C_CharacterServices.HasRequiredBoostForClassTrial()
        return false
    end
end

if rawget(C_CharacterServices, "GetVASDistributions") == nil then
    function C_CharacterServices.GetVASDistributions()
        return {}
    end
end

if rawget(C_CharacterServices, "GetCharacterServiceDisplayData") == nil then
    function C_CharacterServices.GetCharacterServiceDisplayData()
        return {
            boostLevel = 80,
            flowTitle = "Character Upgrade",
            popupInfo = {
                textureKit = "characterupdate",
            },
        }
    end
end

if rawget(C_CharacterServices, "AssignUpgradeDistribution") == nil then
    function C_CharacterServices.AssignUpgradeDistribution()
    end
end

if rawget(C_CharacterServices, "AssignPCTDistribution") == nil then
    function C_CharacterServices.AssignPCTDistribution()
    end
end

-- Live-region character-list discovery is still unmodeled.
if rawget(C_CharacterServices, "IsLiveRegionCharacterListEnabled") == nil then
    function C_CharacterServices.IsLiveRegionCharacterListEnabled()
        return false
    end
end
"#;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const LEGACY_LIVE_COPY_DEFAULTS_LUA: &str = r#"
for _, name in ipairs({
    "IsLiveRegionCharacterCopyEnabled",
    "IsLiveRegionAccountCopyEnabled",
    "IsLiveRegionKeyBindingsCopyEnabled",
}) do
    if rawget(C_CharacterServices, name) == nil then
        C_CharacterServices[name] = function()
            return false
        end
    end
end
"#;

#[cfg(not(feature = "client-retail"))]
const SERVICE_DISPLAY_DEFAULT_LUA: &str = r#"
if rawget(C_CharacterServices, "GetCharacterServiceDisplayInfo") == nil then
    function C_CharacterServices.GetCharacterServiceDisplayInfo()
        return {}
    end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec(CHARACTER_SERVICES_DEFAULTS_LUA)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    lua.exec(LEGACY_LIVE_COPY_DEFAULTS_LUA)?;
    #[cfg(not(feature = "client-retail"))]
    lua.exec(SERVICE_DISPLAY_DEFAULT_LUA)?;
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    ) {
        // User-approved, not native evidence: class-trial boosts are not modeled.
        lua.exec("function C_CharacterServices.IsTrialBoostEnabled() return false end")?;
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Ptr {
        // User-approved, not native evidence: no paid-transfer destinations until VAS transfers are modeled.
        lua.exec(
            "function C_CharacterServices.GetPaidCharacterTransferSuperDistrictDestinations() return {} end",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn installs_character_services_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: (bool, bool, i32, i32) = env
            .eval(
                r#"
                C_CharacterServices.AssignUpgradeDistribution()
                C_CharacterServices.AssignPCTDistribution()
                return C_CharacterServices.HasRequiredServiceForCharacterUpgrade(),
                       C_CharacterServices.HasRequiredBoostForClassTrial(),
                       #C_CharacterServices.GetCharacterServiceDisplayInfo(),
                       #C_CharacterServices.GetVASDistributions()
                "#,
            )
            .expect("character service defaults should be callable");

        assert_eq!(result, (false, false, 0, 0));
    }

    #[test]
    fn preserves_existing_character_services_provider() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            C_CharacterServices = C_CharacterServices or __wow_namespace()

            function C_CharacterServices.HasRequiredServiceForCharacterUpgrade()
                return true
            end

            function C_CharacterServices.GetCharacterServiceDisplayData()
                return { level = 70, flowTitle = "Existing", iconTextureKit = "existing" }
            end
            "#,
        )
        .expect("fixture should install existing character service provider");

        super::apply_bootstrap(&mut env.rilua_mut()).expect("workaround should apply");

        let result: (bool, i32, String, String) = env
            .eval(
                r#"
                local data = C_CharacterServices.GetCharacterServiceDisplayData()
                return C_CharacterServices.HasRequiredServiceForCharacterUpgrade(),
                       data.level,
                       data.flowTitle,
                       data.iconTextureKit
                "#,
            )
            .expect("existing character service provider should remain callable");

        assert_eq!(
            result,
            (true, 70, "Existing".to_string(), "existing".to_string())
        );
    }
}
