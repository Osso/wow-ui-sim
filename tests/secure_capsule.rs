//! The secure capsule of the client: names that addon code cannot see after the login, while secure
//! code still has them. Source: `addon.capsule` in the wowless `data/products/<product>/config.yaml`.
//! Wrath has no wowless product and no stock `EnvironmentCleanup.lua`.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// The capsule of every product.
const CAPSULE: &[&str] = &[
    "C_AuthChallenge",
    "C_SecureTransfer",
    "C_StoreSecure",
    "C_WowTokenSecure",
    "C_Macro.SetMacroExecuteLineCallback",
    "CreateForbiddenFrame",
    "CreateSecureDelegate",
    "loadstring_untainted",
    "secretunwrap",
    "Enum.BattlepayBannerType",
    "Enum.BattlepayGroupDisplayType",
    "Enum.BattlepayProductDecorator",
    "Enum.PurchaseEligibility",
    "Enum.StoreError",
    "Enum.VasServiceType",
    "Enum.VasTransactionPurchaseResult",
];

/// Only `wow`, `wowt`, `wowf` and `wowxptr` hold these too.
#[cfg(modern_retail_api)]
const CLIENT_CAPSULE: &[&str] = &[
    "Enum.BattlepayCardType",
    "Enum.BattlepayDisplayFlags",
    "Enum.BattlepayProductGroupFlags",
];
#[cfg(not(modern_retail_api))]
const CLIENT_CAPSULE: &[&str] = &[];

/// Capsule names that the simulator does not give to secure code yet.
#[cfg(feature = "client-retail")]
const NOT_IN_SECURE: &[&str] = &["CreateForbiddenFrame", "loadstring_untainted"];
#[cfg(ptr_forever_api)]
const NOT_IN_SECURE: &[&str] = &[
    "C_Macro.SetMacroExecuteLineCallback",
    "CreateForbiddenFrame",
];
#[cfg(classic_client_api)]
const NOT_IN_SECURE: &[&str] = &[
    "C_Macro.SetMacroExecuteLineCallback",
    "loadstring_untainted",
];

/// Whether `path` (dotted) has a value below the Lua table `root`.
fn is_present(env: &WowLuaEnv, root: &str, path: &str) -> bool {
    env.eval(&format!(
        r#"
        local value = {root}
        for part in ("{path}"):gmatch("[^.]+") do
            value = value and rawget(value, part)
        end
        return value ~= nil
        "#
    ))
    .unwrap()
}

prefork_full_ui_case! {
fn the_capsule_is_only_in_the_secure_environment(env: &WowLuaEnv) {
    let capsule = || CAPSULE.iter().chain(CLIENT_CAPSULE);
    let public: Vec<_> = capsule().filter(|name| is_present(env, "_G", name)).collect();
    assert!(public.is_empty(), "public after the login: {public:?}");

    let missing: Vec<_> = capsule()
        .filter(|name| !is_present(env, "__secureenv", name))
        .copied()
        .collect();
    assert_eq!(missing, NOT_IN_SECURE, "absent from the secure environment");
}
}

// CooldownViewerSettingsConstants.lua adds the two Hidden members and does not change the Meta.
#[cfg(modern_retail_api)]
prefork_full_ui_case! {
fn the_login_keeps_documented_enums_and_the_members_of_client_lua(env: &WowLuaEnv) {
    env.exec(
        r#"
        assert(Enum.CooldownViewerCategory.HiddenActive == -1)
        assert(Enum.CooldownViewerCategory.HiddenPassive == -2)
        assert(Enum.CooldownViewerCategoryMeta.NumValues == 9)
        assert(Enum.CooldownViewerCategoryMeta.MaxValue == 8)
        assert(Enum.FragmentID.FPathingDynamicLinks == 41)
        "#,
    )
    .unwrap();
}
}
