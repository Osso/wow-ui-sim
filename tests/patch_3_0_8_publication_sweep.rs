//! Publication/absence only: no signature, output, security, or behavior parity claim.
#![cfg(feature = "client-retail")]

#[cfg(feature = "optional-tests")]
use crate::common::publication_sweep as sweep;
use crate::common::sweep_registers;

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "optional-tests")]
prefork_full_ui_case! {
fn patch_3_0_8_publication_sweep(env: &WowLuaEnv) {
    let register = sweep_registers::of("3.0.8");
    sweep::run_publication_sweep(env, &sweep::SweepSpec {
        register,
        known_gaps: include_str!("data/patch_3_0_8_sweep_known_gaps.json"),
        row_count: serde_json::from_str::<serde_json::Value>(register).unwrap()["entries"]
            .as_array().unwrap().len(),
        register_env: "P308_SWEEP_REGISTER",
        out_env: "P308_SWEEP_OUT",
        later_registers: sweep_registers::after("3.0.8"),
    });
}
}

prefork_full_ui_case! {
fn patch_3_0_8_hook_without_script(env: &WowLuaEnv) {
    env.eval::<()>(r#"
        local f = CreateFrame('Frame')
        assert(f:GetScript('OnShow') == nil)
        local seen = {}
        f:HookScript('OnShow', function(self) seen[#seen + 1] = self end)
        f:Hide()
        f:Show()
        assert(#seen == 1 and seen[1] == f)
        f:Hide()
        f:Show()
        assert(#seen == 2 and seen[2] == f)
    "#).unwrap();
}
}
