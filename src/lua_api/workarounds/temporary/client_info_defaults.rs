//! Temporary client/build/realm defaults for startup compatibility.
//!
//! These globals describe simulated client identity and account expansion state.
//! They are compatibility defaults until the simulator has a real client/session
//! metadata model.
//!
//! Mists uses this fallback because no modeled client/session metadata source
//! supplies its display-expansion level. Native value 4 is VERIFIED for 5.5.4.70631
//! only (R88ao). Remove the Mists branch when profile-scoped metadata supplies
//! this value from verified Mists inputs.

/// Selected Era/Anniversary caches are 1.15.9.70003 and route [Game] to Vanilla.
/// Their documented ExpansionLevel.None is 0, not the shared War Within value.
/// Other profiles retain their existing compatibility policy; Forever's separate
/// modeled current expansion identity remains 0.
pub(crate) const CLASSIC_EXPANSION_LEVEL: f64 = match crate::client_profile::ACTIVE {
    crate::client_profile::ClientProfile::Era
    | crate::client_profile::ClientProfile::Anniversary => 0.0,
    _ => 10.0,
};

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const LEGACY_OBSERVATION_DEFAULTS_LUA: &str = r#"
if GetExpansionDisplayInfo == nil then
  function GetExpansionDisplayInfo(_expansionLevel, _desiredReleaseType)
    return {
      logo = 0,
      banner = "",
      features = {},
      highResBackgroundID = 0,
      lowResBackgroundID = 0,
      textureKit = "",
      glueAmbianceSoundKit = nil,
      glueMusicSoundKit = nil,
      glueCreditsSoundKit = nil,
    }
  end
end

if GetUpgradeExpansionLevel == nil then
  function GetUpgradeExpansionLevel()
    return 80
  end
end

if IsAccountSecured == nil then
  function IsAccountSecured()
    return true
  end
end

if PartialPlayTime == nil then
  function PartialPlayTime()
    return false
  end
end

if NoPlayTime == nil then
  function NoPlayTime()
    return false
  end
end

if GetBillingTimeRested == nil then
  function GetBillingTimeRested()
    return 0
  end
end

if GetFileStreamingStatus == nil then
  function GetFileStreamingStatus()
    return 0
  end
end

if GetBackgroundLoadingStatus == nil then
  function GetBackgroundLoadingStatus()
    return 0
  end
end

"#;

const CLIENT_INFO_DEFAULTS_LUA: &str = r#"
if GetRealmID == nil then
  function GetRealmID()
    return 1
  end
end

if GetGraphicsAPIs == nil then
  function GetGraphicsAPIs()
    return "D3D12", "D3D11"
  end
end

if GetReleaseTimeRemaining == nil then
  function GetReleaseTimeRemaining()
    return 0
  end
end

if GetWebTicket == nil then
  function GetWebTicket()
    return nil
  end
end
"#;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const CLIENT_IDENTITY_DEFAULTS_LUA: &str = r#"
if GetBuildInfo == nil then
  function GetBuildInfo()
    return "__WOW_CLIENT_VERSION__", "__WOW_CLIENT_BUILD__", "__WOW_CLIENT_DATE__", __WOW_CLIENT_INTERFACE__, "", " "
  end
end

if GetExpansionLevel == nil then
  function GetExpansionLevel()
    return __WOW_EXPANSION_LEVEL__
  end
end

if GetClientDisplayExpansionLevel == nil then
  function GetClientDisplayExpansionLevel()
    return __WOW_CLIENT_DISPLAY_EXPANSION_LEVEL__
  end
end

if GetAccountExpansionLevel == nil then
  function GetAccountExpansionLevel()
    return GetClientDisplayExpansionLevel()
  end
end

if GetMaxPlayerLevel == nil then
  function GetMaxPlayerLevel()
    return 80
  end
end

if GetMaxLevelForExpansionLevel == nil then
  function GetMaxLevelForExpansionLevel(_expansion_level)
    return GetMaxPlayerLevel()
  end
end

if GetMaxLevelForPlayerExpansion == nil then
  function GetMaxLevelForPlayerExpansion()
    return GetMaxLevelForExpansionLevel(GetAccountExpansionLevel())
  end
end

if IsMacClient == nil then
  function IsMacClient()
    return false
  end
end

if IsWindowsClient == nil then
  function IsWindowsClient()
    return false
  end
