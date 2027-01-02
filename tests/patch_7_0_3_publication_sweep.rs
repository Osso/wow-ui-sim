//! Publication/absence only: no signature, output, security, or behavior parity claim.
#![cfg(feature = "client-retail")]

use crate::common::publication_sweep as sweep;
use crate::common::sweep_registers;

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn patch_7_0_3_publication_sweep(env: &WowLuaEnv) {
    sweep::run_publication_sweep(env, &sweep::SweepSpec {
        register: sweep_registers::of("7.0.3"),
        known_gaps: include_str!("data/patch_7_0_3_sweep_known_gaps.json"),
        row_count: 134,
        register_env: "P703_SWEEP_REGISTER",
        out_env: "P703_SWEEP_OUT",
        later_registers: sweep_registers::after("7.0.3"),
    });
}
}
