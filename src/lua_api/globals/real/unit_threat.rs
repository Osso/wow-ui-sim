pub(crate) use sim_combat::lua_api::globals::real::unit_threat::register_admin;
#[cfg(test)]
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn installs_unit_threat_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(
                r#"
                local isTanking, status, scaledPercent, rawPercent, threatValue =
                    UnitDetailedThreatSituation("player", "target")
                if isTanking ~= false or status ~= 0 or scaledPercent ~= 0 or rawPercent ~= 0 or threatValue ~= 0 then
                    return "detailed"
                end
                if UnitThreatPercentageOfLead("player", "target") ~= 0 then return "lead" end
                local r, g, b = GetThreatStatusColor(3)
                if r ~= 1 or g ~= 0 or b ~= 0 then return "color" end
                if GetThreatStatusColor(99) ~= nil then return "unknown-color" end
                return "ok"
                "#,
            )
            .expect("unit threat defaults probe should run");

        assert_eq!(result, "ok");
    }
}
