pub(crate) use sim_system::lua_api::globals::real::display_scale::register;
#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    #[test]
    fn dpi_uses_live_ratio_and_zero_size_sentinel() {
        let env = WowLuaEnv::new().unwrap();
        let cases = [
            (1.5, 3200, 1600, 3.0),
            (1.5, 1600, 3200, 0.75),
            (2.0, 0, 1600, 1.0),
            (2.0, 1600, 0, 1.0),
        ];
        for (backend, current, reference, expected) in cases {
            env.set_screen_dpi_inputs(backend, current, reference)
                .unwrap();
            assert_eq!(
                env.eval::<f64>("return GetScreenDPIScale()").unwrap(),
                expected
            );
        }
    }

    #[test]
    fn installs_display_scale_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(
                r#"
                if GetDefaultScale() ~= 1 then return "default" end
                if GetMinRenderScale() ~= 0.5 then return "min" end
                if GetMaxRenderScale() ~= 1.0 then return "max" end
                return "ok"
                "#,
            )
            .expect("display scale defaults probe should run");

        assert_eq!(result, "ok");
    }
}
