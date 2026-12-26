//! Mists 5.5.4 fires `ADDON_LOADED` of `Blizzard_UIParent` before it loads the two addons
//! that name it in `## LoadWith`.
#![cfg(feature = "client-mists")]

use crate::common::blizzard_addon_harness::{
    blizzard_ui_dir, new_blizzard_addon_env, register_load_with_followers,
};
use wow_ui_sim::loader::{
    StartupAddonLoadKind, discover_blizzard_addon_closure_for_screen_with_overrides,
    load_startup_addon,
};
use wow_ui_sim::screen::ScreenKind;

const OBSERVER: &str = r#"
    loadedAddons = {}
    local observer = CreateFrame("Frame")
    observer:RegisterEvent("ADDON_LOADED")
    observer:SetScript("OnEvent", function(_, _, name)
        loadedAddons[#loadedAddons + 1] = name
    end)
"#;

const ORDER: &str = r#"
    local position, count = {}, {}
    for index, name in ipairs(loadedAddons) do
        position[name] = index
        count[name] = (count[name] or 0) + 1
    end
    for _, name in ipairs({ "Blizzard_UIParent", "Blizzard_UIErrorsFrame", "Blizzard_UIParentPanelManager" }) do
        assert(count[name] == 1, name .. " events: " .. tostring(count[name]))
    end
    assert(position.Blizzard_UIParent < position.Blizzard_UIErrorsFrame)
    assert(position.Blizzard_UIParent < position.Blizzard_UIParentPanelManager)
    -- The followers register their events and functions while their files load.
    assert(UIErrorsFrame:IsEventRegistered("UI_ERROR_MESSAGE"))
    assert(UIPanelWindows.GameMenuFrame ~= nil)
"#;

#[test]
fn mists_ui_parent_followers_load_after_its_addon_loaded() {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    env.exec(OBSERVER).expect("observer installs");
    register_load_with_followers(&env, &ui);
    let closure = discover_blizzard_addon_closure_for_screen_with_overrides(
        &ui,
        ScreenKind::Game,
        &["Blizzard_UIParent"],
        &[],
    );
    for (name, toc_path) in closure {
        load_startup_addon(
            &env.loader_env(),
            &toc_path,
            StartupAddonLoadKind::Full,
            None,
        )
        .unwrap_or_else(|error| panic!("load {name}: {error}"));
    }

    env.exec(ORDER).expect("target event comes first");
}
