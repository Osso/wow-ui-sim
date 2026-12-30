#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-mists"
))]

use std::path::PathBuf;

use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::paths::default_blizzard_ui_addons_path;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;

const TWO_LISTINGS_STATE: &str = r#"{"items":[
    {"marketID":701,"itemID":19019,"name":"Supplied Relic","texture":"Interface\\Icons\\INV_Misc_Gem_01","quantity":1,"itemType":"Armor","usable":true,"level":80,"levelType":"item level","sellerName":"Seller One","minBid":10000,"minIncrement":10000,"currBid":20000,"youHaveHighBid":false,"numBids":1,"timeLeft":2,"link":"item:19019","quality":4},
    {"marketID":702,"itemID":19020,"name":"Supplied Blade","texture":"Interface\\Icons\\INV_Sword_04","quantity":2,"itemType":"Weapon","usable":true,"level":90,"levelType":"item level","sellerName":"Seller Two","minBid":30000,"minIncrement":5000,"currBid":10000,"youHaveHighBid":false,"numBids":1,"timeLeft":4,"link":"item:19020","quality":3},
    {"marketID":704,"itemID":19021,"name":"Expired Artifact","texture":"Interface\\Icons\\INV_Misc_QuestionMark","quantity":1,"itemType":"Misc","usable":true,"level":1,"levelType":"item level","sellerName":"Seller Three","minBid":1000,"minIncrement":100,"currBid":500,"youHaveHighBid":false,"numBids":2,"timeLeft":0,"link":"item:19021","quality":2}
],"hotItemMarketID":702,"viewOnly":false}"#;

const DUPLICATE_HOT_ITEM_STATE: &str = r#"{"items":[{"marketID":711,"itemID":19022,"name":"Shared Relic","texture":"Interface\\Icons\\INV_Misc_Gem_01","quantity":1,"itemType":"Armor","usable":true,"level":80,"levelType":"item level","sellerName":"Shared Seller","minBid":20000,"minIncrement":10000,"currBid":10000,"youHaveHighBid":false,"numBids":1,"timeLeft":4,"link":"item:19022","quality":4}],"hotItemMarketID":711,"viewOnly":false}"#;

type BidState = (
    bool,
    bool,
    String,
    f64,
    bool,
    f64,
    bool,
    bool,
    String,
    bool,
    bool,
);

const BID_STATE_QUERY: &str = r#"
    local function submitBid(marketID, amount)
        A_Admin.AdvanceTime(1.25)
        C_BlackMarket.ItemPlaceBid(marketID, amount)
        A_Admin.AdvanceTime(.25)
    end
    submitBid(701, 20000)
    local _, _, _, _, _, _, _, _, _, _, rejectedIncrementBid,
        rejectedIncrementHigh, rejectedIncrementCount = C_BlackMarket.GetItemInfoByID(701)
    submitBid(701, 40000)
    local _, _, _, _, _, _, _, _, _, _, currentBid, highBid, bidCount =
        C_BlackMarket.GetItemInfoByID(701)
    local row701
    BlackMarketFrame.ScrollBox:ForEachFrame(function(button)
        if button.marketID == 701 then row701 = button end
    end)
    submitBid(702, 20000)
    local _, _, _, _, _, _, _, _, _, _, rejectedMinimumBid,
        rejectedMinimumHigh, rejectedMinimumCount = C_BlackMarket.GetItemInfoByID(702)
    local row702
    BlackMarketFrame.ScrollBox:ForEachFrame(function(button)
        if button.marketID == 702 then row702 = button end
    end)
    submitBid(704, 100000)
    local _, _, _, _, _, _, _, _, _, _, expiredBid, expiredHigh, expiredCount =
        C_BlackMarket.GetItemInfoByID(704)
    return rejectedIncrementBid == 20000 and not rejectedIncrementHigh
            and rejectedIncrementCount == 1,
        row701.YourBid:IsShown(), row701.CurrentBid.GoldButton.Text:GetText(),
        currentBid, highBid, bidCount,
        rejectedMinimumBid == 10000 and not rejectedMinimumHigh
            and rejectedMinimumCount == 1,
        row702.YourBid:IsShown(), row702.CurrentBid.GoldButton.Text:GetText(),
        C_BlackMarket.GetItemInfoByIndex(0) == nil,
        expiredBid == 500 and not expiredHigh and expiredCount == 2
