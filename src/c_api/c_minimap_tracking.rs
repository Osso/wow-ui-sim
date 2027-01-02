pub(super) use sim_quests::c_api::c_minimap_tracking::register;
pub(crate) use sim_quests::c_api::c_minimap_tracking::register_admin;
#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    #[cfg(not(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )))]
    fn installs_minimap_tracking_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        // A mage has no tracking spell; the default paladin knows Sense Undead.
        env.exec("A_Admin.SetPlayerClass(8)").expect("class");

        let result: String = env
            .eval(
                r#"
                local filter = C_Minimap.GetTrackingFilter()
                if C_Minimap.GetNumTrackingTypes() ~= 0 then return "tracking-count" end
                if C_Minimap.GetTrackingInfo(1) ~= nil then return "tracking-info" end
                if filter.filterID ~= 0 or filter.spellID ~= 0 then return "filter" end
                if C_Minimap.SetTracking(1, true) ~= nil then return "set" end
                if C_Minimap.ClearAllTracking() ~= nil then return "clear" end
                if C_Minimap.GetViewRadius() ~= 200 then return "radius" end
                return "ok"
                "#,
            )
            .expect("minimap tracking defaults should be callable");

        assert_eq!(result, "ok");
    }

    #[test]
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    fn class_limits_select_the_poison_ammo_and_trainer_rows() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.state().borrow_mut().player.present = true;
        let has_ammo_filter = !cfg!(feature = "client-retail");
        env.exec(&format!("HAS_AMMO_FILTER = {has_ammo_filter}"))
            .expect("client flag");
        env.exec(
            r#"
            local POISON, TRAINER, AMMO = 1048576, 8388608, 16777216
            local function rows()
                local found = {}
                for index = 1, C_Minimap.GetNumTrackingTypes() do
                    found[C_Minimap.GetTrackingFilter(index).filterID] = true
                end
                return found
            end
            local cases = {
                { class = 1, name = "warrior", ammo = true },
                { class = 2, name = "paladin" },
                { class = 3, name = "hunter", ammo = true },
                { class = 4, name = "rogue", poison = true, ammo = true },
                { class = 5, name = "priest" },
            }
            for _, case in ipairs(cases) do
                A_Admin.SetPlayerClass(case.class)
                local found = rows()
                local ammo = HAS_AMMO_FILTER and case.ammo
                assert((found[POISON] or false) == (case.poison or false), case.name .. " poison")
                assert((found[AMMO] or false) == (ammo or false), case.name .. " ammo")
                assert((found[TRAINER] or false) == HAS_AMMO_FILTER, case.name .. " trainer")
            end

            for _, filter in ipairs({ TRAINER, AMMO }) do
                assert(pcall(C_Minimap.IsFilteredOut, filter) == HAS_AMMO_FILTER)
                assert(pcall(C_Minimap.GetDefaultTrackingValue, filter) == HAS_AMMO_FILTER)
            end
            assert(not pcall(C_Minimap.IsFilteredOut, 2 * AMMO))
            assert(C_Minimap.IsFilteredOut(0) == false)
            "#,
        )
        .expect("tracking rows follow the class limits");
    }

    #[test]
    fn preserves_existing_minimap_tracking_provider() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            C_Minimap = C_Minimap or debug.getregistry().__wow_namespace()

            function C_Minimap.GetNumTrackingTypes()
                return 2
            end
            function C_Minimap.GetViewRadius()
                return 333
            end
            "#,
        )
        .expect("fixture should install existing C_Minimap providers");

        let result: (i32, i32) = env
            .eval(
                r#"
                return C_Minimap.GetNumTrackingTypes(),
                    C_Minimap.GetViewRadius()
                "#,
            )
            .expect("existing C_Minimap providers should remain callable");

        assert_eq!(result, (2, 333));
    }
}
