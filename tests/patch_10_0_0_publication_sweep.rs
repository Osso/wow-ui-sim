//! Publication/absence only: no signature, output, security, or behavior parity claim.
#![cfg(feature = "client-retail")]

use crate::common::publication_sweep as sweep;
use crate::common::sweep_registers;

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "optional-tests")]
prefork_full_ui_case! {
fn patch_10_0_0_publication_sweep(env: &WowLuaEnv) {
    sweep::run_publication_sweep(env, &sweep::SweepSpec {
        register: sweep_registers::of("10.0.0"),
        known_gaps: include_str!("data/patch_10_0_0_sweep_known_gaps.json"),
        row_count: 639,
        register_env: "P1000_SWEEP_REGISTER",
        out_env: "P1000_SWEEP_OUT",
        later_registers: sweep_registers::after("10.0.0"),
    });
}
}

prefork_full_ui_case! {
fn patch_10_0_0_animation_probe_factories(env: &WowLuaEnv) {
    for symbol in [
        "Scale:GetScaleFrom",
        "Path:GetCurveType",
        "FlipBook:GetFlipBookColumns",
        "ScriptRegionResizing:ClearPoint",
    ] {
        let entry = sweep::Entry {
            id: symbol.into(),
            section: "widgets".into(),
            direction: "added".into(),
            symbol: symbol.into(),
            page_default: None,
            kind: None,
        };
        let (kind, detail, _, _, _) = sweep::probe_entry(env, &entry, false, &std::collections::BTreeMap::new());
        assert_eq!(kind, "object-method", "{symbol}: {detail}");
        assert!(!detail.contains("factory:"), "{symbol}: {detail}");
    }
}
}
