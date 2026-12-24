//! Temporary client/build/realm defaults for startup compatibility.
//!
//! These globals describe simulated client identity and account expansion state.
//! They are compatibility defaults until the simulator has a real client/session
//! metadata model.

/// `GetClassicExpansionLevel` and its two comparisons. Classic clients report
/// their own expansion (Wrath 2, Mists 4, Era and Anniversary 0: the loaded data
/// is 1.15.9 Vanilla). Forever 0: same source as `GetExpansionLevel` (clean-room
/// request 139). Retail and PTR keep 10: no source gives their value.
pub(crate) const CLASSIC_EXPANSION_LEVEL: f64 = {
    let profile = crate::client_profile::ACTIVE;
    if profile.uses_retail_model() {
        10.0
    } else {
        profile.current_expansion_level() as f64
    }
};

/// Wrath has no display export; the other clients answer from their own records.
#[cfg(feature = "client-wrath")]
const WRATH_EXPANSION_DISPLAY_LUA: &str = r#"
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
"#;

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const LEGACY_OBSERVATION_DEFAULTS_LUA: &str = r#"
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

"#;

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const CLIENT_IDENTITY_DEFAULTS_LUA: &str = r#"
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
    return __WOW_EXPANSION_LEVEL__
  end
end

if GetMaxPlayerLevel == nil then
  function GetMaxPlayerLevel()
    return __WOW_MAX_PLAYER_LEVEL__
  end
end

if GetMaxLevelForExpansionLevel == nil then
  local caps = { __WOW_EXPANSION_LEVEL_CAPS__ }
  function GetMaxLevelForExpansionLevel(expansion_level)
    return caps[expansion_level] or GetMaxPlayerLevel()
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

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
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

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
fn apply_legacy_identity_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    let code = CLIENT_IDENTITY_DEFAULTS_LUA
        .replace(
            "__WOW_CLIENT_DISPLAY_EXPANSION_LEVEL__",
            &crate::client_profile::CLIENT_DISPLAY_EXPANSION_LEVEL.to_string(),
        )
        .replace(
            "__WOW_EXPANSION_LEVEL__",
            &crate::client_profile::ACTIVE
                .current_expansion_level()
                .to_string(),
        )
        .replace(
            "__WOW_MAX_PLAYER_LEVEL__",
            &crate::client_profile::DEFAULT_MAX_PLAYER_LEVEL.to_string(),
        )
        .replace("__WOW_EXPANSION_LEVEL_CAPS__", &expansion_level_caps_lua());
    lua.exec(&code)?;
    lua.exec(CLIENT_IDENTITY_ACCOUNT_DEFAULTS_LUA)?;
    lua.exec(LEGACY_OBSERVATION_DEFAULTS_LUA)?;
    #[cfg(feature = "client-wrath")]
    lua.exec(WRATH_EXPANSION_DISPLAY_LUA)?;
    Ok(())
}

/// Fields of a Lua table: expansion level to player level cap.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
fn expansion_level_caps_lua() -> String {
    crate::client_profile::EXPANSION_LEVEL_CAPS
        .iter()
        .map(|(expansion, cap)| format!("[{expansion}] = {cap},"))
        .collect()
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const LEGACY_TIME_PLAYED_DEFAULT: &str = r#"
if RequestTimePlayed == nil then
  function RequestTimePlayed() end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    apply_legacy_identity_defaults(lua)?;
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    lua.exec(LEGACY_TIME_PLAYED_DEFAULT)?;
    lua.exec(CLIENT_INFO_DEFAULTS_LUA)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    non_mists_client_identity_fixture! {
    const CLIENT_INFO_PROBE: &str = r#"
                local version, build, date, interface = GetBuildInfo()
                if version ~= "__VERSION__" or build ~= "__BUILD__" or date ~= "__DATE__" or interface ~= __INTERFACE__ then
                  return "build"
                end
                if GetRealmName() ~= "SimulatedRealm" or GetNormalizedRealmName() ~= "SimulatedRealm" then return "realm" end
                if GetRealmID() ~= __REALM_ID__ then return "realm_id" end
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
                if GetAccountExpansionLevel() ~= __EXPANSION__ then return "account_expansion" end
                if GetMaxPlayerLevel() ~= __PLAYER_CAP__ then return "max_player_level" end
                if GetMaxLevelForExpansionLevel(0) ~= 60 then return "max_level" end
                if GetMaxLevelForPlayerExpansion() ~= GetMaxPlayerLevel() then return "player_max_level" end
                if PartialPlayTime() ~= false then return "partial_play_time" end
                if NoPlayTime() ~= false then return "no_play_time" end
                if GetBillingTimeRested() ~= 0 then return "billing_rested" end
                if GetReleaseTimeRemaining() ~= 0 then return "release_time" end
                if GetFileStreamingStatus() ~= 0 or GetBackgroundLoadingStatus() ~= 0 then return "streaming_status" end
                if GetWebTicket() ~= nil then return "web_ticket" end
                return "ok"
"#;

    /// Retail and Forever read the supplied account-type model (39619d4f1e,
    /// INFERRED R88fw), which returns no remaining time outside a trial.
    fn expected_trial_remaining() -> &'static str {
        if cfg!(any(feature = "retail-12-1-5", feature = "client-wowforever")) {
            "nil"
        } else {
            "0"
        }
    }

    fn expected_player_cap() -> &'static str {
        if cfg!(any(feature = "retail-12-1-5", feature = "client-mists")) {
            "90"
        } else if cfg!(any(
            feature = "client-era",
            feature = "client-anniversary",
            feature = "client-wowforever"
        )) {
            "60"
        } else {
            "80"
        }
    }

    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    #[test]
    fn realm_id_tracks_supplied_and_cleared_observations() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        env.exec(r#"
            A_Admin.SetGlobalObservations('{"nativeRealmId":672}')
            assert(GetRealmID() == 672)
            A_Admin.SetGlobalObservations('{}')
            assert(GetRealmID() == 0)
        "#).unwrap();
    }

    fn client_info_probe() -> String {
        let (version, build) = crate::client_profile::client_identity().unwrap();
        let expansion = crate::client_profile::ACTIVE.current_expansion_level().to_string();
        let modeled_realm = cfg!(any(feature = "client-retail", feature = "client-wowforever"));
        CLIENT_INFO_PROBE
            .replace("__VERSION__", &version)
            .replace("__BUILD__", &build)
            .replace("__DATE__", crate::client_profile::CLIENT_BUILD_DATE)
            .replace(
                "__INTERFACE__",
                &crate::client_profile::CLIENT_INTERFACE.to_string(),
            )
            .replace("__EXPANSION__", &expansion)
            .replace("__TRIAL_REMAINING__", expected_trial_remaining())
            .replace("__REALM_ID__", if modeled_realm { "0" } else { "1" })
            .replace("__DISPLAY_EXPANSION__", &crate::client_profile::CLIENT_DISPLAY_EXPANSION_LEVEL.to_string())
            .replace("__PLAYER_CAP__", expected_player_cap())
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
