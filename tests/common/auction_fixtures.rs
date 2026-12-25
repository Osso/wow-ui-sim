//! Bare Wrath auction model probes; other profiles retain their UI fixture.
use wow_ui_sim::lua_api::WowLuaEnv;

pub fn auction_root() -> &'static str {
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Wrath {
        "Blizzard_AuctionUI"
    } else {
        "Blizzard_AuctionHouseUI"
    }
}

pub fn with_model(assertions: impl FnOnce(&WowLuaEnv)) {
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Wrath {
        let env = WowLuaEnv::new().expect("auction model environment");
        assertions(&env);
    } else {
        super::blizzard_addon_harness::with_blizzard_addon_smoke_shape(&[], &[], |env, _loaded| {
            assertions(env)
        });
    }
}

pub fn load_ui_for_model(env: &WowLuaEnv) {
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Wrath {
        return;
    }
    if matches!(
        wow_ui_sim::client_profile::ACTIVE,
        wow_ui_sim::client_profile::ClientProfile::Retail
            | wow_ui_sim::client_profile::ClientProfile::Ptr
    ) {
        let loaded = super::blizzard_addon_harness::load_blizzard_addon_closure_into_env(
            env,
            &super::blizzard_addon_harness::blizzard_ui_dir(),
            &["Blizzard_WowTokenUI"],
            &[],
        );
        assert!(loaded.iter().any(|name| name == "Blizzard_WowTokenUI"));
    }
    let (loaded, reason): (bool, Option<String>) = env
        .eval(r#"return C_AddOns.LoadAddOn("Blizzard_AuctionHouseUI")"#)
        .expect("C_AddOns.LoadAddOn should return");
    assert!(loaded, "`Blizzard_AuctionHouseUI` should load: {reason:?}");
}

pub fn with_auction_ui(assertions: impl FnOnce(&WowLuaEnv)) {
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Wrath {
        let env = super::panel_fixtures::setup_env();
        assertions(&env);
    } else {
        super::blizzard_addon_harness::with_blizzard_addon_smoke_shape(&[], &[], |env, _loaded| {
            assertions(env)
        });
    }
}

/// Bind the generic visibility oracle to the original legacy frame, not a stand-in.
pub fn select_native_frame(probe: &str) -> String {
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Wrath {
        format!("local AuctionHouseFrame = AuctionFrame\n{probe}")
    } else {
        probe.to_owned()
    }
}
