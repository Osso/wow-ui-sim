//! `GetStablePetInfo` behind the stock Classic pet stable windows.
#![cfg(classic_client_api)]

use wow_ui_sim::client_profile::ACTIVE;
use wow_ui_sim::lua_api::WowLuaEnv;
#[cfg(feature = "client-mists")]
use wow_ui_sim::{
    loader::{discover_blizzard_startup_addons_for_screen, load_startup_addon},
    screen::ScreenKind,
};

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

#[cfg(feature = "client-mists")]
fn load_game_ui() -> WowLuaEnv {
    let ui = crate::common::blizzard_ui_dir();
    let env = WowLuaEnv::new().expect("Lua environment");
    env.set_screen_mode(ScreenKind::Game);
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    wow_ui_sim::xml::register_intrinsic_templates();
    for addon in discover_blizzard_startup_addons_for_screen(&ui, ScreenKind::Game) {
        load_startup_addon(&env.loader_env(), &addon.toc_path, addon.kind, None)
            .unwrap_or_else(|error| panic!("load {:?}: {error}", addon.toc_path));
    }
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.state().borrow_mut().lua_errors.clear();
    env
}

#[cfg(feature = "client-mists")]
#[test]
fn stable_slot_button_shows_the_supplied_pet() {
    let env = load_game_ui();
    env.exec(SUPPLY_PET).unwrap();
    env.exec(
        r#"
        PetStable_UpdateSlot(PetStableActivePet1, 1)
        assert(PetStableActivePet1.tooltip == "Fang")
        local expected = format(STABLE_PET_INFO_TOOLTIP_TEXT, 42, "Wolf", "Ferocity")
        assert(PetStableActivePet1.tooltipSubtext == expected)
        "#,
    )
    .unwrap();
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}
