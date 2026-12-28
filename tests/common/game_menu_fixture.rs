use super::{fire_login_events, fire_player_entering_world};
use std::path::PathBuf;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::paths::default_blizzard_ui_addons_path;

fn blizzard_ui_dir() -> PathBuf {
    default_blizzard_ui_addons_path().expect("Blizzard UI cache should be available")
}

/// Minimal addon set needed to load the production GameMenuFrame and ToggleGameMenu.
const BLIZZARD_ADDONS: &[&str] = &[
    "Blizzard_SharedXMLBase",
    "Blizzard_Colors",
    "Blizzard_SharedXML",
    "Blizzard_SharedXMLGame",
    "Blizzard_UIPanelTemplates",
    "Blizzard_FrameXMLBase",
    "Blizzard_FrameEffects",
    "Blizzard_LoadLocale",
    "Blizzard_Fonts_Shared",
    "Blizzard_HelpPlate",
    // Retail, PTR and Forever GameMenu OnShow handlers call NarrationUtil.
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    "Blizzard_Narration",
    "Blizzard_Menu",
    "Blizzard_AccessibilityTemplates",
    "Blizzard_ObjectAPI",
    "Blizzard_UIParent",
    "Blizzard_TextStatusBar",
    "Blizzard_MoneyFrame",
    "Blizzard_POIButton",
    "Blizzard_Flyout",
    "Blizzard_StaticPopup",
    "Blizzard_SimpleCheckout",
    "Blizzard_GameMenuEsc",
    "Blizzard_StoreUI",
    "Blizzard_MicroMenu",
    "Blizzard_ManagedFrameSystem",
    "Blizzard_Game",
    "Blizzard_UIParentUtil",
    "Blizzard_EditMode",
    "Blizzard_GarrisonBase",
    "Blizzard_GameTooltip",
    "Blizzard_UIParentPanelManager",
    "Blizzard_Settings_Shared",
    "Blizzard_SettingsDefinitions_Shared",
    "Blizzard_SettingsDefinitions_Frame",
    "Blizzard_FrameXMLUtil",
    "Blizzard_ItemButton",
    "Blizzard_QuickKeybind",
    "Blizzard_FrameXML",
    "Blizzard_UIPanels_Game",
    "Blizzard_MapCanvasSecureUtil",
    "Blizzard_MapCanvas",
    "Blizzard_SharedMapDataProviders",
    "Blizzard_WorldMap",
    "Blizzard_PingUI",
    // PTR Blizzard_ActionBar.toc declares this dependency; Retail/Forever do not.
    #[cfg(feature = "client-ptr")]
    "Blizzard_SpellTypeIconOverlay",
    "Blizzard_ActionBar",
    "Blizzard_AutoComplete",
    "Blizzard_StaticPopup_Game",
    "Blizzard_MacroUI",
    #[cfg(feature = "client-wowforever")]
    "Blizzard_GamepadSmartNavigation",
    #[cfg(feature = "client-wowforever")]
    "Blizzard_GamepadSharedUtility",
    "Blizzard_GameMenu",
    "Blizzard_HelpFrame",
    // The Edit Mode layout event reads these before it creates the account settings that
    // the Edit Mode button needs.
    "Blizzard_Minimap",
    "Blizzard_BuffFrame",
    "Blizzard_StatusTrayManager",
];

pub fn setup_game_menu_env() -> WowLuaEnv {
    setup_game_menu_env_with(|_| {})
}

/// [`setup_game_menu_env`] with a step before the UI files load.
pub fn setup_game_menu_env_with(prepare: impl FnOnce(&WowLuaEnv)) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    prepare(&env);
    env.set_screen_size(1024.0, 768.0);

    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![blizzard_ui_dir()];
    }

    if cfg!(feature = "client-wrath") {
        super::load_profile_framexml(&env);
    } else if !super::load_classic_game_startup_inventory(&env) {
        let ui = blizzard_ui_dir();
        for addon_name in BLIZZARD_ADDONS {
            if *addon_name == "Blizzard_StoreUI"
                && matches!(
                    wow_ui_sim::client_profile::ACTIVE,
                    wow_ui_sim::client_profile::ClientProfile::Retail
                        | wow_ui_sim::client_profile::ClientProfile::Ptr
                )
            {
                // PTR/Retail use CatalogShop for the GameMenu store button, not legacy StoreFrame.
                for catalog_addon in [
                    "Blizzard_CatalogShopSharedUtil",
                    "Blizzard_CatalogShopSharedTemplates",
                    "Blizzard_CatalogShop",
                ] {
                    super::load_required_blizzard_addon(&env, &ui, catalog_addon);
                }
            }
            super::load_required_blizzard_addon(&env, &ui, addon_name);
        }
    }

    env.apply_post_load_workarounds();

    fire_login_events(&env);
    fire_player_entering_world(&env, true, false);
    for event in [
        "UPDATE_BINDINGS",
        "DISPLAY_SIZE_CHANGED",
        "UI_SCALE_CHANGED",
    ] {
        let _ = env.fire_event(event);
    }

    env
}
