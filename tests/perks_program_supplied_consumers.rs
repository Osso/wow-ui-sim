#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[cfg(feature = "client-retail")]
use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, find_toc_file, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
#[cfg(feature = "client-retail")]
use wow_ui_sim::screen::ScreenKind;
#[cfg(feature = "client-retail")]
use wow_ui_sim::startup::fire_startup_events_for_screen;
#[cfg(feature = "client-retail")]
use wow_ui_sim::toc::TocFile;

const IS_FOREVER: bool = cfg!(feature = "client-wowforever");

const SUPPLIED_VENDOR_ITEMS: &str = r#"[
    {"name":"Probe item one","perksVendorCategoryID":1,"description":"First item","timeRemaining":0,"purchased":false,"refundable":false,"subItemsLoaded":true,"isPurchasePending":false,"doesNotExpire":true,"price":100,"originalPrice":null,"showSaleBanner":false,"perksVendorItemID":101,"itemID":1001,"iconTexture":"Interface/Icons/INV_Misc_QuestionMark","mountID":0,"mountTypeName":"","speciesID":0,"transmogSetID":0,"itemModifiedAppearanceID":0,"subItems":[],"uiGroupInfo":null,"invType":"","quality":1},
    {"name":"Probe item two","perksVendorCategoryID":1,"description":"Second item","timeRemaining":0,"purchased":false,"refundable":false,"subItemsLoaded":true,"isPurchasePending":false,"doesNotExpire":true,"price":200,"originalPrice":null,"showSaleBanner":false,"perksVendorItemID":202,"itemID":1002,"iconTexture":"Interface/Icons/INV_Misc_QuestionMark","mountID":0,"mountTypeName":"","speciesID":0,"transmogSetID":0,"itemModifiedAppearanceID":0,"subItems":[],"uiGroupInfo":null,"invType":"","quality":1}
]"#;

const SUPPLIED_CHEST_REWARDS: &str = r#"[
    {"rewardTypeID":1,"perksVendorItemID":101,"rewardAmount":1,"monthRewarded":"2026-11","activityMonthID":11,"thresholdOrderIndex":1},
    {"rewardTypeID":1,"perksVendorItemID":202,"rewardAmount":1,"monthRewarded":"2026-11","activityMonthID":11,"thresholdOrderIndex":2}
]"#;

#[cfg(feature = "client-retail")]
const SECOND_CHEST_REWARD: &str = r#"[
    {"rewardTypeID":1,"perksVendorItemID":202,"rewardAmount":1,"monthRewarded":"2026-11","activityMonthID":11,"thresholdOrderIndex":2}
]"#;

#[cfg(feature = "client-retail")]
const MONTHLY_ACTIVITIES: &str = r#"{
    "activePerksMonth":11,"displayMonthName":"November","secondsRemaining":3600,
    "activities":[{"ID":901,"activityName":"Completed activity","description":"",
        "thresholdContributionAmount":200,"completed":true,"inProgress":false,
        "supersedes":0,"uiPriority":0,"areAllConditionsMet":true,"conditions":[],
        "requirementsList":[],"criteriaList":[],"tagNames":[],"chatLink":""}],
    "thresholds":[
        {"thresholdOrderIndex":1,"currencyAwardAmount":100,"requiredContributionAmount":100,"pendingReward":false},
        {"thresholdOrderIndex":2,"currencyAwardAmount":200,"requiredContributionAmount":200,"pendingReward":false}],
    "tags":[],"pendingIDs":[],"themePrefix":"","trackedIDs":[]
}"#;

fn supply_perks_program_catalog(env: &WowLuaEnv) {
    env.exec(&format!(
        "A_Admin.SetPerksProgramVendorItems([==[{SUPPLIED_VENDOR_ITEMS}]==])"
    ))
    .expect("A_Admin should accept the supplied Perks Program catalog");
}

fn supply_pending_chest_rewards(env: &WowLuaEnv) {
    supply_pending_chest_reward_snapshot(env, SUPPLIED_CHEST_REWARDS);
}

fn supply_pending_chest_reward_snapshot(env: &WowLuaEnv, rewards: &str) {
    env.exec(&format!(
        "A_Admin.SetPerksProgramPendingChestRewards([==[{rewards}]==])"
    ))
    .expect("A_Admin should accept supplied pending chest rewards");
}

