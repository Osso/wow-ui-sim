//! `UnitHasRelicSlot` on Mists, Era and Anniversary. INFERRED class rule: Paladin, Shaman
//! and Druid carry relics in Vanilla content; Mists has no relic slot.
#![cfg(classic_client_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

const WARRIOR: i32 = 1;
const PALADIN: i32 = 2;

fn has_relic_slot(env: &WowLuaEnv, class: i32) -> bool {
    env.state().borrow_mut().player.class_index = class;
    env.eval("return UnitHasRelicSlot('player') == 1").unwrap()
}

#[test]
fn the_class_decides_the_relic_slot() {
    let env = WowLuaEnv::new().unwrap();
    assert_eq!(has_relic_slot(&env, PALADIN), cfg!(vanilla_client_api));
    assert!(!has_relic_slot(&env, WARRIOR));
}

/// `PaperDollFrame.lua:33` hides the ammo slot of a class with relics.
#[cfg(vanilla_client_api)]
#[test]
fn the_character_window_opens_for_both_kinds_of_class() {
    use crate::common::panel_fixtures::recorded_lua_errors;

    for (class, ammo_shown) in [(PALADIN, false), (WARRIOR, true)] {
        let env = crate::classic_bags_bank::classic_env();
        env.state().borrow_mut().player.class_index = class;
        env.exec("ToggleCharacter('PaperDollFrame')").unwrap();
        let shown: (bool, bool) = env
            .eval("return PaperDollFrame:IsVisible(), CharacterAmmoSlot:IsShown()")
            .unwrap();
        assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
        assert_eq!(shown, (true, ammo_shown), "class {class}");
    }
}