"#;

fn blizzard_ui_dir() -> PathBuf {
    default_blizzard_ui_addons_path().expect("Blizzard UI cache should be available")
}

fn load_game_ui(env: &WowLuaEnv) {
    wow_ui_sim::xml::register_intrinsic_templates();
    let ui = blizzard_ui_dir();
    for (name, toc) in discover_blizzard_addons_for_screen(&ui, ScreenKind::Game) {
        load_addon(&env.loader_env(), &toc)
            .unwrap_or_else(|err| panic!("[load {name}] FAILED: {err}"));
    }
    crate::common::load_startup_bootstraps(env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(env, ScreenKind::Game);
}

fn load_black_market_ui(env: &WowLuaEnv) {
    let toc = blizzard_ui_dir().join("Blizzard_BlackMarketUI/Blizzard_BlackMarketUI.toc");
    load_addon(&env.loader_env(), &toc).expect("BlackMarketUI should load on demand");
}

fn load_game_ui_with_black_market() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);
    load_game_ui(&env);
    load_black_market_ui(&env);
    env
}

fn open_black_market(env: &WowLuaEnv, state_json: &str) {
    env.exec(&format!("A_Admin.SetBlackMarketState([[{state_json}]])"))
        .expect("supplied Black Market data should open the Blizzard panel");
    env.process_timers()
        .expect("the list should come at the next timer pass");
}

fn assert_black_market_rows(env: &WowLuaEnv) {
    let (rows, hot_name): (String, String) = env
        .eval("local n = {}; BlackMarketFrame.ScrollBox:ForEachFrame(function(b) n[#n + 1] = b.Name:GetText() end); return table.concat(n, '|'), BlackMarketFrame.HotDeal.Name:GetText()")
        .expect("Blizzard Black Market rows should be readable");
    assert_eq!(rows, "Supplied Relic|Supplied Blade|Expired Artifact");
    assert_eq!(hot_name, "Supplied Blade");
}

fn assert_black_market_bid_state(env: &WowLuaEnv) {
    env.exec("A_Admin.SetManualClock(100); A_Admin.SetMoney(60000)")
        .unwrap();
    let state: BidState = env
        .eval(BID_STATE_QUERY)
        .expect("Blizzard bids should update accepted rows and reject invalid bids");
    assert_eq!(
        state,
        (
            true,
            true,
            "4".into(),
            40000.0,
            true,
            2.0,
            true,
            false,
            "1".into(),
            true,
            true
        )
    );
}

#[test]
fn blizzard_black_market_bid_results_enforce_minimums_and_refresh_rows() {
    let env = load_game_ui_with_black_market();
    open_black_market(&env, TWO_LISTINGS_STATE);
    assert_black_market_rows(&env);
    assert_black_market_bid_state(&env);
}