#[cfg(feature = "client-retail")]
fn assert_monthly_activities_toc_selects_consumer(ui: &std::path::Path) {
    let toc_path = find_toc_file(&ui.join("Blizzard_EncounterJournal"))
        .expect("Encounter Journal TOC should resolve");
    let toc = TocFile::from_file(&toc_path).expect("Encounter Journal TOC should parse");
    assert!(toc.allows_screen(ScreenKind::Game));
    assert!(
        toc.files.iter().any(|file| {
            file == std::path::Path::new("Mainline/Blizzard_MonthlyActivities.lua")
        })
    );
}

#[cfg(feature = "client-retail")]
fn load_monthly_activities_consumer() -> WowLuaEnv {
    let ui = crate::common::blizzard_addon_harness::blizzard_ui_dir();
    assert_monthly_activities_toc_selects_consumer(&ui);
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);
    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![ui.clone()];
    }
    wow_ui_sim::xml::register_intrinsic_templates();

    for (name, toc_path) in discover_blizzard_addons_for_screen(&ui, ScreenKind::Game) {
        load_addon(&env.loader_env(), &toc_path)
            .unwrap_or_else(|error| panic!("[load {name}] FAILED: {error}"));
    }
    crate::common::load_startup_bootstraps(&env);
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    let loaded = crate::common::blizzard_addon_harness::load_blizzard_addon_closure_into_env(
        &env,
        &ui,
        &["Blizzard_EncounterJournal"],
        &[],
    );
    assert!(
        loaded
            .iter()
            .any(|name| name == "Blizzard_EncounterJournal")
    );
    env
}

#[cfg(feature = "client-retail")]
fn pending_reward_glow_count(env: &WowLuaEnv) -> i64 {
    env.eval(
        r#"
        local count = 0
        for _, threshold in ipairs(EncounterJournal.MonthlyActivitiesFrame.thresholdFrames) do
            if threshold.RewardCurrency.PendingGlow:IsShown() then
                count = count + 1
            end
        end
        return count
        "#,
    )
    .expect("original threshold glow count should be readable")
}

#[cfg(feature = "client-retail")]
#[test]
fn supplied_catalog_and_chest_state_are_visible() {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec("A_Admin.SetPerksProgramClientAvailable(true)")
        .expect("A_Admin should mark the Perks Program client available");
    let addons = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available");
    let toc = addons.join("Blizzard_PerksProgram/Blizzard_PerksProgram.toc");
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc)
        .expect("the original Perks Program addon should load");
    env.exec("ShowUIPanel(PerksProgramFrame)")
        .expect("the original Perks Program panel should open through ShowUIPanel");
    supply_perks_program_catalog(&env);
    supply_pending_chest_rewards(&env);
    env.exec("A_Admin.SetPerksProgramCurrencyAmount(777)")
        .expect("A_Admin should supply Trader's Tender");

    let observed: (i64, bool, i64, i64, i64, i64, i64, i64) = env
        .eval(
            "local requestReturns = select('#', C_PerksProgram.RequestPendingChestRewards())\n\
             local frame = PerksProgramFrame\n\
             local currency = frame.ProductsFrame.PerksProgramCurrencyFrame\n\
             return requestReturns, frame:IsShown(), frame.vendorItemIDs[1], frame.vendorItemIDs[2],\n\
                    C_PerksProgram.GetVendorItemInfo(101).price,\n\
                    C_PerksProgram.GetVendorItemInfo(202).price,\n\
                    currency.currencyAmount, #currency.pendingChestRewards",
        )
        .expect("original Perks Program frame should read the supplied state");
    assert_eq!(observed, (0, true, 101, 202, 100, 200, 777, 2));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn supplied_catalog_and_chest_state_are_visible() {
    let env = crate::common::panel_fixtures::setup_env();
    supply_perks_program_catalog(&env);
    supply_pending_chest_rewards(&env);
    env.exec(
        "A_Admin.SetPerksProgramFeatureEnabled(true); A_Admin.SetPerksProgramClientAvailable(true)",
    )
    .expect("A_Admin should enable the Forever Perks Program client");

    let observed: (i64, i64, i64, i64, i64, i64, i64, i64) = env
        .eval(
            "local requestReturns = select('#', C_PerksProgram.RequestPendingChestRewards())\n\
             local ids = C_PerksProgram.GetAvailableVendorItemIDs()\n\
             local rewards = C_PerksProgram.GetPendingChestRewards()\n\
             return requestReturns, ids[1], ids[2], C_PerksProgram.GetVendorItemInfo(101).price,\n\
                    C_PerksProgram.GetVendorItemInfo(202).price,\n\
                    C_PerksProgram.GetCurrencyAmount(), #rewards, rewards[2].thresholdOrderIndex",
        )
        .expect("Perks Program should read the supplied state on Forever");
    assert_eq!(observed, (0, 101, 202, 100, 200, 0, 2, 2));
}

