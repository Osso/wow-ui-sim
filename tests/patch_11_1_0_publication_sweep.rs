//! Publication/absence only: no signature, output, security, or behavior parity claim.
#![cfg(feature = "client-retail")]

use crate::common::publication_sweep as sweep;
use crate::common::sweep_registers;

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn patch_11_1_0_publication_sweep(env: &WowLuaEnv) {
    sweep::run_publication_sweep(env, &sweep::SweepSpec {
        register: sweep_registers::of("11.1.0"),
        known_gaps: include_str!("data/patch_11_1_0_sweep_known_gaps.json"),
        row_count: 116,
        register_env: "P1110_SWEEP_REGISTER",
        out_env: "P1110_SWEEP_OUT",
        later_registers: sweep_registers::after("11.1.0"),
    });
}
}
