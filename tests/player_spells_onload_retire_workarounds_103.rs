#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;

const BOOTSTRAP_OWNERS: &str = r#"
    local function original(fn, suffix)
        local source = debug.getinfo(fn, 'S').source:gsub('\\', '/')
        assert(source:find(suffix, 1, true), source)
    end
    original(PlayerSpellsUtil.OpenToClassTalentsTab, 'Blizzard_FrameXMLUtil/Mainline/PlayerSpellsUtil.lua')
    original(PlayerSpellsFrame_LoadUI, 'Blizzard_PlayerSpells/Blizzard_PlayerSpells_Bootstrap.lua')
    assert(not C_AddOns.IsAddOnLoaded('Blizzard_PlayerSpells'))
    assert(PlayerSpellsFrame_LoadUI())
    assert(C_AddOns.IsAddOnLoaded('Blizzard_PlayerSpells'))
"#;

const CHILD_ONLOAD_STATE: &str = r#"
    assert(type(PlayerSpellsFrame.internalTabTracker) == 'table')
    assert(type(PlayerSpellsFrame.frameTabsToTabID) == 'table')
    local tabs = PlayerSpellsUtil.FrameTabs
    assert(PlayerSpellsFrame.frameTabsToTabID[tabs.ClassTalents] == PlayerSpellsFrame.talentTabID)
    assert(PlayerSpellsFrame.frameTabsToTabID[tabs.SpellBook] == PlayerSpellsFrame.spellBookTabID)
    assert(PlayerSpellsFrame.frameTabsToTabID[tabs.ClassSpecializations] == PlayerSpellsFrame.specTabID)
    local talents = PlayerSpellsFrame.TalentsFrame
    assert(type(talents.initialBasePanOffsetX) == 'number')
    assert(type(talents.FxModelScene.cameras) == 'table')
    local book = PlayerSpellsFrame.SpellBookFrame
    assert(type(book.internalTabTracker) == 'table')
    assert(type(book.categoryMixins) == 'table' and #book.categoryMixins > 0)
    assert(type(book.PagedSpellsFrame) == 'table')
"#;

const PVP_SLOT_STATE: &str = r#"
    local slots = PlayerSpellsFrame.TalentsFrame.PvPTalentSlotTray.Slots
    assert(type(slots) == 'table' and #slots == 3)
    for index, slot in ipairs(slots) do
        assert(slot.slotIndex == index)
        assert(type(slot.predictedSetting) == 'table')
        assert(slot.slotNewState == 1)
    end
"#;

const OPEN_TABS: &str = r#"
    A_Admin.SetSpecSelectionEnabled(true)
    PlayerSpellsUtil.OpenToClassTalentsTab()
    assert(PlayerSpellsFrame:IsShown())
    assert(PlayerSpellsFrame:IsFrameTabActive(PlayerSpellsUtil.FrameTabs.ClassTalents))
    assert(PlayerSpellsFrame.TalentsFrame:IsVisible())
    PlayerSpellsUtil.OpenToSpellBookTab()
    assert(PlayerSpellsFrame:IsFrameTabActive(PlayerSpellsUtil.FrameTabs.SpellBook))
    assert(PlayerSpellsFrame.SpellBookFrame:IsVisible())
    PlayerSpellsUtil.OpenToClassSpecializationsTab()
    assert(PlayerSpellsFrame:IsFrameTabActive(PlayerSpellsUtil.FrameTabs.ClassSpecializations))
    assert(PlayerSpellsFrame.SpecFrame:IsVisible())
"#;

fn game_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    let ui = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available");
    env.state().borrow_mut().addon_base_paths = vec![ui];
    crate::common::supply_empty_forever_spellbook_outfits(&env);
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

fn assert_no_lua_errors(env: &WowLuaEnv, stage: &str) {
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "{stage} Lua errors: {errors:?}");
}

fn assert_profile_frame_owners(env: &WowLuaEnv) {
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    env.exec(PVP_SLOT_STATE)
        .expect("original PvP tray and slot OnLoad handlers should initialize slots");
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    env.exec("assert(type(PlayerSpellsFrame.SpecFrame.SpecContentFramePool) == 'table')")
        .expect("original ClassSpecFrameMixin OnLoad should create the spec pool");
    #[cfg(feature = "client-wowforever")]
    env.exec("assert(PlayerSpellsFrame.SpecFrame.SpecContentFramePool == nil)")
        .expect("Camelot ships a stub ClassSpecFrameTemplate without an OnLoad mixin");
}

#[test]
fn fresh_environment_has_no_playerspells_bootstrap() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    let globals: (String, String, String) = env
        .eval(
            r#"
            return type(rawget(_G, 'PlayerSpellsUtil')),
                type(rawget(_G, 'PlayerSpellsFrame_LoadUI')),
                type(rawget(_G, 'TogglePlayerSpellsFrame'))
            "#,
        )
        .expect("fresh environment global probe should run");
    assert_eq!(
        globals,
        ("nil".into(), "nil".into(), "nil".into()),
        "fresh env must not seed PlayerSpells globals before Blizzard addons load"
    );
}

#[test]
fn original_playerspells_load_runs_child_onloads_before_tab_use() {
    let env = game_env();
    env.state().borrow_mut().lua_errors.clear();
    env.exec(BOOTSTRAP_OWNERS)
        .expect("shipped PlayerSpells bootstrap and util own the load entry points");
    env.exec(CHILD_ONLOAD_STATE)
        .expect("XML OnLoad initializes child frames before TrySetTab");
    assert_profile_frame_owners(&env);
    assert_no_lua_errors(&env, "post-load");
    env.exec(OPEN_TABS)
        .expect("original openers switch to the original tabs");
    assert_no_lua_errors(&env, "post-open");
}
