//! Publication/absence only: no signature, output, security, or behavior parity claim.
#![cfg(feature = "client-retail")]

#[cfg(feature = "optional-tests")]
use crate::common::publication_sweep as sweep;
use crate::common::sweep_registers;

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn inspected_spec_cache_is_read_by_player_spells(env: &WowLuaEnv) {
    env.exec("assert(C_AddOns.LoadAddOn('Blizzard_PlayerSpells'))").unwrap();
    let guid: String = env.eval("return UnitGUID('player')").unwrap();
    for spec in [65, 66] {
        env.state().borrow_mut().inspect_specialization_cache = Some((guid.clone(), spec));
        let actual: i32 = env.eval(r#"
            local observer = {
                IsInspecting = function() return true end,
                GetInspectUnit = function() return 'player' end,
            }
            return PlayerSpellsFrameMixin.GetSpecID(observer)
        "#).unwrap();
        assert_eq!(actual, spec as i32);
    }
    env.state().borrow_mut().inspect_specialization_cache = Some(("Player-9-9".into(), 65));
    let mismatch: i32 = env.eval(r#"
        local observer = {
            IsInspecting = function() return true end,
            GetInspectUnit = function() return 'player' end,
        }
        return PlayerSpellsFrameMixin.GetSpecID(observer)
    "#).unwrap();
    assert_eq!(mismatch, 0);
    env.exec("NotifyInspect('player')").unwrap();
    let (reply, own): (i32, i32) = env.eval(r#"
        return C_SpecializationInfo.GetInspectSpecialization('player'),
            (C_SpecializationInfo.GetSpecializationInfo(C_SpecializationInfo.GetSpecialization()))
    "#).unwrap();
    assert!(own != 0 && reply == own);
    env.exec("A_Admin.SetPartySize(1) NotifyInspect('party1')").unwrap();
    assert!(env.state().borrow().inspect_specialization_cache.is_none());
}
}

prefork_full_ui_case! {
fn inspect_specialization_deprecated_alias_matches_original_publisher(env: &WowLuaEnv) {
    env.exec(r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_Deprecated'), 'publisher is not loaded')
        assert(GetCVarBool('loadDeprecationFallbacks'), 'deprecation fallback is disabled')
        assert(rawequal(GetInspectSpecialization, C_SpecializationInfo.GetInspectSpecialization),
            'Blizzard deprecated alias differs from C_SpecializationInfo.GetInspectSpecialization')
    "#).unwrap();
}
}

#[cfg(feature = "optional-tests")]
prefork_full_ui_case! {
fn patch_12_1_0_publication_sweep(env: &WowLuaEnv) {
    // Both addons are LoadOnDemand. MacroFrame_SaveMacro (Blizzard_MacroUI.lua:20) and the
    // AchievementFrame functions (Mainline/Blizzard_AchievementUI.lua:408,3148) need them.
    env.exec("assert(C_AddOns.LoadAddOn('Blizzard_AchievementUI'))").unwrap();
    env.exec("assert(C_AddOns.LoadAddOn('Blizzard_MacroUI'))").unwrap();
    sweep::run_publication_sweep(env, &sweep::SweepSpec {
        register: sweep_registers::of("12.1.0"),
        known_gaps: include_str!("data/patch_12_1_0_sweep_known_gaps.json"),
        row_count: 778,
        register_env: "P1210_SWEEP_REGISTER",
        out_env: "P1210_SWEEP_OUT",
        later_registers: sweep_registers::after("12.1.0"),
    });
}
}