#[test]
fn black_market_queries_return_no_values_without_interaction() {
    let env = load_game_ui_with_black_market();
    let closed: (i64, i64, i64, i64, i64, i64) = env
        .eval("return select('#', C_BlackMarket.GetNumItems()), select('#', C_BlackMarket.IsViewOnly()), select('#', C_BlackMarket.GetHotItem()), select('#', C_BlackMarket.GetItemInfoByID(701)), select('#', C_BlackMarket.GetItemInfoByIndex(1)), select('#', C_BlackMarket.RequestItems())")
        .unwrap();
    assert_eq!(closed, (0, 0, 0, 0, 0, 0));

    open_black_market(&env, TWO_LISTINGS_STATE);
    let open: (i64, i64, i64, i64, i64) = env
        .eval("return select('#', C_BlackMarket.GetNumItems()), select('#', C_BlackMarket.IsViewOnly()), select('#', C_BlackMarket.GetHotItem()), select('#', C_BlackMarket.GetItemInfoByID(701)), select('#', C_BlackMarket.GetItemInfoByIndex(2))")
        .unwrap();
    assert_eq!(open, (1, 1, 17, 17, 17));

    let close_values: i64 = env
        .eval("return select('#', C_BlackMarket.Close())")
        .unwrap();
    assert_eq!(close_values, 0);
    let closed_again: (i64, i64) = env
        .eval("return select('#', C_BlackMarket.GetNumItems()), select('#', C_BlackMarket.GetHotItem())")
        .unwrap();
    assert_eq!(closed_again, (0, 0));
}

#[test]
fn setting_black_market_bid_enables_bid_button_after_selecting_listing() {
    let env = load_game_ui_with_black_market();
    open_black_market(&env, TWO_LISTINGS_STATE);
    env.exec(
        r#"
            A_Admin.SetMoney(1000000)
            BlackMarketTextChanges = {}
            BlackMarketBidPrice.gold:HookScript('OnTextChanged', function(_, userInput)
                table.insert(BlackMarketTextChanges, userInput)
            end)
            BlackMarketFrame.ScrollBox:ForEachFrame(function(button)
                if button.marketID == 701 then button:Click() end
            end)
        "#,
    )
    .expect("selecting a listing should run the original Black Market handler");
    env.fire_on_update(0.016).unwrap();
    let first_change: (f64, bool, bool) = env
        .eval(
            "return #BlackMarketTextChanges, BlackMarketTextChanges[1], BlackMarketFrame.BidButton:IsEnabled()",
        )
        .expect("the first Black Market bid amount should notify the EditBox consumer");
    assert_eq!(first_change, (1.0, false, true));

    env.exec("MoneyInputFrame_SetCopper(BlackMarketBidPrice, 40000)")
        .expect("setting a second bid amount should run Blizzard handlers");
    env.fire_on_update(0.016).unwrap();
    let second_change: (f64, bool, bool) = env
        .eval(
            "return #BlackMarketTextChanges, BlackMarketTextChanges[2], BlackMarketFrame.BidButton:IsEnabled()",
        )
        .expect("the second Black Market bid amount should notify the EditBox consumer");
    assert_eq!(second_change, (2.0, false, true));

    env.exec("BlackMarketBidPrice.gold:SetNumber(4)")
        .expect("setting the current number again should remain valid");
    env.fire_on_update(0.016).unwrap();
    let unchanged_change_count: f64 = env
        .eval("return #BlackMarketTextChanges")
        .expect("the unchanged number callback count should be readable");
    assert_eq!(unchanged_change_count, 2.0);
}

#[test]
fn fresh_money_input_frame_set_copper_dispatches_in_the_next_update() {
    let env = WowLuaEnv::new().expect("simulator should initialize");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);
    load_game_ui(&env);
    env.fire_on_update(0.016).unwrap();
    let errors_before = env.state().borrow().lua_errors.len();
    env.exec(
        r#"
            -- The Classic file finds the edit boxes by the name of the frame (MoneyInputFrame.lua:64).
            FreshMoneyInputFrame = CreateFrame("Frame", "FreshMoneyInputFrame", UIParent, "MoneyInputFrameTemplate")
            FreshMoneyInputFrame.changes = {}
            FreshMoneyInputFrame.callReturned = false
            FreshMoneyInputFrame.gold:HookScript("OnTextChanged", function()
                table.insert(FreshMoneyInputFrame.changes, FreshMoneyInputFrame.callReturned)
            end)
            MoneyInputFrame_SetCopper(FreshMoneyInputFrame, 40000)
            FreshMoneyInputFrame.callReturned = true
        "#,
    )
    .expect("SetCopper on a new MoneyInputFrame should return without an error");
    env.fire_on_update(0.016).unwrap();
    let after_return: (f64, bool, bool) = env
        .eval(
            "return #FreshMoneyInputFrame.changes, FreshMoneyInputFrame.changes[1], FreshMoneyInputFrame.expectChanges == nil",
        )
        .expect("the text handler should run in the next update");
    assert_eq!(after_return, (1.0, true, true));
    assert_eq!(env.state().borrow().lua_errors.len(), errors_before);
}