end
"#;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const CLIENT_IDENTITY_ACCOUNT_DEFAULTS_LUA: &str = r#"
if GetRealmName == nil then
  function GetRealmName() return "SimulatedRealm" end
end
if GetNormalizedRealmName == nil then
  function GetNormalizedRealmName() return "SimulatedRealm" end
end
if IsExpansionTrial == nil then
  function IsExpansionTrial() return false end
end
if GetExpansionTrialInfo == nil then
  function GetExpansionTrialInfo() return false, 0 end
end
if IsTrialAccount == nil then
  function IsTrialAccount() return false end
end
if IsRestrictedAccount == nil then
  function IsRestrictedAccount() return false end
end
if IsVeteranTrialAccount == nil then
  function IsVeteranTrialAccount() return false end
end
"#;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
fn apply_legacy_identity_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    let (version, build) = crate::client_profile::client_identity()?;
    let code = CLIENT_IDENTITY_DEFAULTS_LUA
        .replace("__WOW_CLIENT_VERSION__", &version)
        .replace("__WOW_CLIENT_BUILD__", &build)
        .replace(
            "__WOW_CLIENT_DATE__",
            crate::client_profile::CLIENT_BUILD_DATE,
        )
        .replace(
            "__WOW_CLIENT_INTERFACE__",
            &crate::client_profile::CLIENT_INTERFACE.to_string(),
        )
        .replace(
            "__WOW_CLIENT_DISPLAY_EXPANSION_LEVEL__",
            &crate::client_profile::CLIENT_DISPLAY_EXPANSION_LEVEL.to_string(),
        )
        .replace(
            "__WOW_EXPANSION_LEVEL__",
            &crate::client_profile::ACTIVE.expansion_level().to_string(),
        );
    lua.exec(&code)?;
    lua.exec(CLIENT_IDENTITY_ACCOUNT_DEFAULTS_LUA)?;
    lua.exec(LEGACY_OBSERVATION_DEFAULTS_LUA)?;
    Ok(())
}

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const LEGACY_TIME_PLAYED_DEFAULT: &str = r#"
if RequestTimePlayed == nil then
  function RequestTimePlayed() end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    apply_legacy_identity_defaults(lua)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    lua.exec(LEGACY_TIME_PLAYED_DEFAULT)?;
    lua.exec(CLIENT_INFO_DEFAULTS_LUA)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    non_mists_client_identity_fixture! {
    const CLIENT_INFO_PROBE: &str = r#"
                local version, build, date, interface = GetBuildInfo()
                if version ~= "__VERSION__" or build ~= "__BUILD__" or date ~= "Jun 17 2026" or interface ~= __INTERFACE__ then
                  return "build"
                end
                if GetRealmName() ~= "SimulatedRealm" or GetNormalizedRealmName() ~= "SimulatedRealm" then return "realm" end
                if GetRealmID() ~= __REALM_ID__ then return "realm_id" end
                if __REALM_TRANSITION__ then
                  A_Admin.SetGlobalObservations('{"nativeRealmId":672}')
                  if GetRealmID() ~= 672 then return "realm_id_supplied" end
                  A_Admin.SetGlobalObservations('{}')
                  if GetRealmID() ~= __REALM_ID__ then return "realm_id_restored" end
                end
                if GetExpansionLevel() ~= __EXPANSION__ then return "expansion" end
                if GetUpgradeExpansionLevel() ~= 80 then return "upgrade_expansion" end
                if IsExpansionTrial() ~= false then return "expansion_trial" end
                local isExpansionTrial, expansionTrialRemaining = GetExpansionTrialInfo()
                if isExpansionTrial ~= false or expansionTrialRemaining ~= __TRIAL_REMAINING__ then return "expansion_trial_info" end
                if IsTrialAccount() ~= false or IsRestrictedAccount() ~= false then return "account_restrictions" end
                if IsVeteranTrialAccount() ~= false or IsAccountSecured() ~= true then return "account_status" end
                if IsMacClient() ~= false or IsWindowsClient() ~= false then return "platform" end
                local primaryGraphicsApi, fallbackGraphicsApi = GetGraphicsAPIs()
                if primaryGraphicsApi ~= __GRAPHICS_PRIMARY__ or fallbackGraphicsApi ~= __GRAPHICS_SECONDARY__ then return "graphics_api" end
                if not pcall(RequestTimePlayed) then return "time_played" end
                if GetClientDisplayExpansionLevel() ~= __DISPLAY_EXPANSION__ then return "client_expansion" end
                if GetAccountExpansionLevel() ~= __DISPLAY_EXPANSION__ then return "account_expansion" end
                if GetMaxPlayerLevel() ~= __PLAYER_CAP__ then return "max_player_level" end
                if GetMaxLevelForExpansionLevel(0) ~= __EXPANSION0_MAX__ then return "max_level" end
                if GetMaxLevelForPlayerExpansion() ~= GetMaxPlayerLevel() then return "player_max_level" end
                if PartialPlayTime() ~= false then return "partial_play_time" end
                if NoPlayTime() ~= false then return "no_play_time" end
                if GetBillingTimeRested() ~= 0 then return "billing_rested" end
                if GetReleaseTimeRemaining() ~= 0 then return "release_time" end
                local info = GetExpansionDisplayInfo(10)
                if type(info) ~= "table" or info.textureKit ~= "" or type(info.features) ~= "table" then return "display_info" end
                if GetFileStreamingStatus() ~= 0 or GetBackgroundLoadingStatus() ~= 0 then return "streaming_status" end
                if GetWebTicket() ~= nil then return "web_ticket" end
                return "ok"
"#;

    /// Retail and Forever read the supplied account-type model (39619d4f1e,
    /// INFERRED R88fw), which returns no remaining time outside a trial.
    fn expected_trial_remaining() -> &'static str {
        if cfg!(any(
            feature = "client-retail",
            feature = "client-wowforever"
        )) {
            "nil"
        } else {
            "0"
        }
    }

    /// Retail and Forever answer per-expansion caps from the Rust client model
    /// (d1bdbb7f54; EXPANSION_LEVEL_CAPS gives Classic, expansion 0, cap 60).
    fn expected_expansion0_max() -> &'static str {
        if cfg!(any(
            feature = "client-retail",
            feature = "client-wowforever"
        )) {
            "60"
        } else {
            "GetMaxPlayerLevel()"
        }
    }

    /// Retail and Forever answer GetRealmID from the modeled native realm
    /// (global_observations.native_realm_id, default 0); other profiles keep
    /// the temporary Lua fallback above, which returns 1.
    fn expected_realm_id() -> &'static str {
        if cfg!(any(
            feature = "client-retail",
            feature = "client-wowforever"
        )) {
            "0"
        } else {
            "1"
        }
    }

    /// Whether the probe may drive the modeled realm through supplied
    /// observations (Retail/Forever only); the Lua fallback ignores them.
    fn realm_id_transition() -> &'static str {
        if cfg!(any(
            feature = "client-retail",
            feature = "client-wowforever"
        )) {
            "true"
        } else {
            "false"
        }
    }

    fn client_info_probe() -> String {
        let (version, build) = crate::client_profile::client_identity().unwrap();
        let expansion = crate::client_profile::ACTIVE.expansion_level().to_string();
        CLIENT_INFO_PROBE
            .replace("__VERSION__", &version)
            .replace("__BUILD__", &build)
            .replace(
                "__INTERFACE__",
                &crate::client_profile::CLIENT_INTERFACE.to_string(),
            )
            .replace("__EXPANSION__", &expansion)
            .replace("__TRIAL_REMAINING__", expected_trial_remaining())
            .replace("__EXPANSION0_MAX__", expected_expansion0_max())
            .replace("__REALM_ID__", expected_realm_id())
            .replace("__REALM_TRANSITION__", realm_id_transition())
            .replace("__DISPLAY_EXPANSION__", if cfg!(feature = "client-retail") { "11" } else { "10" })
            .replace("__PLAYER_CAP__", if cfg!(feature = "client-retail") { "90" } else { "80" })
            // Retail supplies no native graphics API by default; Auto is the final choice.
            .replace("__GRAPHICS_PRIMARY__", if cfg!(feature = "client-retail") { "'Auto'" } else { "'D3D12'" })
            .replace("__GRAPHICS_SECONDARY__", if cfg!(feature = "client-retail") { "nil" } else { "'D3D11'" })
    }

    #[test]
    fn installs_client_info_defaults() {
        use crate::lua_api::WowLuaEnv;
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let result: String = env
            .eval(&client_info_probe())
            .expect("client info defaults probe should run");

        assert_eq!(result, "ok");
    }
    }
}
