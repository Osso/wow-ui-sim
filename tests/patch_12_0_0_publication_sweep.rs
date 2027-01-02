//! Publication/absence only: no signature, output, security, or behavior parity claim.
#![cfg(feature = "client-retail")]

use crate::common::publication_sweep as sweep;
use crate::common::sweep_registers;

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn patch_12_0_0_publication_sweep(env: &WowLuaEnv) {
    sweep::run_publication_sweep(env, &sweep::SweepSpec {
        register: sweep_registers::of("12.0.0"),
        known_gaps: include_str!("data/patch_12_0_0_sweep_known_gaps.json"),
        row_count: 1010,
        register_env: "P1200_SWEEP_REGISTER",
        out_env: "P1200_SWEEP_OUT",
        later_registers: [sweep_registers::after("12.0.0"), &[include_str!("data/retail_sweep_expectation_corrections.json")]].concat().leak(),
    });
}
}