#[test]
fn blizzard_black_market_hot_item_can_match_listing_market_id() {
    let env = load_game_ui_with_black_market();
    env.exec("A_Admin.SetManualClock(100); A_Admin.SetMoney(60000)")
        .unwrap();
    open_black_market(&env, DUPLICATE_HOT_ITEM_STATE);
    let copies: (bool, bool, bool) = env
        .eval(
            r#"
                A_Admin.AdvanceTime(1.25)
                C_BlackMarket.ItemPlaceBid(711, 30000)
                A_Admin.AdvanceTime(.25)
                local _, _, _, _, _, _, _, _, _, _, listingBid, listingHigh, listingCount,
                    _, _, listingMarketID = C_BlackMarket.GetItemInfoByID(711)
                local _, _, _, _, _, _, _, _, _, _, hotBid, hotHigh, hotCount,
                    _, _, hotMarketID = C_BlackMarket.GetHotItem()
                local row
                BlackMarketFrame.ScrollBox:ForEachFrame(function(button)
                    if button.marketID == 711 then row = button end
                end)
                return listingMarketID == hotMarketID and listingBid == hotBid
                    and listingHigh == hotHigh and listingCount == hotCount,
                    row.YourBid:IsShown(),
                    BlackMarketFrame.HotDeal.BlackMarketHotItemBidPrice.YourBid:IsShown()
            "#,
        )
        .expect("listing and hot-item copies should stay synchronized after bidding");
    assert_eq!(copies, (true, true, true));
}

#[test]
fn blizzard_black_market_view_only_hides_bid_controls() {
    let env = load_game_ui_with_black_market();
    open_black_market(
        &env,
        r#"{"items":[],"hotItemMarketID":null,"viewOnly":true}"#,
    );
    let controls: (bool, bool) = env
        .eval("return C_BlackMarket.IsViewOnly(), BlackMarketFrame.BidButton:IsShown()")
        .expect("view-only state and bid control should be queryable");
    assert_eq!(controls, (true, false));
}

const MARKET_CONTROLS: &str = r#"
    local frame = BlackMarketFrame
    local function row(id)
        local found
        frame.ScrollBox:ForEachFrame(function(button)
            if button.marketID == id and button:IsVisible() then found = button end
        end)
        return assert(found, 'expected a visible auction row: '..id)
    end
    local function acceptBid(id, amount, balance)
        A_Admin.SetMoney(60000)
        A_Admin.AdvanceTime(1)
        row(id):Click()
        A_Admin.AdvanceTime(.25)
        MoneyInputFrame_SetCopper(BlackMarketBidPrice, amount)
        A_Admin.AdvanceTime(.25)
        assert(frame.BidButton:IsEnabled(), 'funded bid must open the confirmation for '..id)
        frame.BidButton:Click()
        local popup = assert(StaticPopup_FindVisible('BID_BLACKMARKET'))
        assert(popup.data.bid == amount and popup.data.auctionID == id)
        A_Admin.SetMoney(balance)
        popup:GetButton1():Click()
        A_Admin.AdvanceTime(.25)
        local _, _, _, _, _, _, _, _, _, _, bid, high, count = C_BlackMarket.GetItemInfoByID(id)
        return ('%d:%s:%d:%s'):format(bid, tostring(high), count, tostring(row(id).YourBid:IsShown()))
    end
"#;

