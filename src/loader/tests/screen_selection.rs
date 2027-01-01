#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
use std::path::PathBuf;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
use crate::loader::discover_blizzard_addons_for_screen;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
use crate::screen::ScreenKind;

// These discover actual named addons, not same-named native frames.
// Wrath manifest1-382/cache ships none of their required packaged addons.
post_wrath_ui_fixture! {
fn blizzard_ui_dir() -> PathBuf {
    crate::client_profile::blizzard_ui_addons_dir_under(std::path::Path::new(env!(
        "WOW_UI_SIM_SOURCE_ROOT"
    )))
}

fn addon_names(screen: ScreenKind) -> Vec<String> {
    discover_blizzard_addons_for_screen(&blizzard_ui_dir(), screen)
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

#[test]
fn game_screen_discovers_game_addons_not_glue_base() {
    let addons = addon_names(ScreenKind::Game);
    assert!(addons.iter().any(|name| name == "Blizzard_UIParent"));
    assert!(!addons.iter().any(|name| name == "Blizzard_GlueParent"));
    assert!(!addons.iter().any(|name| name == "Blizzard_GlueXML"));
}

#[test]
fn login_screen_discovers_glue_addons_not_game_base() {
    let addons = addon_names(ScreenKind::Login);
    assert!(addons.iter().any(|name| name == "Blizzard_GlueParent"));
    assert!(addons.iter().any(|name| name == "Blizzard_GlueXML"));
    assert!(!addons.iter().any(|name| name == "Blizzard_UIParent"));
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::WowForever
            | crate::client_profile::ClientProfile::Ptr
    ) {
        assert!(!addons.iter().any(|name| name == "Blizzard_CharacterCreate"));
        assert!(
            !addons
                .iter()
                .any(|name| name == "Blizzard_CharacterCustomize")
        );
    }
}

#[test]
fn character_select_screen_uses_glue_addon_set() {
    let addons = addon_names(ScreenKind::CharacterSelect);
    assert!(addons.iter().any(|name| name == "Blizzard_GlueParent"));
    assert!(addons.iter().any(|name| name == "Blizzard_GlueXML"));
    assert!(!addons.iter().any(|name| name == "Blizzard_UIParent"));
}

character_create_ui_fixture! {
#[test]
fn character_select_screen_includes_character_create() {
    let addons = addon_names(ScreenKind::CharacterSelect);
    assert!(addons.iter().any(|name| name == "Blizzard_CharacterCreate"));
}
}

#[test]
fn character_create_screen_uses_glue_addon_set() {
    let addons = addon_names(ScreenKind::CharacterCreate);
    assert!(addons.iter().any(|name| name == "Blizzard_GlueParent"));
    assert!(addons.iter().any(|name| name == "Blizzard_GlueXML"));
    assert!(!addons.iter().any(|name| name == "Blizzard_UIParent"));
}

character_create_ui_fixture! {
#[test]
fn character_create_screen_includes_character_create() {
    let addons = addon_names(ScreenKind::CharacterCreate);
    assert!(addons.iter().any(|name| name == "Blizzard_CharacterCreate"));
}
}

}

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-ptr"))]
#[test]
fn real_glue_load_first_addons_sort_before_non_load_first_addons() {
    let addons = addon_names(ScreenKind::Login);

    let glue_menu_frame = addons
        .iter()
        .position(|name| name == "Blizzard_GlueMenuFrame")
        .expect("Blizzard_GlueMenuFrame should be present");
    let login_warning_dialogs = addons
        .iter()
        .position(|name| name == "Blizzard_LoginWarningDialogs")
        .expect("Blizzard_LoginWarningDialogs should be present");

    // Pinned `Blizzard_GlueMenuFrame_Classic.toc:4` depends on
    // `Blizzard_LoginWarningDialogs`, so classic profiles must load the
    // dependency first regardless of LoadFirst. The Mainline variant depends on
    // GlueXMLBase/GlueParent only, so LoadFirst then sorts it ahead.
    let classic_dependency = matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Mists
            | crate::client_profile::ClientProfile::Era
            | crate::client_profile::ClientProfile::Anniversary
    );
    if classic_dependency {
        assert!(
            login_warning_dialogs < glue_menu_frame,
            "pinned GlueMenuFrame_Classic.toc:4 dependency must load before the dependent",
        );
    } else {
        assert!(
            glue_menu_frame < login_warning_dialogs,
            "Blizzard_GlueMenuFrame is tagged LoadFirst and should sort before comparable non-LoadFirst glue addons",
        );
    }
}
}
