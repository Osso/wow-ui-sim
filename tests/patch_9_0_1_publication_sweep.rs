//! Publication/absence only: no signature, output, security, or behavior parity claim.
#![cfg(feature = "client-retail")]

#[cfg(feature = "optional-tests")]
use crate::common::publication_sweep as sweep;
use crate::common::sweep_registers;

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn lfg_expand_prompt_accept_clears_supplied_state(env: &WowLuaEnv) {
    for (key, data) in [(19, vec![1, 2]), (42, vec![3, 4, 5])] {
        env.state().borrow_mut().lfg_expand_prompt = Some((key, data));
        env.exec("assert(type(StaticPopupDialogs.LFG_QUEUE_EXPAND.OnAccept) == 'function'); StaticPopupDialogs.LFG_QUEUE_EXPAND.OnAccept()")
            .expect("original LFG expand popup accept callback");
        assert_eq!(env.state().borrow().lfg_expand_prompt, None);
    }
}
}

#[cfg(feature = "optional-tests")]
prefork_full_ui_case! {
fn patch_9_0_1_publication_sweep(env: &WowLuaEnv) {
    sweep::run_publication_sweep(env, &sweep::SweepSpec {
        register: sweep_registers::of("9.0.1"),
        known_gaps: include_str!("data/patch_9_0_1_sweep_known_gaps.json"),
        row_count: 755,
        register_env: "P901_SWEEP_REGISTER",
        out_env: "P901_SWEEP_OUT",
        later_registers: sweep_registers::after("9.0.1"),
    });
}
}