#[test]
fn black_market_confirm_rechecks_available_money() {
    let env = load_game_ui_with_black_market();
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    open_black_market(&env, TWO_LISTINGS_STATE);
    let result: (String, String, String, String) = env
        .eval(&format!(
            r#"{MARKET_CONTROLS}
            local first = acceptBid(701, 30000, 10000)
            local second = acceptBid(702, 40000, 20000)
            BlackMarketFrame_Hide()
            A_Admin.SetBlackMarketState([[{TWO_LISTINGS_STATE}]])
            return first, second, acceptBid(701, 30000, 60000), acceptBid(702, 40000, 60000)
        "#
        ))
        .unwrap();
    assert_eq!(
        result,
        (
            "20000:false:1:false".into(),
            "10000:false:1:false".into(),
            "30000:true:2:true".into(),
            "40000:true:2:true".into(),
        )
    );
}

#[cfg(feature = "gui")]
const MARKET_HOVER: &str = r#"
    local cell = row(id).TimeLeft
    assert(cell:IsVisible())
    A_Admin.SetMouseOverFrame(cell)
    cell:GetScript('OnEnter')(cell, true)
    assert(GameTooltip:IsVisible() and GameTooltip:NumLines() == 1)
"#;

#[cfg(feature = "gui")]
#[test]
fn black_market_time_hover_sizes_both_duration_tooltips() {
    let env = load_game_ui_with_black_market();
    open_black_market(&env, TWO_LISTINGS_STATE);
    let mut fonts = wow_ui_sim::render::font::WowFontSystem::new();
    let cases = [
        (701, "AUCTION_TIME_LEFT2_DETAIL"),
        (702, "AUCTION_TIME_LEFT4_DETAIL"),
    ];
    for (id, localized_text) in cases {
        env.exec("GameTooltip:Hide()").unwrap();
        env.exec(&format!("local id = {id}\n{MARKET_CONTROLS}{MARKET_HOVER}"))
            .unwrap();
        let expected: String = env.eval(&format!("return {localized_text}")).unwrap();
        assert_duration_render(&env, &mut fonts, &expected);
    }
}

#[cfg(all(feature = "gui", feature = "client-wowforever"))]
#[test]
fn forever_black_market_time_hover_sizes_before_the_next_update() {
    let env = load_game_ui_with_black_market();
    open_black_market(&env, TWO_LISTINGS_STATE);
    let mut fonts = wow_ui_sim::render::font::WowFontSystem::new();
    let mut sizes = Vec::new();
    for (id, text) in [
        (701, "AUCTION_TIME_LEFT2_DETAIL"),
        (702, "AUCTION_TIME_LEFT4_DETAIL"),
    ] {
        env.exec("GameTooltip:Hide(); GameTooltip:SetSize(1, 1)")
            .unwrap();
        let size: (f64, f64) = env.eval(&format!(
            "local id = {id}\n{MARKET_CONTROLS}{MARKET_HOVER}\nreturn GameTooltip:GetWidth(), GameTooltip:GetHeight()"
        )).unwrap();
        sizes.push(size);
        let expected: String = env.eval(&format!("return {text}")).unwrap();
        assert_duration_render(&env, &mut fonts, &expected);
    }
    assert!(
        sizes.iter().all(|&(w, h)| w > 1.0 && h > 1.0),
        "hover must size both tooltips immediately: {sizes:?}"
    );
}

#[cfg(feature = "gui")]
fn assert_duration_render(
    env: &WowLuaEnv,
    fonts: &mut wow_ui_sim::render::font::WowFontSystem,
    expected: &str,
) {
    use sim_gui::iced_app::{compute_frame_rect, tooltip};
    let mut sim = env.state().borrow_mut();
    tooltip::prepare_tooltip_layout(&mut sim, fonts);
    let id = sim.widgets.get_id_by_name("GameTooltip").unwrap();
    let rect = compute_frame_rect(&sim.widgets, id, 1024.0, 768.0);
    let render_data = tooltip::collect_tooltip_data(&sim);
    let lines = &render_data[&id].lines;
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].left_text, expected);
    assert!(!lines[0].left_hidden, "duration text is hidden: {expected}");
    assert!(
        rect.width > 0.0 && rect.height > 0.0,
        "{expected}: {}x{}",
        rect.width,
        rect.height
    );
}

