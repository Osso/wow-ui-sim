pub(super) use sim_social::lua_api::globals::missing_surface::character_select::register_character_select_surface;
#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn character_select_globals_setters_store_expected_flags_and_names() {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.set_screen_mode(crate::screen::ScreenKind::CharacterSelect);
        let (initialized, in_character_select, model_name, map_scene_name): (
            bool,
            bool,
            String,
            String,
        ) = env
            .eval(
                r#"
                InitializeCharacterScreenData()
                SetInCharacterSelect()
                SetCharSelectModelFrame("ModelFFX")
                SetCharSelectMapSceneFrame("MapScene")
                return __wow_character_screen_initialized,
                       __wow_in_character_select,
                       __wow_char_select_model_frame_name,
                       __wow_char_select_map_scene_frame_name
                "#,
            )
            .expect("character select globals should be stored");

        assert!(initialized);
        assert!(in_character_select);
        assert_eq!(model_name, "ModelFFX");
        assert_eq!(map_scene_name, "MapScene");
    }
}
