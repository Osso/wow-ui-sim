pub(crate) use sim_social::lua_api::globals::real::glue_vas_lock::update_registration;
#[cfg(all(test, not(feature = "client-wrath")))]
mod tests {
    use crate::lua_api::WowLuaEnv;
    use crate::screen::ScreenKind;

    #[test]
    fn character_list_rows_can_ask_for_a_vas_lock_on_glue_screens_only() {
        let env = WowLuaEnv::new().unwrap();
        env.set_screen_mode(ScreenKind::CharacterSelect);
        env.exec("assert(IsCharacterVASLocked(GetCharacterGUID(1)) == false)")
            .unwrap();
        env.set_screen_mode(ScreenKind::Game);
        env.exec("assert(IsCharacterVASLocked == nil)").unwrap();
    }
}