/// `BlackMarketFrame_UpdateHotItem` changes the card only for a featured item, so the old card stays.
#[test]
fn black_market_list_without_a_featured_item_keeps_the_old_card() {
    let env = load_game_ui_with_black_market();
    let input: serde_json::Value = serde_json::from_str(TWO_LISTINGS_STATE).unwrap();
    let cases = [1, 0].map(|count| {
        open_black_market(&env, TWO_LISTINGS_STATE);
        let before: (bool, String) = env
            .eval("local h = BlackMarketFrame.HotDeal; return h:IsVisible(), h.Name:GetText()")
            .unwrap();
        assert_eq!(before, (true, "Supplied Blade".into()));
        let items = &input["items"].as_array().unwrap()[..count];
        let snapshot = serde_json::json!({"items": items, "viewOnly": false});
        env.exec(&format!("A_Admin.SetBlackMarketState([[{snapshot}]])"))
            .unwrap();
        env.eval::<(bool, bool, i32, bool)>(MARKET_FEATURED_CARD)
            .unwrap()
    });
    assert_eq!(cases, [(true, true, 1, false), (true, true, 0, true)]);
}

#[cfg(feature = "client-wowforever")]
fn replay_market_transition(script: &str) {
    let env = load_game_ui_with_black_market();
    env.exec("A_Admin.SetManualClock(100); A_Admin.SetMoney(100000)")
        .unwrap();
    let view_only = TWO_LISTINGS_STATE.replace("\"viewOnly\":false", "\"viewOnly\":true");
    env.exec(&format!(
        "local writable = [[{TWO_LISTINGS_STATE}]]; local readOnly = [[{view_only}]]\n{MARKET_CONTROLS}{MARKET_TRANSITION_HELPERS}{script}"
    )).unwrap();
}

