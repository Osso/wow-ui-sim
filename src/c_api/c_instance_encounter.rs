pub use sim_base::c_api::c_instance_encounter::EncounterPolicy;
pub(crate) use sim_social::c_api::c_instance_encounter::register_c_instance_encounter_surface;
#[cfg(all(test, feature = "client-wowforever"))]
mod tests {
    use crate::loader::{discover_blizzard_addons_for_screen, load_addon};
    use crate::lua_api::WowLuaEnv;
    use crate::screen::ScreenKind;

    #[test]
    fn forever_deprecated_encounter_queries_read_live_state() {
        let addons = crate::paths::default_blizzard_ui_addons_path().unwrap();
        let (_, toc) = discover_blizzard_addons_for_screen(&addons, ScreenKind::Game)
            .into_iter()
            .find(|(name, _)| name == "Blizzard_DeprecatedInstanceEncounter")
            .expect("Forever should select the encounter compatibility addon in game");
        let env = WowLuaEnv::new().unwrap();
        load_addon(&env.loader_env(), &toc).unwrap();
        env.exec(
            "assert(debug.getinfo(IsEncounterInProgress).source:find('Deprecated_InstanceEncounter.lua', 1, true))",
        )
        .unwrap();

        let query = "return IsEncounterInProgress(), IsEncounterLimitingResurrections(), \
                     IsEncounterSuppressingRelease(), C_InstanceEncounter.ShouldShowTimelineForEncounter()";
        let read = || env.eval::<(bool, bool, bool, bool)>(query).unwrap();
        assert_eq!(read(), (false, false, false, false));
        {
            let mut state = env.state().borrow_mut();
            state.world.encounter_in_progress = true;
            state.encounter_policy.limiting_resurrections = true;
            state.encounter_policy.show_timeline = true;
        }
        assert_eq!(read(), (true, true, false, true));
        {
            let mut state = env.state().borrow_mut();
            state.world.encounter_in_progress = false;
            state.encounter_policy.limiting_resurrections = false;
            state.encounter_policy.suppressing_release = true;
            state.encounter_policy.show_timeline = false;
        }
        assert_eq!(read(), (false, false, true, false));
    }
}
