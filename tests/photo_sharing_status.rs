//! C_PhotoSharing account-link status over A_Admin flags. Moved from
//! patch_12_0_5_sweep_globals.rs: Forever's PhotoSharingUIDocumentation.lua
//! declares GetStatus/ClearAuthorization byte-identically to Retail's.
#![cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

use crate::common::event_log;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create Lua environment");
    event_log::install(&env);
    env
}

/// The events that the next timer pass delivers.
fn delivered_events(env: &WowLuaEnv) -> Vec<String> {
    env.process_timers().expect("run timer pass");
    event_log::take(env)
}

#[test]
fn photo_sharing_status_and_clear_authorization_follow_account_flags() {
    let env = env();
    env.exec(
        r#"
        local status = Enum.PhotoSharingStatus
        assert(C_PhotoSharing.GetStatus() == status.Disabled)
        A_Admin.SetPhotoSharingEnabled(true)
        assert(C_PhotoSharing.GetStatus() == status.NotConfigured)
        A_Admin.SetPhotoSharingAuthorized(true)
        assert(C_PhotoSharing.GetStatus() == status.Configured)
        "#,
    )
    .expect("status derives from the enabled and authorized flags");
    delivered_events(&env);
    env.exec(
        r#"
        C_PhotoSharing.ClearAuthorization()
        C_PhotoSharing.ClearAuthorization()
        assert(C_PhotoSharing.IsAuthorized() == false)
        assert(C_PhotoSharing.GetStatus() == Enum.PhotoSharingStatus.NotConfigured)
        "#,
    )
    .expect("clearing unlinks the account");
    assert_eq!(
        delivered_events(&env),
        // INFERRED: showNotification is false for the player's own clear. No source
        // decides the value; the vendor documentation declares only the argument.
        ["PHOTO_SHARING_AUTHORIZATION_UPDATED|false"]
    );
}