#[cfg(feature = "client-wowforever")]
const MARKET_TRANSITION_HELPERS: &str = r#"
    local function open(snapshot)
        A_Admin.SetBlackMarketState(snapshot)
        A_Admin.AdvanceTime(.25)
    end
    local function confirm(id, amount)
        A_Admin.AdvanceTime(1)
        row(id):Click(); A_Admin.AdvanceTime(.25)
        if MoneyInputFrame_GetCopper(BlackMarketBidPrice) ~= amount then
            MoneyInputFrame_SetCopper(BlackMarketBidPrice, amount); A_Admin.AdvanceTime(.25)
        end
        assert(frame.BidButton:IsEnabled(), 'eligible row cannot bid: '..id)
        frame.BidButton:Click()
        local popup = assert(StaticPopup_FindVisible('BID_BLACKMARKET'))
        assert(popup.data.auctionID == id and popup.data.bid == amount)
        return popup
    end
    local function bidState(id, expectedBid, expectedHigh, expectedCount)
        A_Admin.AdvanceTime(.25)
        local _, _, _, _, _, _, _, _, _, _, bid, high, count = C_BlackMarket.GetItemInfoByID(id)
        assert(bid == expectedBid and high == expectedHigh and count == expectedCount,
               'unexpected bid state for '..id..': '..bid..':'..tostring(high)..':'..count)
        assert(row(id).YourBid:IsShown() == expectedHigh, 'incorrect Your Bid indicator for '..id)
    end
    local function controls(expected)
        return frame:IsVisible() and C_BlackMarket.IsViewOnly() == not expected
            and frame.BidButton:IsShown() == expected and BlackMarketBidPrice:IsShown() == expected
            and BlackMarketMoneyFrame:IsShown() == expected and frame.MoneyFrameBorder:IsShown() == expected
    end
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn black_market_bid_controls_follow_both_mode_transitions() {
    replay_market_transition(
        r#"
        open(readOnly); assert(controls(false), 'fresh view-only controls')
        A_Admin.SetBlackMarketState(writable); A_Admin.AdvanceTime(.25)
        local writableControls = controls(true)
        A_Admin.SetBlackMarketState(readOnly); A_Admin.AdvanceTime(.25)
        local hiddenControls = controls(false)
        BlackMarketFrame_Hide(); open(writable); assert(controls(true), 'fresh writable controls')
        A_Admin.SetBlackMarketState(readOnly); A_Admin.AdvanceTime(.25)
        assert(writableControls and hiddenControls and controls(false),
               'mode transition controls: '..tostring(writableControls)..':'..tostring(controls(false)))
    "#,
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn black_market_view_only_rejects_stale_confirmations() {
    replay_market_transition(
        r#"
        for _, case in ipairs({{701, 30000, 20000}, {702, 40000, 10000}}) do
            local id, bid, original = unpack(case)
            open(writable)
            local popup = confirm(id, bid)
            local confirmation = popup.data
            A_Admin.SetBlackMarketState(readOnly); A_Admin.AdvanceTime(.25)
            if popup:IsShown() then
                popup:GetButton1():Click()
            else
                StaticPopupDialogs.BID_BLACKMARKET.OnAccept(popup, confirmation)
            end
            bidState(id, original, false, 1)
            A_Admin.SetBlackMarketState(writable); A_Admin.AdvanceTime(.25)
            confirm(id, bid):GetButton1():Click()
            bidState(id, bid, true, 2)
            BlackMarketFrame_Hide()
        end
    "#,
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn black_market_same_price_ineligible_rows_cannot_submit_a_bid() {
    replay_market_transition(MARKET_SAME_PRICE);
}

#[cfg(feature = "client-wowforever")]
const MARKET_SAME_PRICE: &str = r#"
        local scenarios = {
            {writable:gsub('"currBid":500', '"currBid":29900'), 704, 29900, false, 2},
            {writable:gsub('"currBid":10000,"youHaveHighBid":false',
                            '"currBid":25000,"youHaveHighBid":true'), 702, 25000, true, 1},
        }
        for _, case in ipairs(scenarios) do
            local snapshot, id, bid, high, count = unpack(case)
            open(snapshot)
            confirm(701, 30000):GetButton2():Click()
            MoneyInputFrame_SetCopper(BlackMarketBidPrice, 40000); A_Admin.AdvanceTime(.25)
            row(701):Click(); A_Admin.AdvanceTime(.25)
            assert(frame.BidButton:IsEnabled() and row(id).minNextBid == 30000)
            row(id):Click(); A_Admin.AdvanceTime(.25)
            assert(row(id).Selection:IsShown() and MoneyInputFrame_GetCopper(BlackMarketBidPrice) == 30000)
            frame.BidButton:Click()
            local popup = StaticPopup_FindVisible('BID_BLACKMARKET')
            if popup then
                assert(popup.data.auctionID == id and popup.data.bid == 30000)
                popup:GetButton1():Click()
            end
            bidState(id, bid, high, count)
            row(701):Click(); A_Admin.AdvanceTime(.25)
            MoneyInputFrame_SetCopper(BlackMarketBidPrice, 40000); A_Admin.AdvanceTime(.25)
            confirm(701, 40000):GetButton1():Click()
            bidState(701, 40000, true, 2)
            BlackMarketFrame_Hide()
        end
"#;

const MARKET_FEATURED_CARD: &str = r#"
    local f = BlackMarketFrame
    local rows = 0
    f.ScrollBox:ForEachFrame(function(button)
        if button:IsVisible() and button.Name:GetText() == 'Supplied Relic' then rows = rows + 1 end
    end)
    assert(C_BlackMarket.GetHotItem() == nil)
    return f:IsVisible(), f.HotDeal:IsVisible(), rows, f.Inset.NoItems:IsVisible()
"#;
