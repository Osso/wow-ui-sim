//! Original Retail micro-menu availability projection.
#![cfg(feature = "client-retail")]

#[path = "common/prefork_full_ui_preload.rs"]
mod prefork_full_ui_preload;

#[test]
fn original_micro_menu_respects_pvp_talent_availability() {
    let env = prefork_full_ui_preload::load_full_game_ui().unwrap();
    for can_use in [false, true] {
        {
            let mut sim = env.state().borrow_mut();
            sim.war_mode.desired = true;
            sim.pvp_talents.can_use = can_use;
            sim.pvp_talents.failure_reason = format!("availability-{can_use}");
            sim.pvp_talents.has_unspent_slot = true;
        }
        let (alert, use_ui, reason): (bool, bool, String) = env.eval(r#"
            local button = PlayerSpellsMicroButton
            local source = debug.getinfo(button.GetAnyPvpTalentAlert, "S").source
            assert(source:find("MainMenuBarMicroButtons.lua", 1, true))
            local alert = button:GetAnyPvpTalentAlert()
            local canUse, reason = C_SpecializationInfo.CanPlayerUsePVPTalentUI()
            return alert ~= nil and alert.text == TALENT_MICRO_BUTTON_UNSPENT_PVP_TALENT_SLOT, canUse, reason
        "#).unwrap();
        assert_eq!(
            (alert, use_ui, reason),
            (can_use, can_use, format!("availability-{can_use}"))
        );
    }
}
