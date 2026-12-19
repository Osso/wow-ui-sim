#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
//! Regression for `docs/specs/api-surface-audit.md`: the declared-API wrapper
//! must not hide a temporary Lua workaround stub from the audit.

use std::collections::BTreeSet;

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-wowforever")]
const WRAPPED_WORKAROUND: &str = "C_HousingCatalog.HousingMarketActionAddToCart";
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const WRAPPED_WORKAROUND: &str = "MuteSoundFile";

#[test]
fn wrapped_temporary_lua_workaround_remains_a_gap() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let documented = BTreeSet::from([WRAPPED_WORKAROUND.to_owned()]);
    let gaps = crate::common::api_surface_probe::runtime_gaps(&env, &documented, |_| false);
    assert_eq!(
        gaps.get(WRAPPED_WORKAROUND),
        Some(&true),
        "{WRAPPED_WORKAROUND} must remain a temporary Lua workaround gap behind the wrapper"
    );
}
