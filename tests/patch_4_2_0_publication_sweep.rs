//! Publication/absence only: no signature, output, security, or behavior parity claim.
#![cfg(feature = "client-retail")]

use crate::common::publication_sweep as sweep;
use crate::common::sweep_registers;

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn patch_4_2_0_publication_sweep(env: &WowLuaEnv) {
    let register = sweep_registers::of("4.2.0");
    let rows: serde_json::Value = serde_json::from_str(register).expect("4.2.0 register");
    sweep::run_publication_sweep(env, &sweep::SweepSpec {
        register,
        known_gaps: include_str!("data/patch_4_2_0_sweep_known_gaps.json"),
        row_count: rows["entries"].as_array().expect("inventory rows").len(),
        register_env: "P420_SWEEP_REGISTER",
        out_env: "P420_SWEEP_OUT",
        later_registers: sweep_registers::after("4.2.0"),
    });
}
}
