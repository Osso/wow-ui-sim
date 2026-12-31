#![cfg(feature = "client-wrath")]

use wow_ui_sim::c_api::weapon_enchants::{TEMPORARY_ENCHANT_TYPE, WeaponEnchant};
use wow_ui_sim::lua_api::WowLuaEnv;

use crate::common;

#[test]
fn no_weapon_enchant_moves_buff_frame_to_the_consolidated_buffs() {
    let env = common::panel_fixtures::setup_env();
    env.exec(
        r#"
        assert(select('#', GetWeaponEnchantInfo()) == 6)
        local main, _, _, off = GetWeaponEnchantInfo()
        assert(main == false and off == false, 'no weapon enchant')
        TemporaryEnchantFrame_OnUpdate(TemporaryEnchantFrame, 0)
        assert(not TempEnchant1:IsShown(), 'no enchant button')
        -- 180 from the right edge: x = 1370 on the 1600 wide canvas.
        local offset = UIParent:GetRight() - BuffFrame:GetRight()
        assert(math.abs(offset - 180) < 0.01, 'BuffFrame right offset ' .. offset)
        "#,
    )
    .expect("original BuffFrame reads the Wrath return order");
}

#[test]
fn off_hand_enchant_starts_at_the_fourth_value() {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.state().borrow_mut().weapon_enchants[1].push(WeaponEnchant {
        enchant_type: TEMPORARY_ENCHANT_TYPE,
        time_left: 30000.0,
        charges: 4,
        enchant_id: 43,
        icon_id: 1,
    });
    let values: (bool, f64, f64, bool, f64, f64) =
        env.eval("return GetWeaponEnchantInfo()").unwrap();
    assert_eq!(values, (false, 0.0, 0.0, true, 30000.0, 4.0));
}

#[test]
fn right_click_removes_the_enchant_of_the_main_hand() {
    let env = common::panel_fixtures::setup_env();
    env.state().borrow_mut().weapon_enchants[0].push(WeaponEnchant {
        enchant_type: TEMPORARY_ENCHANT_TYPE,
        time_left: 30000.0,
        charges: 4,
        enchant_id: 43,
        icon_id: 1,
    });
    env.exec(
        r#"
        TemporaryEnchantFrame_OnUpdate(TemporaryEnchantFrame, 0)
        assert(TempEnchant1:IsShown() and TempEnchant1:GetID() == 16)
        TempEnchant1:Click("RightButton")
        assert(not GetWeaponEnchantInfo())
        "#,
    )
    .expect("the original buff button cancels the enchant");
}
