pub use sim_base::c_api::store_public_eligibility::GroupEligibilityObservations;
pub use sim_base::c_api::store_public_eligibility::StoreVisibilityObservation;
pub(crate) use sim_social::c_api::store_public_eligibility::register;
pub(crate) use sim_social::c_api::store_public_eligibility::register_admin;
#[cfg(all(test, not(feature = "client-wrath")))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[cfg(any(
        feature = "client-ptr",
        feature = "client-retail",
        feature = "client-wowforever"
    ))]
    #[test]
    fn evidenced_profiles_do_not_guess_missing_store_availability() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("C_StorePublic.IsEnabled = nil").unwrap();
        env.exec("assert(rawget(C_StorePublic, 'IsEnabled') == nil)")
            .unwrap();
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn forever_store_enabled_reads_server_mirror_in_game_and_glue() {
        for screen in [
            crate::screen::ScreenKind::Game,
            crate::screen::ScreenKind::CharacterSelect,
        ] {
            let env = WowLuaEnv::new().unwrap();
            env.set_screen_mode(screen);
            assert!(
                !env.eval::<bool>("return C_StorePublic.IsEnabled()")
                    .unwrap()
            );
            env.set_server_mirrored_cvar("bpayStoreEnable", "1")
                .unwrap();
            assert!(
                env.eval::<bool>("return C_StorePublic.IsEnabled()")
                    .unwrap()
            );
            env.set_server_mirrored_cvar("bpayStoreEnable", "0")
                .unwrap();
            assert!(
                !env.eval::<bool>("return C_StorePublic.IsEnabled()")
                    .unwrap()
            );
        }
    }

    #[test]
    fn installs_store_public_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        if matches!(
            crate::client_profile::ACTIVE,
            crate::client_profile::ClientProfile::Retail
                | crate::client_profile::ClientProfile::Ptr
        ) {
            env.set_server_mirrored_cvar("bpayStoreEnable", "0")
                .expect("store default input should be accepted");
        }

        let result: (bool, bool, String) = env
            .eval(
                r#"
                C_StorePublic.EventStoreUISetShown(true, "services")
                return C_StorePublic.IsEnabled(),
                       A_Admin.GetStoreVisibilityObservation()
                "#,
            )
            .expect("C_StorePublic visibility state should run");

        let expected_enabled = !matches!(
            crate::client_profile::ACTIVE,
            crate::client_profile::ClientProfile::Retail
                | crate::client_profile::ClientProfile::Ptr
                | crate::client_profile::ClientProfile::WowForever
        );
        assert_eq!(result, (expected_enabled, true, "services".to_string()));
        assert_group_eligibility(&env);
    }

    fn assert_group_eligibility(env: &WowLuaEnv) {
        // Preserve the old group-501 assertion with an explicit observation,
        // not an invented reduction from its seeded secure-product membership.
        env.state()
            .borrow_mut()
            .store_public_eligibility
            .insert(501, true);
        let eligibility: bool = env
            .eval("return C_StorePublic.DoesGroupHavePurchaseableProducts(501)")
            .expect("supplied group observation should be queryable");
        assert!(eligibility);
    }
}
