//! The original sanctum upgrades tab projects supplied sanctum observations.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/prefork_full_ui_preload.rs"]
mod prefork_full_ui_preload;

#[test]
fn covenant_upgrade_button_reads_supplied_deposit_eligibility() {
    let env = prefork_full_ui_preload::load_full_game_ui().expect("full game UI should load");
    env.exec("assert(C_AddOns.LoadAddOn('Blizzard_CovenantSanctum'))")
        .expect("the selected load-on-demand Sanctum UI should load");
    env.exec(
        r#"
        local tab = CovenantSanctumFrame.UpgradesTab
        A_Admin.SetWorldContentAvailability('{"animaDepositAllowed":true}')
        tab:UpdateDepositButton()
        assert(tab.DepositButton:IsEnabled())
        A_Admin.SetWorldContentAvailability('{"animaDepositAllowed":false}')
        tab:UpdateDepositButton()
        assert(not tab.DepositButton:IsEnabled())
    "#,
    )
    .unwrap();
}

const SANCTUM_CURRENCY_SCRIPT: &str = r#"
    assert(select('#', C_CovenantSanctumUI.GetSoulCurrencies()) == 1)
    assert(#C_CovenantSanctumUI.GetSoulCurrencies() == 0, 'empty initial catalog')
    A_Admin.SetSanctumCatalog(string.format([[
        {"treeIDs":[%s],"costs":{
            "123":[{"currencyID":2245,"quantity":2},{"currencyID":1813,"quantity":10},
                   {"currencyID":0,"quantity":1},{"currencyID":3089,"quantity":0},
                   {"currencyID":3089,"quantity":-2}],
            "456":[{"currencyID":3089,"quantity":3},{"currencyID":2245,"quantity":1}],
            "999":[{"currencyID":2003,"quantity":5}]}}
    ]], treeIDs))
    assert(C_AddOns.LoadAddOn('Blizzard_CovenantSanctum'))
    local animaID = C_CovenantSanctumUI.GetAnimaInfo()
    local expected = {[animaID]=true}
    for _, id in ipairs(soulIDs) do expected[id] = true end
    local group = CovenantSanctumFrame.UpgradesTab.CurrencyDisplayGroup
    local actual = {}
    for frame in group.currencyFramePool:EnumerateActive() do
        assert(not actual[frame.currencyID], 'duplicate currency row')
        actual[frame.currencyID] = true
        assert(expected[frame.currencyID], 'unexpected currency row')
    end
    for id in pairs(expected) do
        assert(actual[id], 'missing currency row: '..id)
    end
    assert(#C_CovenantSanctumUI.GetSoulCurrencies() == #soulIDs, 'unique currency IDs')
"#;

#[test]
fn original_sanctum_currency_rows_follow_supplied_soul_currencies() {
    for (trees, ids) in [("123", "2245"), ("123,456", "2245,3089")] {
        let env = prefork_full_ui_preload::load_full_game_ui().unwrap();
        env.exec(&format!(
            "local treeIDs = '{trees}'\nlocal soulIDs = {{{ids}}}\n{SANCTUM_CURRENCY_SCRIPT}"
        ))
        .unwrap();
    }
}

const SANCTUM_FEATURE_SCRIPT: &str = r#"
    assert(select('#', C_CovenantSanctumUI.GetFeatures()) == 1 and #C_CovenantSanctumUI.GetFeatures() == 0, 'empty initial features')
    A_Admin.SetCovenantRenown(1, 1, {{level=1,locked=false,isMilestone=false,isCapstone=false}}, false, false)
    local travel = Enum.GarrTalentFeatureType.TravelPortals
    A_Admin.SetSanctumCatalog(string.format([[
        {"treeIDs":[789,999,%d],"trees":{
            "789":{"featureType":%d,"uiOrder":5},
            "%d":{"featureType":%d,"uiOrder":1},
            "321":{"featureType":%d,"uiOrder":0}}}
    ]], selectedTree, travel, selectedTree, travel, travel))
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.CovenantSanctum)
    local panel = CovenantSanctumFrame
    assert(panel:IsShown(), 'original sanctum panel not shown')
    assert(panel.UpgradesTab:GetSelectedTree() == selectedTree, 'travel tree selection')
    local rows = C_CovenantSanctumUI.GetFeatures()
    assert(#rows == 2 and rows[1].garrTalentTreeID == 789 and rows[2].garrTalentTreeID == selectedTree, 'ordered tree lookup')
    assert(rows[1].uiOrder == 5 and rows[2].uiOrder == 1 and rows[2].featureType == travel, 'feature metadata')
"#;

#[test]
fn original_sanctum_travel_selection_follows_supplied_feature() {
    for tree in [308, 309] {
        let env = prefork_full_ui_preload::load_full_game_ui().unwrap();
        #[cfg(feature = "client-wowforever")]
        env.exec(include_str!("fixtures/forever_kyrian_covenant.lua"))
            .unwrap();
        env.exec(&format!(
            "local selectedTree = {tree}\n{SANCTUM_FEATURE_SCRIPT}"
        ))
        .unwrap();
    }
}

const TRAVEL_SETUP: &str = r#"
    A_Admin.SetCovenantRenown(1, 1, {{level=1,locked=false,isMilestone=false,isCapstone=false}}, false, false)
    local travel = Enum.GarrTalentFeatureType.TravelPortals
    A_Admin.SetSanctumCatalog(([[{
        "treeIDs":[308],"trees":{"308":{"featureType":%d,"uiOrder":0}}
    }]]):format(travel))
    A_Admin.SetManualClock(100)
    local availability = Enum.GarrisonTalentAvailability
    local observedAt = math.floor(GetServerTime())
    local function supply(first, second, research)
        A_Admin.SetGarrisonTalentProgress(([[{"observedAt":%d,"talents":{
            "1056":{"rank":%d,"selected":false,"availability":%d},
            "1057":{"rank":0,"selected":false,"availability":%d%s},
            "1058":{"rank":0,"selected":false,"availability":%d}}}]])
            :format(observedAt, first == availability.UnavailableAlreadyHave and 1 or 0, first, second, research, availability.Available))
    end
    supply(availability.Available, availability.Available, '')
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.CovenantSanctum)
    local panel = CovenantSanctumFrame
    assert(panel:IsShown(), 'original sanctum panel not shown')
    local tab = panel.UpgradesTab
    local list = tab.TalentsList
    local function visibleRows()
        local rows = {}
        for row in list.talentPool:EnumerateActive() do
            if row:IsVisible() then rows[row.Name:GetText()] = row end
        end
        return rows
    end
"#;

const TRAVEL_ASSERTIONS: &str = r#"
    local intro = visibleRows()
    assert(intro['Step of Faith'] and not intro['Leap of Power'] and not intro['Eternal Paths'], 'intro shows only Step of Faith')
    assert(list.Title:GetText() == 'Transport Network' and list.IntroBox:IsVisible(), 'transport intro')
    assert(list.IntroBox.StatusText:GetText() == COVENANT_SANCTUM_CLICK_ACTIVATE, 'standalone getter drives intro CTA')
    supply(availability.UnavailableAlreadyHave, availability.UnavailableAnotherIsResearching,
        (',"activeResearch":{"startTime":%d,"duration":900}'):format(observedAt - 300))
    A_Admin.FireEvent('GARRISON_TALENT_UPDATE')
    local rows = visibleRows()
    local completed, researching, next = rows['Step of Faith'], rows['Leap of Power'], rows['Eternal Paths']
    assert(completed and researching and next, 'activated tree shows all three travel rows')
    assert(not list.IntroBox:IsShown(), 'activated tree hides intro')
    assert(completed.InfoText:GetText() == COVENANT_SANCTUM_UPGRADE_ACTIVE, 'first talent completed')
    assert(researching.InfoText:GetText() == COVENANT_SANCTUM_UPGRADE_ACTIVATING, 'second talent researching')
    assert(researching.Cooldown:IsVisible() and not completed.Cooldown:IsShown(), 'only active talent shows cooldown')
    assert(list.Tier:GetText() == COVENANT_SANCTUM_TIER:format(1), 'displayed tier follows researched row')
    assert(next:GetPoint(1) == 'TOP' and select(2, next:GetPoint(1)) == researching, 'rows follow tier order')
"#;

#[test]
fn original_sanctum_travel_rows_follow_research_progress() {
    let env = prefork_full_ui_preload::load_full_game_ui().unwrap();
    #[cfg(feature = "client-wowforever")]
    {
        supply_forever_travel_catalog(&env);
        env.exec(include_str!("fixtures/forever_kyrian_covenant.lua"))
            .unwrap();
    }
    let start = env.state().borrow().lua_errors.len();
    let result = env.exec(&format!("{TRAVEL_SETUP}\n{TRAVEL_ASSERTIONS}"));
    let sim = env.state().borrow();
    assert!(
        sim.lua_errors[start..].is_empty(),
        "{:?}",
        &sim.lua_errors[start..]
    );
    result.unwrap();
}

#[cfg(feature = "client-wowforever")]
fn supply_forever_travel_catalog(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    let catalog: serde_json::Value = serde_json::from_str(include_str!(
        "../data/blizzard/db2/retail-12.1.5.70783/garrison-talent-catalog.json"
    ))
    .unwrap();
    let scenario = serde_json::json!({
        "trees": {"308": catalog["trees"]["308"], "309": catalog["trees"]["309"]},
        "talents": {
            "1047": catalog["talents"]["1047"],
            "1048": catalog["talents"]["1048"],
            "1049": catalog["talents"]["1049"],
            "1056": catalog["talents"]["1056"],
            "1057": catalog["talents"]["1057"],
            "1058": catalog["talents"]["1058"],
        },
    });
    env.exec(&format!(
        "A_Admin.SetGarrisonTalentCatalog([==[{scenario}]==])"
    ))
    .unwrap();
}

#[cfg(feature = "client-retail")]
const ORDER_HALL_ROWS: &str = r#"
    A_Admin.SetCurrentGarrisonTalentTree(tree)
    OpenOrderHallTalentUI(garrison, tree)
    local panel = OrderHallTalentFrame
    assert(panel:IsVisible(), 'original talent panel must open')
    local texture = panel.Currency.Icon:GetTexture()
    assert(texture == icon, ('expected currency icon %s, got %s'):format(icon, tostring(texture)))
    local found = false
    for row in panel.buttonPool:EnumerateActive() do
        if row:IsVisible() and row.talent.name == name then found = true end
    end
    assert(found, 'original panel did not show ' .. name)
"#;

#[test]
#[cfg(feature = "client-retail")]
fn original_order_hall_panel_renders_rows_and_tree_currency() {
    for (garrison, tree, icon, name) in [
        (3, 119, 1397630, "Light's Favor"),
        (9, 271, 646678, "Orb Operation Manual"),
    ] {
        let env = prefork_full_ui_preload::load_full_game_ui().unwrap();
        let start = env.state().borrow().lua_errors.len();
        let locals =
            format!("local garrison, tree, icon, name = {garrison}, {tree}, {icon}, {name:?}");
        let result = env.exec(&format!("{locals}\n{ORDER_HALL_ROWS}"));
        let state = env.state().borrow();
        assert!(
            state.lua_errors[start..].is_empty(),
            "{:?}",
            &state.lua_errors[start..]
        );
        result.unwrap();
    }
}

#[test]
fn covenant_original_currency_display_reads_supplied_anima_info() {
    for (id, limit) in [(2245, 2000), (3089, 4000)] {
        let env = prefork_full_ui_preload::load_full_game_ui().unwrap();
        env.exec(&format!("A_Admin.SetAnimaInfo({id}, {limit})"))
            .unwrap();
        env.exec("assert(C_AddOns.LoadAddOn('Blizzard_CovenantSanctum'))")
            .unwrap();
        env.exec(&format!(
            r#"
            local tab = CovenantSanctumFrame.UpgradesTab
            local _, limit = C_CovenantSanctumUI.GetAnimaInfo()
            assert(limit == {limit}, "display limit must round-trip")
            local count = 0
            for frame in tab.CurrencyDisplayGroup.currencyFramePool:EnumerateActive() do
                count = count + 1
                assert(frame.currencyID == {id})
                assert(frame.Text:GetText() == GetCurrencyString({id}, nil, nil, false))
            end
            assert(count == 1, 'original tab must display the supplied anima currency')
        "#
        ))
        .unwrap();
    }
}

#[cfg(feature = "client-retail")]
const SANCTUM_CURRENT_TREE_TOOLTIP: &str = r#"
    local tierTree, classicTree = 309, 324
    local travel, unique = Enum.GarrTalentFeatureType.TravelPortals, Enum.GarrTalentFeatureType.SanctumUnique
    A_Admin.SetCovenantRenown(Enum.CovenantType.Venthyr, 1, {{level=1,locked=false,isMilestone=false,isCapstone=false}}, false, false)
    A_Admin.SetSanctumCatalog(([[{"treeIDs":[309,324],"trees":{"309":{"featureType":%d,"uiOrder":0},"324":{"featureType":%d,"uiOrder":1}}}]]):format(travel, unique))
    local available = Enum.GarrisonTalentAvailability.Available
    A_Admin.SetGarrisonTalentProgress(([[{"observedAt":1700000300,"talents":{"1047":{"rank":0,"selected":true,"availability":%d},"1111":{"rank":0,"selected":true,"availability":%d}}}]]):format(available, available))
    A_Admin.SetCurrentGarrisonTalentTree(tierTree)
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.CovenantSanctum)
    local tab = CovenantSanctumFrame.UpgradesTab
    local function checkTooltip(id, expected)
        local row
        for candidate in tab.TalentsList.talentPool:EnumerateActive() do
            if candidate.talentID == id then row = candidate; break end
        end
        assert(row and row:IsVisible(), 'original talent row missing')
        row:GetScript('OnEnter')(row)
        local found = false
        for i=1,GameTooltip:NumLines() do
            local text = _G['GameTooltipTextLeft'..i]:GetText()
            if text and text:find(COVENANT_SANCTUM_TALENT_RESEARCH, 1, true) then found = true end
        end
        assert(found == expected, 'research instruction differs for talent '..id)
        GameTooltip:Hide()
    end
    checkTooltip(1047, false)
    A_Admin.SetCurrentGarrisonTalentTree(classicTree)
    local tile = tab.UniqueUpgrade
    tile:GetScript('OnMouseDown')(tile, 'LeftButton')
    assert(tab:GetSelectedTree() == classicTree)
    checkTooltip(1111, true)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_sanctum_tooltip_observes_current_tree_type() {
    let env = prefork_full_ui_preload::load_full_game_ui().unwrap();
    env.exec(SANCTUM_CURRENT_TREE_TOOLTIP).unwrap();
}

#[test]
fn original_sanctum_close_ends_supplied_interaction() {
    let env = prefork_full_ui_preload::load_full_game_ui().unwrap();
    #[cfg(feature = "client-wowforever")]
    env.exec(include_str!("fixtures/forever_kyrian_covenant.lua"))
        .unwrap();
    env.exec(r#"
        A_Admin.SetCovenantRenown(1, 1, {{level=1,locked=false,isMilestone=false,isCapstone=false}}, false, false)
        for _, subtype in ipairs({Enum.GarrTalentFeatureSubtype.Bastion, Enum.GarrTalentFeatureSubtype.Ardenweald}) do
            A_Admin.SetWorldContentAvailability(('{"sanctumType":%d,"reservoirAccessible":true}'):format(subtype))
            A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.CovenantSanctum)
            local panel = CovenantSanctumFrame
            assert(panel:IsVisible() and C_CovenantSanctumUI.GetSanctumType() == subtype)
            panel.CloseButton:Click()
            assert(not panel:IsVisible(), 'original close button hides panel')
            assert(C_CovenantSanctumUI.GetSanctumType() == nil, 'original OnHide must end interaction')
            assert(C_CovenantSanctumUI.CanAccessReservoir(), 'unrelated reservoir availability persists')
        end
    "#).unwrap();
}

const SANCTUM_DEPOSIT_CASE: &str = r#"
    local tab = CovenantSanctumFrame.UpgradesTab
    A_Admin.SetWorldContentAvailability(string.format(
        [[{"reservoirAccessible":true,"animaDepositAllowed":%s}]], tostring(allowed)))
    tab:UpdateDepositButton()
    assert(tab.DepositButton:IsEnabled() == allowed, 'original deposit button eligibility')
    local currency = C_CovenantSanctumUI.GetAnimaInfo()
    local before = C_CurrencyInfo.GetCurrencyInfo(currency)
    tab.DepositButton:GetScript('OnClick')(tab.DepositButton)
    local after = C_CurrencyInfo.GetCurrencyInfo(currency)
    assert((before and before.quantity) == (after and after.quantity), 'a request is not completion')
"#;

#[test]
fn original_sanctum_deposit_requests_action_only_when_eligible() {
    let env = prefork_full_ui_preload::load_full_game_ui().unwrap();
    env.exec(
        "assert(C_AddOns.LoadAddOn('Blizzard_CovenantSanctum')); A_Admin.SetAnimaInfo(2245, 1000)",
    )
    .unwrap();
    for (allowed, expected) in [(true, &[336767][..]), (false, &[][..])] {
        env.exec(&format!(
            "local allowed = {allowed}\n{}",
            SANCTUM_DEPOSIT_CASE
        ))
        .unwrap();
        let requested = std::mem::take(&mut env.state().borrow_mut().anima_deposit_actions);
        assert_eq!(
            requested.as_slice(),
            expected,
            "original deposit click action request"
        );
    }
}
