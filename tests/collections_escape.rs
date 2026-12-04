#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn collections_journal_opened_to_heirlooms_closes_on_escape(env: &WowLuaEnv) {

    let (loaded, reason): (bool, Option<String>) = env
        .eval(
            r#"
            local loaded, reason = C_AddOns.LoadAddOn("Blizzard_Collections")
            return loaded, reason
            "#,
        )
        .expect("Blizzard_Collections load result should be readable");
    assert!(
        loaded,
        "Blizzard_Collections should load explicitly, reason: {}",
        reason.unwrap_or_else(|| "<nil>".to_string())
    );

    let missing_surface: String = env
        .eval(
            r#"
            local missing = {}
            local function requireSurface(available, name)
                if not available then
                    table.insert(missing, name)
                end
            end

            requireSurface(CollectionsJournal ~= nil, "CollectionsJournal")
            requireSurface(HeirloomsJournal ~= nil, "HeirloomsJournal")
            requireSurface(GameMenuFrame ~= nil, "GameMenuFrame")
            requireSurface(type(Menu) == "table", "Menu")
            requireSurface(type(Menu.GetManager) == "function", "Menu.GetManager")
            requireSurface(Menu.GetManager() ~= nil, "Menu manager")
            requireSurface(type(ToggleCollectionsJournal) == "function", "ToggleCollectionsJournal")
            requireSurface(COLLECTIONS_JOURNAL_TAB_INDEX_HEIRLOOMS == 4, "Heirlooms tab index")

            return table.concat(missing, ", ")
            "#,
        )
        .expect("real Collections and game-menu surface should be readable");
    assert!(
        missing_surface.is_empty(),
        "full game UI is missing required Blizzard surface: {missing_surface}"
    );

    env.exec("ToggleCollectionsJournal(COLLECTIONS_JOURNAL_TAB_INDEX_HEIRLOOMS)")
        .expect("real ToggleCollectionsJournal should open Heirlooms");

    let opened_to_heirlooms: bool = env
        .eval(
            r#"
            return CollectionsJournal:IsShown()
                and HeirloomsJournal:IsShown()
                and PanelTemplates_GetSelectedTab(CollectionsJournal) == COLLECTIONS_JOURNAL_TAB_INDEX_HEIRLOOMS
                and not GameMenuFrame:IsShown()
            "#,
        )
        .expect("opened Collections state should be readable");
    assert!(
        opened_to_heirlooms,
        "real CollectionsJournal should open to the visible Heirlooms panel while GameMenu stays hidden"
    );

    env.send_key_press("ESCAPE", None)
        .expect("ESCAPE dispatch should succeed");

    let closed_without_menu: (bool, bool) = env
        .eval(
            r#"
            return not CollectionsJournal:IsShown(),
                not GameMenuFrame:IsShown()
            "#,
        )
        .expect("closed Collections state should be readable");
    assert_eq!(
        closed_without_menu,
        (true, true),
        "ESCAPE should close the real CollectionsJournal without opening GameMenuFrame"
    );
}
}
