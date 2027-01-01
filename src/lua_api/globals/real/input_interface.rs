pub(crate) use sim_system::lua_api::globals::real::input_interface::register_admin;
pub(crate) use sim_system::lua_api::globals::real::input_interface::register_all;
#[cfg(all(test, feature = "client-retail"))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn retail_is_using_gamepad_defaults_to_false() {
        let env = WowLuaEnv::new().expect("create Retail Lua environment");

        assert!(!env.eval::<bool>("return IsUsingGamepad()").unwrap());
    }
}
