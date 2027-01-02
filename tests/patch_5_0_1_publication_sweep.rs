//! Publication/absence only: no signature, output, security, or behavior parity claim.
#![cfg(feature = "client-retail")]

use crate::common::publication_sweep as sweep;
use crate::common::sweep_registers;

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn patch_5_0_1_publication_sweep(env: &WowLuaEnv) {
    let register = sweep_registers::of("5.0.1");
    sweep::run_publication_sweep(env, &sweep::SweepSpec {
        register,
        known_gaps: include_str!("data/patch_5_0_1_sweep_known_gaps.json"),
        row_count: 0,
        register_env: "P501_SWEEP_REGISTER",
        out_env: "P501_SWEEP_OUT",
        later_registers: sweep_registers::after("5.0.1"),
    });
}
}
