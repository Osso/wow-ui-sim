#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-mists"
))]
use std::path::PathBuf;

use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::paths::default_blizzard_ui_addons_path;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;

fn blizzard_ui_dir() -> PathBuf {
    default_blizzard_ui_addons_path().expect("Blizzard UI cache should be available")
}

fn black_market_toc() -> PathBuf {
    blizzard_ui_dir().join("Blizzard_BlackMarketUI/Blizzard_BlackMarketUI.toc")
}

fn load_full_game_ui() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);

    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![blizzard_ui_dir()];
    }

    wow_ui_sim::xml::register_intrinsic_templates();

    let ui = blizzard_ui_dir();
    let addons = discover_blizzard_addons_for_screen(&ui, ScreenKind::Game);
    for (name, toc_path) in &addons {
        load_addon(&env.loader_env(), toc_path)
            .unwrap_or_else(|err| panic!("[load {name}] FAILED: {err}"));
    }

    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

#[test]
fn c_black_market_namespace_is_registered() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    let registered: bool = env
        .eval(
            "return type(C_BlackMarket) == 'table' \
             and type(C_BlackMarket.Close) == 'function' \
             and type(C_BlackMarket.RequestItems) == 'function' \
             and type(C_BlackMarket.ItemPlaceBid) == 'function' \
             and type(C_BlackMarket.IsViewOnly) == 'function' \
             and type(C_BlackMarket.GetNumItems) == 'function' \
             and type(C_BlackMarket.GetHotItem) == 'function' \
             and type(C_BlackMarket.GetItemInfoByID) == 'function' \
             and type(C_BlackMarket.GetItemInfoByIndex) == 'function'",
        )
        .expect("namespace probe should succeed");
    assert!(
        registered,
        "C_BlackMarket should expose all 8 functions used by the UI"
    );
}

#[test]
fn black_market_global_strings_exist() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    let strings_present: bool = env
        .eval(
            "return type(BLACK_MARKET_AUCTION_CONFIRMATION) == 'string' \
             and type(BLACK_MARKET_HOT_ITEM_TIME_LEFT) == 'string' \
             and type(BLACK_MARKET_YOUR_BID) == 'string' \
             and type(AUCTION_TIME_LEFT0) == 'string' \
             and type(AUCTION_TIME_LEFT4) == 'string' \
             and type(AUCTION_TIME_LEFT0_DETAIL) == 'string' \
             and type(AUCTION_TIME_LEFT4_DETAIL) == 'string'",
        )
        .expect("global strings probe should succeed");
    assert!(
        strings_present,
        "BLACK_MARKET_* and AUCTION_TIME_LEFT* global strings should be defined"
    );
}

prefork_full_ui_case! {
fn blizzard_black_market_ui_loads_without_errors(env: &WowLuaEnv) {

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    load_addon(&env.loader_env(), &black_market_toc())
        .expect("Blizzard_BlackMarketUI should load via Rust loader");

    let load_errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        load_errors.is_empty(),
        "Blizzard_BlackMarketUI emitted Lua errors during load:\n  {}",
        load_errors.join("\n  ")
    );

    let frames_present: bool = env
        .eval(
            "return BlackMarketFrame ~= nil \
             and BlackMarketBidPrice ~= nil \
             and BlackMarketMoneyFrame ~= nil \
             and type(BlackMarketItemMixin) == 'table' \
             and type(BlackMarketFrame_OnEvent) == 'function' \
             and type(BlackMarketFrame_OnShow) == 'function' \
             and type(BlackMarketFrame_OnHide) == 'function' \
             and type(BlackMarketScrollFrame_Update) == 'function' \
             and type(BlackMarketFrame_UpdateBidButton) == 'function'",
        )
        .expect("frame/mixin query should succeed");
    assert!(
        frames_present,
        "BlackMarket frames, mixin, and globals should be defined after load"
    );
}
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_black_market_does_not_publish_reversed_hide_wrapper() {
    let env = load_full_game_ui();
    load_addon(&env.loader_env(), &black_market_toc()).expect("BlackMarketUI should load");

    let result: (String, String, bool, bool) = env
        .eval(
            r#"
            BlackMarketFrame:Show()
            local playedSound
            local originalPlaySound = PlaySound
            PlaySound = function(soundKitID)
                playedSound = soundKitID
            end
            HideBlackMarketFrame()
            PlaySound = originalPlaySound
            return type(BlackMarketFrame_Hide), type(HideBlackMarketFrame),
                not BlackMarketFrame:IsShown(),
                playedSound == SOUNDKIT.AUCTION_WINDOW_CLOSE
            "#,
        )
        .expect("black market hide wrapper behavior should be queryable");
    assert_eq!(
        result,
        ("function".to_string(), "function".to_string(), true, true),
        "PTR BlackMarketUI bootstrap.lua:10-16 exposes a working interaction hide delegate"
    );
}

