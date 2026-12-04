#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn blizzard_class_trial_secure_frame_and_mixin_are_defined(env: &WowLuaEnv) {

    let frame_present: bool = env
        .eval(
            "local frame = _G.ClassTrialSecureFrame \
             or (__secureenv and rawget(__secureenv, 'ClassTrialSecureFrame')); \
             return frame ~= nil",
        )
        .expect("ClassTrialSecureFrame query should succeed");
    assert!(
        frame_present,
        "ClassTrialSecureFrame should be defined after load (looked up via _G with __secureenv fallback)"
    );

    let mixin_present: bool = env
        .eval(
            "local function lookup(name) \
               return _G[name] or (__secureenv and rawget(__secureenv, name)) \
             end; \
             return type(lookup('ClassTrialSecureFrameMixin')) == 'table'",
        )
        .expect("mixin query should succeed");
    assert!(
        mixin_present,
        "ClassTrialSecureFrameMixin should be defined after load"
    );
}
}

prefork_full_ui_case! {
fn class_trial_outbound_helpers_are_defined(env: &WowLuaEnv) {

    let helpers_present: bool = env
        .eval(
            "local function lookup(name) \
               return _G[name] or (__secureenv and rawget(__secureenv, name)) \
             end; \
             local outbound = lookup('ClassTrialOutbound'); \
             return type(outbound) == 'table' \
                and type(outbound.ShowUpgradeConfirmation) == 'function' \
                and type(outbound.ShowUpgradeLogoutConfirmation) == 'function' \
                and type(outbound.ShowStoreServices) == 'function' \
                and type(outbound.SetClassTrialHasAvailableBoost) == 'function'",
        )
        .expect("ClassTrialOutbound query should succeed");
    assert!(
        helpers_present,
        "ClassTrialOutbound table and its four functions should be defined after load"
    );
}
}