/// Retail asks for a Trading Post introduction; Forever has no condition.
fn assert_introduction_opens_travelers_log(env: &WowLuaEnv) {
    let read = || -> bool {
        env.eval("return C_PlayerInfo.IsTravelersLogAvailable()")
            .unwrap()
    };
    let complete = |quest| {
        let quests = &mut env.state().borrow_mut().quest_log_entries;
        quests.completed_quest_ids = [quest].into();
    };
    let before = read();
    complete(66858);
    let first = read();
    complete(66959);
    let second = read();
    complete(1);
    assert_eq!(
        (before, first, second, read()),
        (IS_FOREVER, true, true, IS_FOREVER)
    );
}

fn assert_travelers_log_availability_inputs(env: &WowLuaEnv) {
    assert_introduction_opens_travelers_log(env);
    let availability: (bool, bool, bool, bool) = env
        .eval(
            r#"
            local default = C_PlayerInfo.IsTravelersLogAvailable()
            A_Admin.SetTravelersLogAvailable(false)
            local unavailable = C_PlayerInfo.IsTravelersLogAvailable()
            local acceptedNonBoolean = pcall(A_Admin.SetTravelersLogAvailable, 1)
            A_Admin.SetTravelersLogAvailable(true)
            return default, unavailable, not acceptedNonBoolean,
                   C_PlayerInfo.IsTravelersLogAvailable()
            "#,
        )
        .expect("Traveler's Log availability input should be readable");
    assert_eq!(availability, (IS_FOREVER, false, true, true));
}

/// The Trading Post and the tutorials each show their tab of the stock Encounter Journal.
#[cfg(feature = "client-retail")]
fn assert_journal_tabs_follow_availability(env: &WowLuaEnv) {
    env.exec(
        r#"
        local function shown(tradingPost, tutorials)
            A_Admin.SetTradingPostAvailable(tradingPost)
            A_Admin.SetTutorialsTabAvailable(tutorials)
            HideUIPanel(EncounterJournal)
            ShowUIPanel(EncounterJournal)
            return EncounterJournal.MonthlyActivitiesTab:IsShown(), EncounterJournal.TutorialsTab:IsShown()
        end
        assert(C_PlayerInfo.IsTradingPostAvailable() and C_PlayerInfo.IsTutorialsTabAvailable())
        local monthly, tutorials = shown(false, true)
        assert(not monthly and tutorials)
        monthly, tutorials = shown(true, false)
        assert(monthly and not tutorials)
        shown(true, true)
        HideUIPanel(EncounterJournal)
        "#,
    )
    .expect("the journal tabs follow the two queries");
}

