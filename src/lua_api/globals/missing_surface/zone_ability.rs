pub(super) use sim_quests::lua_api::globals::missing_surface::zone_ability::register_zone_ability_surface;
#[cfg(all(test, not(classic_client_api)))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn active_abilities_default_to_empty_list() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let count: i32 = env
            .eval("local abilities = C_ZoneAbility.GetActiveAbilities(); return #abilities")
            .expect("active abilities should be queryable");

        assert_eq!(count, 0);
    }

    #[test]
    fn active_abilities_return_copied_seed_data() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let (count, spell_id, tutorial_text): (i32, i32, String) = env
            .eval(
                r#"
                debug.getregistry().__wow_C_ZoneAbility_state.activeAbilities = {
                    {
                        zoneAbilityID = 1,
                        uiPriority = 2,
                        spellID = 372610,
                        tutorialText = "Skyward Ascent",
                    },
                }

                local abilities = C_ZoneAbility.GetActiveAbilities()
                return #abilities, abilities[1].spellID, abilities[1].tutorialText
                "#,
            )
            .expect("seeded active abilities should be returned");

        assert_eq!(count, 1);
        assert_eq!(spell_id, 372610);
        assert_eq!(tutorial_text, "Skyward Ascent");
    }
}
