//! Publication/absence only: no signature, output, security, or behavior parity claim.
#![cfg(feature = "client-retail")]

use crate::common::publication_sweep as sweep;
use crate::common::sweep_registers;

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn patch_3_3_5_publication_sweep(env: &WowLuaEnv) {
    let register = sweep_registers::of("3.3.5");
    sweep::run_publication_sweep(env, &sweep::SweepSpec {
        register,
        known_gaps: include_str!("data/patch_3_3_5_sweep_known_gaps.json"),
        row_count: serde_json::from_str::<serde_json::Value>(register).unwrap()["entries"]
            .as_array().unwrap().len(),
        register_env: "P335_SWEEP_REGISTER",
        out_env: "P335_SWEEP_OUT",
        later_registers: sweep_registers::after("3.3.5"),
    });
}
}
