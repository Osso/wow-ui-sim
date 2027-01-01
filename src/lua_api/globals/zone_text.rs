pub use sim_quests::lua_api::globals::zone_text::get_bind_location;
pub use sim_quests::lua_api::globals::zone_text::get_minimap_zone_text;
pub use sim_quests::lua_api::globals::zone_text::get_real_zone_text;
pub use sim_quests::lua_api::globals::zone_text::get_sub_zone_text;
pub use sim_quests::lua_api::globals::zone_text::get_zone_pvp_info;
pub use sim_quests::lua_api::globals::zone_text::get_zone_text;
pub use sim_quests::lua_api::globals::zone_text::register_all;
#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn default_bind_location_is_seeded() {
        let env = WowLuaEnv::new().unwrap();
        let bind_location: String = env.eval("return GetBindLocation()").unwrap();

        assert_eq!(bind_location, "Stormwind City");
    }

    #[test]
    fn admin_can_set_bind_location() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(r#"A_Admin.SetBindLocation("Razor Hill")"#)
            .unwrap();
        let bind_location: String = env.eval("return GetBindLocation()").unwrap();

        assert_eq!(bind_location, "Razor Hill");
    }
}
