//! Temporary possess-slot info defaults.
//!
//! Retail and Forever use the supplied-slot model in `globals::real::vehicle_possession`.
//! Preserve the historical fallback on other profiles.

const POSSESS_INFO_DEFAULTS_LUA: &str = r#"
if GetPossessInfo == nil then
  function GetPossessInfo(_index)
    return nil, nil, false
  end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        lua.exec(POSSESS_INFO_DEFAULTS_LUA)?;
    }
    Ok(())
}

// Retail and Forever publish the supplied-slot Rust GetPossessInfo (c58a87bd4b).
#[cfg(all(
    test,
    not(any(feature = "client-retail", feature = "client-wowforever"))
))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn installs_possess_info_default() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(
                r#"
                local texture, count, enabled = GetPossessInfo(1)
                if texture ~= nil or count ~= nil or enabled ~= false then return "shape" end
                return "ok"
                "#,
            )
            .expect("GetPossessInfo probe should run");

        assert_eq!(result, "ok");
    }
}
