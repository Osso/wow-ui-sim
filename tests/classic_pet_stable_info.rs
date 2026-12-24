//! `GetStablePetInfo` behind the stock Classic pet stable windows.
#![cfg(classic_client_api)]

use wow_ui_sim::client_profile::ACTIVE;
use wow_ui_sim::lua_api::WowLuaEnv;

const SUPPLY_PET: &str = r#"
    A_Admin.SetStablePetInfo(1, { slotID = 1, icon = 132203, level = 42, displayID = 1,
        uiModelSceneID = 1, petNumber = 1, creatureID = 1, specID = 74, name = "Fang",
        familyName = "Wolf", specialization = "Ferocity", type = "Beast", loyaltyName = "Best Friend",
        isFavorite = false, isExotic = false, petAbilities = {}, specAbilities = {} })
"#;

#[test]
fn stable_pet_info_returns_the_supplied_slot_in_the_stock_order() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(SUPPLY_PET).unwrap();
    let fifth = if ACTIVE.is_vanilla_client() {
        "Best Friend"
    } else {
        "Ferocity"
    };
    env.exec(&format!(
        r#"
        local icon, name, level, family, fifth = GetStablePetInfo(1)
        assert(icon == 132203 and name == "Fang" and level == 42 and family == "Wolf")
        assert(fifth == "{fifth}", fifth)
        assert(select("#", GetStablePetInfo(2)) == 0)
        "#
    ))
    .unwrap();
}
