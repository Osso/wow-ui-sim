//! Temporary camera defaults for profiles that still need shims.

const CAMERA_TUTORIAL_DEFAULTS_LUA: &str = r#"
if GetCameraFOVDefaults == nil then
  function GetCameraFOVDefaults()
    return 0, 30, 110
  end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec(CAMERA_TUTORIAL_DEFAULTS_LUA)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn the_camera_view_has_its_default_limits() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let limits: (f64, f64, f64) = env
            .eval("return GetCameraFOVDefaults()")
            .expect("camera limits");
        assert_eq!(limits, (0.0, 30.0, 110.0));
    }
}
