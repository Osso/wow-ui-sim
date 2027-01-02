//! Publication/absence only: no signature, output, security, or behavior parity claim.
#![cfg(feature = "client-retail")]

use crate::common::publication_sweep as sweep;
use crate::common::sweep_registers;

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn patch_12_0_5_publication_sweep(env: &WowLuaEnv) {
    sweep::run_publication_sweep(env, &sweep::SweepSpec {
        register: sweep_registers::of("12.0.5"),
        known_gaps: include_str!("data/patch_12_0_5_sweep_known_gaps.json"),
        row_count: 363,
        register_env: "P1205_SWEEP_REGISTER",
        out_env: "P1205_SWEEP_OUT",
        // Retail builds the 12.1.0 surface; 12.0.7 then 12.1.0 add/remove rows supersede.
        later_registers: sweep_registers::after("12.0.5"),
    });
}
}
