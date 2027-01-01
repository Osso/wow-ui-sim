pub(super) use sim_social::lua_api::globals::missing_surface::encounter_warnings::register_encounter_warnings_surface;
#[cfg(all(test, not(feature = "encounter-warning-previews")))]
mod tests {
    use super::*;
    use crate::lua_api::WowLuaEnv;
    use rilua::LuaApiMut;

    #[test]
    fn edit_mode_warning_info_has_preview_shape() {
        let env = WowLuaEnv::new().expect("env");
        {
            let mut lua = env.rilua_mut();
            let state = lua.state_mut();
            register_encounter_warnings_surface(state).expect("register surface");
        }

        let (text, r, should_show): (String, f64, bool) = env
            .eval(
                r#"
                local info = C_EncounterWarnings.GetEditModeWarningInfo(3)
                local r = info.color:GetRGB()
                return info.text, r, info.shouldShowWarning
                "#,
            )
            .expect("warning info");

        assert_eq!(text, "Critical Encounter Warning");
        assert_eq!(r, 1.0);
        assert!(should_show);
    }
}
