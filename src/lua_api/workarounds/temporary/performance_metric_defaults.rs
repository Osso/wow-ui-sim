//! Temporary compatibility defaults for profiling globals without a modeled consumer.

const PROTOCOL_LABEL_DEFAULT_LUA: &str = r#"
MAINMENUBAR_COMMUNICATION_PROTOCOL_LABEL = MAINMENUBAR_COMMUNICATION_PROTOCOL_LABEL or "Protocol: %s (home) %s (world)"
"#;

// The other clients: `globals::real::performance_observations`.
#[cfg(not(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    classic_client_api
)))]
const PERFORMANCE_METRIC_DEFAULTS_LUA: &str = r#"
if GetFrameCPUUsage == nil then
  function GetFrameCPUUsage(_frame, _includeChildren)
    return 0, 0
  end
end


if GetDownloadedPercentage == nil then
  function GetDownloadedPercentage()
    return 1
  end
end

if GetMovieDownloadProgress == nil then
  function GetMovieDownloadProgress(_movieID)
    return false, 0, 0
  end
end
"#;

#[cfg(not(feature = "retail-12-1-5"))]
const PROTOCOL_TYPES_DEFAULT_LUA: &str = r#"
if GetProtocolTypes == nil then
  function GetProtocolTypes()
    return 1, 1
  end
end
"#;

#[cfg(not(feature = "retail-12-0-7"))]
const LEGACY_PROFILING_DEFAULTS_LUA: &str = r#"
if GetEventCPUUsage == nil then
  function GetEventCPUUsage(_event)
    return 0
  end
end

if GetFunctionCPUUsage == nil then
  function GetFunctionCPUUsage(_fn, _includeSubroutines)
    return 0, 0
  end
end

if GetScriptCPUUsage == nil then
  function GetScriptCPUUsage(_frame, _script, _includeChildren)
    return 0, 0
  end
end

"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec(PROTOCOL_LABEL_DEFAULT_LUA)?;
    #[cfg(not(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        classic_client_api
    )))]
    lua.exec(PERFORMANCE_METRIC_DEFAULTS_LUA)?;
    #[cfg(not(feature = "retail-12-1-5"))]
    lua.exec(PROTOCOL_TYPES_DEFAULT_LUA)?;
    #[cfg(not(feature = "retail-12-0-7"))]
    lua.exec(LEGACY_PROFILING_DEFAULTS_LUA)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    use crate::lua_api::WowLuaEnv;

    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    const PERFORMANCE_METRIC_DEFAULTS_PROBE_LUA: &str = r#"
        local frame, children = GetFrameCPUUsage(UIParent, true)
        if frame ~= 0 or children ~= 0 then return "frame_cpu" end
        if GetEventCPUUsage("PLAYER_LOGIN") ~= 0 then return "event_cpu" end
        local fnUsage, fnSubroutines = GetFunctionCPUUsage(function() end, true)
        if fnUsage ~= 0 or fnSubroutines ~= 0 then return "function_cpu" end
        local scriptUsage, scriptChildren = GetScriptCPUUsage(UIParent, "OnShow", true)
        if scriptUsage ~= 0 or select('#', GetScriptCPUUsage(UIParent, "OnShow", true)) ~= ExpectedScriptArity then return "script_cpu" end
        if GetDownloadedPercentage() ~= 1 then return "downloaded" end
        local inProgress, downloaded, total = GetMovieDownloadProgress(1)
        if inProgress or downloaded ~= 0 or total ~= 0 then return "movie_download" end
        local protocolHome, protocolWorld = GetProtocolTypes()
        if protocolHome ~= ExpectedProtocolType or protocolWorld ~= ExpectedProtocolType then return "protocol_types" end
        if type(MAINMENUBAR_COMMUNICATION_PROTOCOL_LABEL) ~= "string" then return "protocol_label" end
        return "ok"
        "#;

    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    #[test]
    fn installs_performance_metric_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let script_arity = if cfg!(feature = "retail-12-0-7") {
            1
        } else {
            2
        };
        let protocol_type = if cfg!(all(feature = "client-retail", feature = "retail-12-1-5")) {
            0
        } else {
            1
        };
        env.exec(&format!(
            "ExpectedScriptArity = {script_arity}; ExpectedProtocolType = {protocol_type}"
        ))
        .expect("set profile-specific script metric arity");
        let result: String = env
            .eval(PERFORMANCE_METRIC_DEFAULTS_PROBE_LUA)
            .expect("performance metric defaults probe should run");
        assert_eq!(result, "ok");
    }
}
