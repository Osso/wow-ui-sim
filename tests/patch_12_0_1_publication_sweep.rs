//! Publication/absence only: no signature, output, security, or behavior parity claim.
#![cfg(feature = "client-retail")]

use crate::common::publication_sweep as sweep;
use crate::common::sweep_registers;

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn patch_12_0_1_publication_sweep(env: &WowLuaEnv) {
    sweep::run_publication_sweep(env, &sweep::SweepSpec {
        register: sweep_registers::of("12.0.1"),
        known_gaps: include_str!("data/patch_12_0_1_sweep_known_gaps.json"),
        row_count: 225,
        register_env: "P1201_SWEEP_REGISTER",
        out_env: "P1201_SWEEP_OUT",
        later_registers: [sweep_registers::after("12.0.1"), &[include_str!("../data/project/patch-api/sources/12.1.5-tableutil-retirement-register.json")]].concat().leak(),
    });
}
}
