//! Publication/absence and one bounded player-orientation state read.
//! No historical/native security or complete signature parity claim.
#![cfg(feature = "client-retail")]

#[cfg(feature = "optional-tests")]
use crate::common::publication_sweep as sweep;
use crate::common::sweep_registers;

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "optional-tests")]
prefork_full_ui_case! {
fn patch_3_1_0_publication_sweep(env: &WowLuaEnv) {
    let register = sweep_registers::of("3.1.0");
    sweep::run_publication_sweep(env, &sweep::SweepSpec {
        register,
        known_gaps: include_str!("data/patch_3_1_0_sweep_known_gaps.json"),
        row_count: serde_json::from_str::<serde_json::Value>(register).unwrap()["entries"]
            .as_array().unwrap().len(),
        register_env: "P310_SWEEP_REGISTER",
        out_env: "P310_SWEEP_OUT",
        later_registers: sweep_registers::after("3.1.0"),
    });
}
}

prefork_full_ui_case! {
fn patch_3_1_0_player_facing_reads_radians_state(env: &WowLuaEnv) {
    let original = env.state().borrow().player.facing;
    for radians in [0.0, std::f64::consts::FRAC_PI_2, std::f64::consts::PI] {
        env.state().borrow_mut().player.facing = Some(radians);
        let observed: f64 = env.eval("return GetPlayerFacing()").unwrap();
        assert_eq!(observed, radians, "player orientation must stay in radians");
        let returns: i64 = env.eval("return select('#', GetPlayerFacing())").unwrap();
        assert_eq!(returns, 1, "one player-orientation result");
    }
    env.state().borrow_mut().player.facing = original;
}
}