#[cfg(feature = "client-retail")]
#[test]
fn pending_chest_rewards_drive_original_monthly_activity_glows() {
    let env = load_monthly_activities_consumer();
    assert_journal_tabs_follow_availability(&env);
    assert_travelers_log_availability_inputs(&env);

    env.exec(&format!(
        "A_Admin.SetPerksActivities([==[{MONTHLY_ACTIVITIES}]==])"
    ))
    .expect("A_Admin should accept the supplied activities and thresholds");
    env.exec(
        "SetCVar('perksActivitiesCurrentMonth', '11'); SetCVar('perksActivitiesLastPoints', '200'); ShowUIPanel(EncounterJournal); EncounterJournal.MonthlyActivitiesTab:Click()",
    )
    .expect("original Encounter Journal tab should open Monthly Activities");
    supply_pending_chest_rewards(&env);
    assert_eq!(pending_reward_glow_count(&env), 2);

    supply_pending_chest_reward_snapshot(&env, SECOND_CHEST_REWARD);
    assert_eq!(pending_reward_glow_count(&env), 1);
    let frame_shown: bool = env
        .eval("return EncounterJournal.MonthlyActivitiesFrame:IsShown()")
        .expect("original Monthly Activities frame state should be readable");
    assert!(frame_shown, "the selected original tab should remain shown");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn travelers_log_availability_uses_supplied_boolean_on_forever() {
    let env = crate::common::panel_fixtures::setup_env();
    assert_travelers_log_availability_inputs(&env);
}

#[cfg(feature = "client-retail")]
fn open_perks_interaction() -> WowLuaEnv {
    let env = crate::common::panel_fixtures::setup_env();
    let ui = crate::common::blizzard_addon_harness::blizzard_ui_dir();
    let toc = find_toc_file(&ui.join("Blizzard_PerksProgram")).unwrap();
    let parsed = TocFile::from_file(&toc).unwrap();
    assert!(parsed.allows_screen(ScreenKind::Game));
    assert!(
        parsed
            .files
            .iter()
            .any(|file| file == std::path::Path::new("Blizzard_PerksProgram.lua"))
    );
    let status_toc = find_toc_file(&ui.join("Blizzard_ActionStatus")).unwrap();
    load_addon(&env.loader_env(), &status_toc).unwrap();
    load_addon(&env.loader_env(), &toc).unwrap();
    env.exec("A_Admin.SetPerksProgramClientAvailable(true); ShowUIPanel(PerksProgramFrame)")
        .unwrap();
    supply_perks_program_catalog(&env);
    env
}

#[cfg(feature = "client-retail")]
#[test]
fn original_perks_animation_and_product_time() {
    let env = open_perks_interaction();
    env.exec(r#"
        local f = PerksProgramFrame.FooterFrame
        for _, enabled in ipairs({false,true}) do
            A_Admin.SetPerksProgramAnimationToggles(enabled, enabled)
            f:UpdateMountControls(Enum.PerksVendorCategoryType.Mount, true)
            assert(f.ToggleMountSpecial:IsShown() == enabled)
            f:UpdateTransmogControls(Enum.PerksVendorCategoryType.Transmog, true, {animation=1, autodress=true})
            assert(f.ToggleAttackAnimation:IsShown() == enabled)
        end
    "#).unwrap();
    supply_timed_catalog_with_group(&env);
    env.exec(r#"
        local products = PerksProgramFrame.ProductsFrame
        local provider = products.ProductsScrollBoxContainer.ScrollBox:GetDataProvider()
        local firstData = select(2, provider:FindByPredicate(function(data) return data.perksVendorItemID == 101 end))
        local secondData = select(2, provider:FindByPredicate(function(data) return data.perksVendorItemID == 202 end))
        assert(firstData and secondData, "grouped products not present in original data provider")
        firstData.timeRemaining, secondData.timeRemaining = 1, 2
        products:OnUpdate(15)
        assert(firstData.timeRemaining == 1800 and secondData.timeRemaining == 3600, "original time refresh did not read supplied values")
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_perks_refund_footer() {
    let env = open_perks_interaction();
    supply_timed_catalog(&env);
    env.exec(r#"
        local f = PerksProgramFrame.FooterFrame
        local first = PerksProgramFrame:GetVendorItemInfo(101)
        local second = PerksProgramFrame:GetVendorItemInfo(202)
        f:OnProductSelected(first)
        local text = f.PurchasedHistoryFrame.RefundText:GetText()
        assert(text == PERKS_PROGRAM_REFUND_TIME_LEFT:format(PerksProgramFrame:FormatTimeLeft(3600, PerksProgramFrame.TimeLeftFooterFormatter)))
        f:OnProductSelected(second)
        assert(f.PurchasedHistoryFrame.RefundText:GetText() == PERKS_PROGRAM_REFUND_TIME_LEFT:format(PerksProgramFrame:FormatTimeLeft(7200, PerksProgramFrame.TimeLeftFooterFormatter)))
        assert(text ~= f.PurchasedHistoryFrame.RefundText:GetText())
    "#).unwrap();
}

fn supply_timed_catalog(env: &WowLuaEnv) {
    supply_timed_catalog_snapshot(env, false);
}

#[cfg(feature = "client-retail")]
fn supply_timed_catalog_with_group(env: &WowLuaEnv) {
    supply_timed_catalog_snapshot(env, true);
}

fn supply_timed_catalog_snapshot(env: &WowLuaEnv, grouped: bool) {
    let mut items: serde_json::Value = serde_json::from_str(SUPPLIED_VENDOR_ITEMS).unwrap();
    for (index, item) in items.as_array_mut().unwrap().iter_mut().enumerate() {
        item["timeRemaining"] = serde_json::json!((index + 1) * 1800);
        item["refundTimeRemaining"] = serde_json::json!((index + 1) * 3600);
        item["purchased"] = serde_json::json!(true);
        item["refundable"] = serde_json::json!(true);
        item["doesNotExpire"] = serde_json::json!(false);
        if grouped {
            item["uiGroupInfo"] =
                serde_json::json!({"ID": 7, "name": "Probe group", "priority": 1});
        }
    }
    env.exec(&format!(
        "A_Admin.SetPerksProgramVendorItems([==[{items}]==])"
    ))
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_perks_requests() {
    let env = open_perks_interaction();
    env.exec(
        r#"
        local f = PerksProgramFrame
        for _, id in ipairs({101,202}) do
            f.ProductsFrame:OnProductSelectedAfterModel({perksVendorItemID=id}, false)
            f:Purchase({product={perksVendorItemID=id}})
            assert(f:GetVendorItemInfo(id).isPurchasePending)
        end
        local entries = A_Admin.GetPerksProgramRequests()
        for i,id in ipairs({101,202}) do
            local selection, purchase = entries[#entries-5+2*i], entries[#entries-4+2*i]
            assert(selection.itemIDs[1] == id and selection.kind == 'selection')
            assert(purchase.itemIDs[1] == id and purchase.kind == 'purchase')
        end
    "#,
    )
    .unwrap();
    assert_original_checkout(&env);
    supply_timed_catalog(&env);
    env.exec(
        r#"
        local f = PerksProgramFrame
        for _, id in ipairs({101,202}) do
            local data=f:GetVendorItemInfo(id)
            f:Refund({product=data})
            assert(f:GetVendorItemInfo(id).isPurchasePending)
        end
        local r=A_Admin.GetPerksProgramRequests()
        assert(r[#r-1].kind=='refund' and r[#r-1].itemIDs[1]==101 and r[#r].itemIDs[1]==202)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
fn assert_original_checkout(env: &WowLuaEnv) {
    env.exec("A_Admin.SetPerksProgramCurrencyAmount(300)")
        .unwrap();
    supply_perks_program_catalog(env);
    env.exec("PerksProgramFrame:PurchaseCart({products={202}}); local r=A_Admin.GetPerksProgramRequests(); assert(r[#r].itemIDs[1]==202 and #r[#r].itemIDs==1)").unwrap();
    supply_perks_program_catalog(env);
    env.exec("PerksProgramFrame:PurchaseCart({products={101,202}}); local r=A_Admin.GetPerksProgramRequests(); assert(r[#r].kind=='checkout' and r[#r].itemIDs[1]==101 and r[#r].itemIDs[2]==202)").unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_perks_freeze_and_close_interaction() {
    let env = open_perks_interaction();
    env.exec(
        r#"
        local f = PerksProgramFrame
        local slot = f.ProductsFrame.FrozenProductContainer
        for _, id in ipairs({101,202}) do
            C_PerksProgram.PickupPerksVendorItem(id)
            slot:SetupFreezeDraggedItem()
            assert(f:GetFrozenPerksVendorItemInfo().perksVendorItemID == id)
            assert(slot:GetItemInfo().perksVendorItemID == id)
            C_PerksProgram.ClearFrozenPerksVendorItem()
            assert(not f:HasFrozenItem())
            assert(not slot:GetItemInfo())
            C_PerksProgram.PickupPerksVendorItem(id)
            C_PerksProgram.CloseInteraction()
            assert(C_PerksProgram.GetDraggedPerksVendorItem() == 0)
            assert(not f:IsShown())
            ShowUIPanel(f)
        end
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn supplied_perks_interaction_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetPerksProgramCurrencyAmount(300)")
        .unwrap();
    supply_timed_catalog(&env);
    env.exec(
        r#"
        A_Admin.SetPerksProgramClientAvailable(true)
        for i,id in ipairs({101,202}) do
            assert(C_PerksProgram.GetTimeRemaining(id)==i*1800)
            assert(C_PerksProgram.GetVendorItemInfoRefundTimeLeft(id)==i*3600)
            A_Admin.SetPerksProgramAnimationToggles(i==1,i==2)
            assert(C_PerksProgram.IsAttackAnimToggleEnabled()==(i==1))
            assert(C_PerksProgram.IsMountSpecialAnimToggleEnabled()==(i==2))
            C_PerksProgram.ItemSelectedTelemetry(id)
            C_PerksProgram.RequestRefund(id)
            assert(C_PerksProgram.GetVendorItemInfo(id).isPurchasePending)
        end
    "#,
    )
    .unwrap();
    supply_perks_program_catalog(&env);
    env.exec("C_PerksProgram.RequestPurchase(202); assert(C_PerksProgram.GetVendorItemInfo(202).isPurchasePending and not C_PerksProgram.GetVendorItemInfo(101).isPurchasePending)").unwrap();
    supply_perks_program_catalog(&env);
    env.exec("C_PerksProgram.RequestCartCheckout({202}); assert(C_PerksProgram.GetVendorItemInfo(202).isPurchasePending and not C_PerksProgram.GetVendorItemInfo(101).isPurchasePending)").unwrap();
    supply_perks_program_catalog(&env);
    env.exec("C_PerksProgram.RequestCartCheckout({101,202}); assert(C_PerksProgram.GetVendorItemInfo(101).isPurchasePending and C_PerksProgram.GetVendorItemInfo(202).isPurchasePending)").unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn supplied_perks_frozen_and_close_events() {
    let env = WowLuaEnv::new().unwrap();
    supply_perks_program_catalog(&env);
    env.exec(
        r#"
        local f = CreateFrame('Frame')
        local frozen, refreshed, closed = {}, 0, 0
        f:RegisterEvent('PERKS_PROGRAM_SET_FROZEN_ITEM')
        f:RegisterEvent('PERKS_PROGRAM_DATA_REFRESH')
        f:RegisterEvent('PERKS_PROGRAM_CLOSE')
        f:SetScript('OnEvent', function(_, event, id)
            if event=='PERKS_PROGRAM_SET_FROZEN_ITEM' then tinsert(frozen,id)
            elseif event=='PERKS_PROGRAM_DATA_REFRESH' then refreshed=refreshed+1
            else closed=closed+1 end
        end)
        for i,id in ipairs({101,202}) do
            A_Admin.SetPerksProgramDraggedItem(id)
            C_PerksProgram.SetFrozenPerksVendorItem()
            assert(frozen[i]==id)
            C_PerksProgram.ClearFrozenPerksVendorItem()
            assert(refreshed==i)
            C_PerksProgram.CloseInteraction()
            assert(closed==i)
        end
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
fn supply_cart_listing(env: &WowLuaEnv, price: u32) {
    let mut items: serde_json::Value = serde_json::from_str(SUPPLIED_VENDOR_ITEMS).unwrap();
    let item = &mut items[0];
    item["itemID"] = serde_json::json!(1728);
    item["name"] = serde_json::json!("Teebu's Blazing Longsword");
    item["price"] = serde_json::json!(price);
    item["uiGroupInfo"] = serde_json::json!({"ID": 7, "name": "Probe group", "sortOrder": 1});
    env.exec(&format!(
        "A_Admin.SetPerksProgramVendorItems([==[[{}]]==])",
        item
    ))
    .unwrap();
}

#[cfg(feature = "client-retail")]
const OPEN_ORIGINAL_CART: &str = r#"
    local frame = PerksProgramFrame
    local footer = frame.FooterFrame
    local cart = frame.ProductsFrame.PerksProgramShoppingCartFrame
    assert(frame:IsVisible() and frame:GetSelectedProduct().perksVendorItemID == 101)
    assert(footer.AddToCartButton:IsVisible() and footer.AddToCartButton:IsEnabled())
    footer.AddToCartButton:Click()
    footer.ViewCartButton:Click()
    assert(cart:IsVisible() and #cart:GetCartItems() == 1 and cart.totalCartPrice == 100)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_cart_requotes_current_vendor_price() {
    let env = open_perks_interaction();
    env.exec("A_Admin.SetPerksProgramCurrencyAmount(777)")
        .unwrap();
    supply_cart_listing(&env, 100);
    env.exec(OPEN_ORIGINAL_CART).unwrap();
    let prices = [450, 950].map(|price| cart_quote(&env, price));
    assert_eq!(prices, [(450, 450, true), (950, 950, false)]);
}

#[cfg(feature = "client-retail")]
fn cart_quote(env: &WowLuaEnv, price: u32) -> (i32, i32, bool) {
    supply_cart_listing(env, price);
    env.eval(
        r#"
        local frame = PerksProgramFrame
        local cart = frame.ProductsFrame.PerksProgramShoppingCartFrame
        if not cart:IsVisible() then frame.FooterFrame.ViewCartButton:Click() end
        assert(cart:IsVisible() and #cart:GetCartItems() == 1)
        local enabled = cart.PurchaseCartButton:IsEnabled()
        if enabled then
            cart.PurchaseCartButton:Click()
            local popup = assert(StaticPopup_FindVisible('PERKS_PROGRAM_CONFIRM_CART_PURCHASE'))
            assert(popup.Text:GetText():find(tostring(cart.totalCartPrice), 1, true))
            popup:GetButton2():Click()
        end
        return cart:GetCartItems()[1].price, cart.totalCartPrice, enabled
    "#,
    )
    .unwrap()
}

#[cfg(feature = "client-retail")]
const ACCEPT_ORIGINAL_CART: &str = r#"
    local cart = PerksProgramFrame.ProductsFrame.PerksProgramShoppingCartFrame
    assert(cart.PurchaseCartButton:IsVisible() and cart.PurchaseCartButton:IsEnabled())
    cart.PurchaseCartButton:Click()
    local popup = assert(StaticPopup_FindVisible('PERKS_PROGRAM_CONFIRM_CART_PURCHASE'))
    A_Admin.SetPerksProgramCurrencyAmount(balance)
    popup:GetButton1():Click()
    local count = 0
    for _, request in ipairs(A_Admin.GetPerksProgramRequests()) do
        if request.kind == 'checkout' then
            assert(#request.itemIDs == 1 and request.itemIDs[1] == 101)
            count = count + 1
        end
    end
    return count, C_PerksProgram.GetVendorItemInfo(101).isPurchasePending
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_cart_checkout_rechecks_tender_at_accept() {
    let env = open_perks_interaction();
    let results = [35, 99, 100].map(|balance| accept_cart_at_balance(&env, balance));
    assert_eq!(results, [(0, false), (0, false), (1, true)]);
}

#[cfg(feature = "client-retail")]
fn accept_cart_at_balance(env: &WowLuaEnv, balance: u32) -> (i32, bool) {
    env.exec("HideUIPanel(PerksProgramFrame); A_Admin.SetPerksProgramCurrencyAmount(777); ShowUIPanel(PerksProgramFrame)").unwrap();
    supply_cart_listing(env, 100);
    env.exec(OPEN_ORIGINAL_CART).unwrap();
    env.eval(&format!(
        "local balance = {balance}
{ACCEPT_ORIGINAL_CART}"
    ))
    .unwrap()
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_trading_post_is_not_selected_on_forever() {
    let ui = crate::common::blizzard_addon_harness::blizzard_ui_dir();
    let toc = ui.join("Blizzard_PerksProgram/Blizzard_PerksProgram.toc");
    let toc = wow_ui_sim::toc::TocFile::from_file(&toc).unwrap();
    assert!(toc.is_game_type_restricted());
}
