//! `Enum` tables that the client has only on the login and character screens, or only in the
//! game (`docs/specs/documented-globals.md`).
//!
//! Native has one Lua state per screen kind. We have one state that can change its screen, so
//! the tables of the other screen kind wait in the registry.

#[cfg(test)]
use crate::client_profile::ACTIVE;
#[cfg(test)]
use crate::client_profile::ClientProfile;
#[cfg(test)]
use crate::screen::ScreenKind;
#[cfg(test)]
use sim_system::lua_api::env_init::enums::screens::GAME_ONLY;
#[cfg(test)]
use sim_system::lua_api::env_init::enums::screens::GLUE_ONLY;
pub(crate) use sim_system::lua_api::env_init::enums::screens::publish_enums_for_screen;

/// Whether the client can have this enum on this screen.
#[cfg(test)]
pub(super) fn is_on_screen(name: &str, screen: ScreenKind) -> bool {
    let absent = if screen.is_glue() {
        GAME_ONLY
    } else {
        GLUE_ONLY
    };
    ACTIVE == ClientProfile::Wrath || !absent.contains(&name.trim_end_matches("Meta"))
}

#[cfg(all(test, any(modern_retail_api, classic_client_api)))]
mod tests {
    use super::*;
    use crate::lua_api::WowLuaEnv;

    /// The names of `names` that are tables in both environments. A name in one only fails.
    fn present(env: &WowLuaEnv, names: &[&str]) -> usize {
        env.eval::<i32>(&format!(
            r#"
            local present = 0
            for name in ("{}"):gmatch("%S+") do
                local ordinary = type(rawget(Enum, name)) == "table"
                local secure = type(rawget(__secureenv.Enum, name)) == "table"
                assert(ordinary == secure, name)
                if ordinary then
                    present = present + 1
                end
            end
            return present
            "#,
            names.join(" ")
        ))
        .unwrap() as usize
    }

    #[test]
    fn enums_of_one_screen_kind_are_absent_on_the_other() {
        let glue_names = if cfg!(classic_client_api) { 14 } else { 17 };
        let env = WowLuaEnv::new().unwrap();
        let game_names = present(&env, GAME_ONLY);
        assert!(game_names > 0);
        assert_eq!(present(&env, GLUE_ONLY), 0);
        env.exec("firstUnitTokenType = Enum.UnitTokenType").unwrap();

        env.set_screen_mode(ScreenKind::Login);
        assert_eq!(present(&env, GLUE_ONLY), glue_names);
        assert_eq!(present(&env, GAME_ONLY), 0);
        env.exec("assert(Enum.WarbandSceneAnimationEventMeta and not Enum.UnitTokenTypeMeta)")
            .unwrap();

        env.set_screen_mode(ScreenKind::Game);
        assert_eq!(present(&env, GLUE_ONLY), 0);
        assert_eq!(present(&env, GAME_ONLY), game_names);
        env.exec("assert(Enum.UnitTokenType == firstUnitTokenType)")
            .unwrap();
    }
}