prefork_full_ui_case! {
fn black_market_show_runs_without_errors(env: &WowLuaEnv) {

    load_addon(&env.loader_env(), &black_market_toc()).expect("BlackMarketUI should load");

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    env.exec("BlackMarketFrame_Show(); BlackMarketFrame_Hide()")
        .expect("Show/Hide should run");

    let errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        errors.is_empty(),
        "BlackMarketFrame Show/Hide emitted Lua errors:\n  {}",
        errors.join("\n  ")
    );
}
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn mainline_black_market_bootstrap_hide_wrapper_hides_the_open_frame() {
    let env = load_full_game_ui();
    load_addon(&env.loader_env(), &black_market_toc()).expect("BlackMarketUI should load");

    let result: (String, bool) = env
        .eval(
            r#"
            local frame = BlackMarketFrame
            local received
            local originalHide = HideUIPanel
            HideUIPanel = function(value) received = value end
            HideBlackMarketFrame()
            HideUIPanel = originalHide
            return type(HideBlackMarketFrame), received == frame
            "#,
        )
        .expect("selected BlackMarket bootstrap hide wrapper should run");
    assert_eq!(result, ("function".to_string(), true));
}

#[cfg(feature = "client-mists")]
const ONE_LISTING: &str = r#"{"items":[{"marketID":701,"itemID":19019,"name":"Supplied Relic",
    "texture":"Interface\\Icons\\INV_Misc_Gem_01","quantity":1,"itemType":"Armor","usable":true,
    "level":80,"levelType":"item level","sellerName":"Seller One","minBid":10000,
    "minIncrement":10000,"currBid":20000,"youHaveHighBid":false,"numBids":1,"timeLeft":2,
    "link":"item:19019","quality":4}],"hotItemMarketID":701,"viewOnly":false}"#;

/// `PlayerInteractionFrameManager.lua:122` loads and shows the panel at the interaction event. No stock
/// file registers `BLACK_MARKET_OPEN`, so the branch in `Mists/UIParent.lua:1181` does not run.
#[cfg(feature = "client-mists")]
#[test]
fn the_mists_interaction_event_loads_and_shows_the_stock_panel() {
    let env = load_full_game_ui();
    let loaded_before: bool = env.eval("return BlackMarketFrame ~= nil").unwrap();
    assert!(!loaded_before, "the panel must load on demand");
    env.state().borrow_mut().lua_errors.clear();

    env.exec(&format!(
        "A_Admin.SetBlackMarketState([[{ONE_LISTING}]])
         A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.BlackMarketAuctioneer)"
    ))
    .expect("the host opens the black market");
    let open: (bool, String, String, i64) = env
        .eval(
            "local rows = {}
             BlackMarketFrame.ScrollBox:ForEachFrame(function(row) rows[#rows + 1] = row.Name:GetText() end)
             return BlackMarketFrame:IsVisible(), table.concat(rows, '|'),
                 BlackMarketFrame.HotDeal.Name:GetText(), C_BlackMarket.GetNumItems()",
        )
        .expect("the open panel");
    let relic = "Supplied Relic".to_string();
    assert_eq!(open, (true, relic.clone(), relic, 1));

    env.exec("HideUIPanel(BlackMarketFrame)").unwrap();
    let closed: (bool, i64) = env
        .eval("return BlackMarketFrame:IsShown(), select('#', C_BlackMarket.GetNumItems())")
        .unwrap();
    assert_eq!(closed, (false, 0));
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}
