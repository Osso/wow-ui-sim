#![cfg(feature = "client-wowforever")]

use wow_ui_sim::c_api::forever_startup::{ExternalEvent, GroupBuffAlert};
use wow_ui_sim::lua_api::WowLuaEnv;

fn startup() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    crate::common::load_profile_framexml(&env);
    let addons = wow_ui_sim::loader::discover_blizzard_addons(&ui);
    for (name, toc) in addons {
        wow_ui_sim::loader::load_addon(&env.loader_env(), &toc)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
    }
    env
}

#[test]
fn forever_original_consumers_register_70532_events() {
    let env = startup();
    env.exec(
        r#"
        assert(SecureTransferDialog:IsEventRegistered("SECURE_TRANSFER_CONFIRM_TAKE_MAIL_MONEY"))
        assert(ShardTransferImminentFrame:IsEventRegistered("SHARD_TRANSFER_CANCELLED"))
        assert(ShardTransferImminentMinimizeButton:IsEventRegistered("SHARD_TRANSFER_CANCELLED"))
        local probe = CreateFrame("Frame")
        for _, event in ipairs({
            "EXTERNAL_EVENT_LAUNCH_URL_RESULT",
            "SOCIAL_UI_SOCIAL_QUEUE_SYSTEM_STATUS_UPDATED",
        }) do
            probe:RegisterEvent(event)
            assert(probe:IsEventRegistered(event), event)
        end
        "#,
    )
    .unwrap();
    let state = env.state().borrow();
    for event in [
        "SECURE_TRANSFER_CONFIRM_TAKE_MAIL_MONEY",
        "SHARD_TRANSFER_CANCELLED",
        "EXTERNAL_EVENT_LAUNCH_URL_RESULT",
        "SOCIAL_UI_SOCIAL_QUEUE_SYSTEM_STATUS_UPDATED",
    ] {
        assert!(
            !state.lua_errors.iter().any(|error| error.contains(event)),
            "{event}"
        );
    }
}

#[test]
fn forever_original_group_buff_consumer_projects_supplied_alerts() {
    let env = startup();
    env.state().borrow_mut().forever_startup.group_buff_alerts = vec![
        GroupBuffAlert {
            spell_id: 21562,
            visual_value: 1,
        },
        GroupBuffAlert {
            spell_id: 1459,
            visual_value: 2,
        },
    ];
    env.exec(
        r#"
        local consumer = CreateFromMixins(GroupBuffMixin)
        consumer:RefreshGroupBuffVisualAlerts()
        assert(consumer:GetGroupBuffVisualAlert(21562) == 1)
        assert(consumer:GetGroupBuffVisualAlert(1459) == 2)
        assert(consumer:GetGroupBuffVisualAlert(999999) == nil)
        local rows = C_UnitAuras.GetGroupBuffVisualAlerts()
        assert(#rows == 2 and rows[1].spellID == 21562 and rows[2].visualValue == 2)
        assert(Enum.VisualAlertType.MarchingAnts == 1)
        assert(Enum.VisualAlertType.MarchingAntsCyan == 2)
        assert(select('#', C_UnitAuras.GetGroupBuffVisualAlerts()) == 1)
        "#,
    )
    .unwrap();
    env.state()
        .borrow_mut()
        .forever_startup
        .group_buff_alerts
        .clear();
    env.exec(
        r#"
        local consumer = CreateFromMixins(GroupBuffMixin)
        consumer:RefreshGroupBuffVisualAlerts()
        assert(consumer:GetGroupBuffVisualAlert(21562) == nil)
        assert(#C_UnitAuras.GetGroupBuffVisualAlerts() == 0)
        "#,
    )
    .unwrap();
}

#[test]
fn forever_original_external_event_consumer_projects_url_state() {
    let env = startup();
    env.exec(
        r#"
        urlProbe = CreateFrame("Button", nil, UIParent, "ExternalEventURLMinimapButtonTemplate")
        urlProbe:Refresh()
        assert(not urlProbe:IsShown())
        assert(not C_ExternalEventURL.CanShow())
        assert(not C_ExternalEventURL.HasURL())
        assert(not C_ExternalEventURL.IsNew())
        "#,
    )
    .unwrap();
    env.state().borrow_mut().forever_startup.external_event = Some(ExternalEvent {
        url: "https://example.invalid/event".to_owned(),
        can_show: true,
        is_new: true,
    });
    env.exec(
        r#"
        urlProbe:Refresh()
        assert(urlProbe:IsShown())
        assert(urlProbe.SpellEffectModelScene:IsShown())
        assert(C_ExternalEventURL.CanShow() and C_ExternalEventURL.HasURL() and C_ExternalEventURL.IsNew())
        assert(select('#', C_ExternalEventURL.HasURL()) == 1)
        "#,
    ).unwrap();
    env.state()
        .borrow_mut()
        .forever_startup
        .external_event
        .as_mut()
        .unwrap()
        .is_new = false;
    env.exec("urlProbe:Refresh(); assert(not urlProbe.SpellEffectModelScene:IsShown())")
        .unwrap();
    env.state()
        .borrow_mut()
        .forever_startup
        .external_event
        .as_mut()
        .unwrap()
        .url
        .clear();
    env.exec("urlProbe:Refresh(); assert(not urlProbe:IsShown()); assert(not C_ExternalEventURL.HasURL())")
        .unwrap();
    {
        let mut state = env.state().borrow_mut();
        let event = state.forever_startup.external_event.as_mut().unwrap();
        event.url = "https://example.invalid/second".to_owned();
        event.can_show = false;
    }
    env.exec("urlProbe:Refresh(); assert(not urlProbe:IsShown())")
        .unwrap();
}

#[test]
fn forever_original_gamepad_reticle_projects_cursor_visibility() {
    let env = startup();
    for visible in [true, false] {
        env.state().borrow_mut().forever_startup.cursor_hidden = !visible;
        env.exec("GamepadReticle:OnUpdate()").unwrap();
        assert_eq!(
            env.eval::<bool>("return GamepadReticle.Icons:IsShown()")
                .unwrap(),
            !visible
        );
        assert_eq!(
            env.eval::<bool>("return GamepadReticle.SwingTimer.enabledCursorVis")
                .unwrap(),
            !visible
        );
        assert_eq!(
            env.eval::<bool>("return IsCursorVisible()").unwrap(),
            visible
        );
    }
}

#[test]
fn forever_original_bank_consumer_uses_bank_type_permissions() {
    let env = startup();
    env.exec(
        r#"
        bankProbe = CreateFromMixins(BankPanelMixin)
        bankProbe.bankType = Enum.BankType.Character
        bankProbe.PurchaseTab = CreateFrame("CheckButton")
        bankProbe.PurchaseTab:SetChecked(true)
        bankProbe.PurchaseTab.IsSelected = bankProbe.PurchaseTab.GetChecked
        assert(bankProbe:ShouldShowPurchasePrompt() == false)
        "#,
    )
    .unwrap();
    let bank_type = env.eval::<i32>("return Enum.BankType.Character").unwrap();
    env.state()
        .borrow_mut()
        .forever_startup
        .purchasable_bank_types
        .insert(bank_type);
    env.exec(
        r#"
        assert(bankProbe:ShouldShowPurchasePrompt() == true)
        bankProbe.bankType = Enum.BankType.Account
        assert(bankProbe:ShouldShowPurchasePrompt() == false)
        assert(select('#', C_Bank.CanPurchaseBankTab(Enum.BankType.Character)) == 1)
        "#,
    )
    .unwrap();
}

#[test]
fn forever_original_pvp_consumer_uses_completion_state() {
    let env = startup();
    env.state().borrow_mut().pvp_match_active = false;
    env.exec(
        r#"
        pvpProbe = CreateFrame("Frame")
        PVPMatchResultsMixin.OnEvent(pvpProbe, "PLAYER_ENTERING_WORLD")
        assert(not pvpProbe:IsEventRegistered("PVP_MATCH_COMPLETE"))
        "#,
    )
    .unwrap();
    env.state().borrow_mut().forever_startup.match_complete = true;
    env.exec(
        r#"
        PVPMatchResultsMixin.OnEvent(pvpProbe, "PLAYER_ENTERING_WORLD")
        assert(pvpProbe:IsEventRegistered("PVP_MATCH_COMPLETE"))
        assert(C_PvP.IsMatchComplete() == true)
        assert(select('#', C_PvP.IsMatchComplete()) == 1)
        "#,
    )
    .unwrap();
}

#[test]
fn forever_stock_target_spell_reaches_original_item_context() {
    let env = startup();
    env.exec(
        r#"
        local info = debug.getinfo(ItemButtonUtil.GetItemContext, 'S')
        assert(info.source:match('Blizzard_FrameXMLUtil/ItemUtil.lua$'))
        local ok, result = xpcall(ItemButtonUtil.GetItemContext, debug.traceback)
        assert(ok, result)
        assert(result == nil and C_Spell.GetTargetSpellID() == 0)
        assert(C_Spell.GetTargetSpellID() ~= FEED_PET_SPELL_ID)
        "#,
    )
    .expect("stock target must reach original item-context consumer");
}

#[test]
fn forever_stock_localities_reach_original_dropdown() {
    let env = startup();
    env.exec(
        r#"
        local init = CommunitiesGuildPreferredPlaySettingsFrameMixin.InitializeDatacenterDropdown
        local info = debug.getinfo(init, 'S')
        assert(info.source:match('Blizzard_Communities/GuildPreferredPlaySettings.lua$'))
        local menu
        local dropdown = { SetupMenu = function(_, callback) menu = callback end }
        local frame = { DatacenterDropdown = dropdown }
        init(frame)
        local entries = 0
        menu(dropdown, { CreateButton = function() entries = entries + 1 end })
        local ids, names = C_AccountServices.GetPreferredDatacenterLocalities()
        assert(type(ids) == 'table' and type(names) == 'table')
        assert(#ids == 0 and #names == 0 and entries == 0)
    "#,
    )
    .expect("stock localities must reach original dropdown consumer");
}

#[test]
fn forever_original_item_context_uses_supplied_target_spell() {
    let env = startup();
    env.state().borrow_mut().forever_startup.target_spell_id = Some(6991);
    env.exec("assert(ItemButtonUtil.GetItemContext() == ItemButtonUtil.ItemContextEnum.FeedPet)")
        .unwrap();
    env.state().borrow_mut().forever_startup.target_spell_id = Some(19750);
    env.exec("assert(ItemButtonUtil.GetItemContext() ~= ItemButtonUtil.ItemContextEnum.FeedPet)")
        .unwrap();
    env.state().borrow_mut().forever_startup.target_spell_id = None;
    env.exec("assert(C_Spell.GetTargetSpellID() == nil)")
        .unwrap();
}

#[test]
fn forever_original_guild_preference_actions() {
    let env = startup();
    env.exec(r#"
        local frame = CommunitiesFrame.GuildPreferredPlaySettingsFrame
        A_Admin.SetGuildInfo('Preference Guild', 'Guild Master', 1)
        A_Admin.SetGuildRoster(string.format([[ [{"name":"%s","guid":"%s","rankIndex":1,"online":true}] ]], UnitName('player'), UnitGUID('player')))
        A_Admin.SetGuildPreferredPlaySettingsFeatures(true, true)
        frame:RefreshState()
        assert(not frame.state.loaded)
        A_Admin.SetGuildPreferredPlaySettings(11, 21, 0, 0, 0, 7)
        frame:OnShow()
        assert(frame.state.loaded and frame.state.preferredLocaleID == 11)
        assert(frame.state.preferredDatacenterLocalityID == 21)
        frame.stagedLocaleID = 12
        frame:ApplyLocaleSelection()
        frame:RefreshState()
        assert(frame.state.preferredLocaleID == 12 and frame.state.preferredDatacenterLocalityID == 21)
        frame.stagedDatacenterLocalityID = 22
        frame:ApplyDatacenterLocalitySelection()
        frame:RefreshState()
        assert(frame.state.preferredLocaleID == 12 and frame.state.preferredDatacenterLocalityID == 22)
    "#).unwrap();
}

#[test]
fn forever_original_paper_doll_cursor_highlight() {
    let env = startup();
    let mut sim = env.state().borrow_mut();
    sim.bag_items.insert(
        (0, 1),
        wow_ui_sim::lua_api::state::BagItem {
            owned_identity: None,
            item_id: 25,
            stack_count: 1,
            hyperlink: None,
            durability: None,
            applied_transmog: None,
        },
    );
    drop(sim);
    env.exec(
        r#"
        C_Container.PickupContainerItem(0, 1)
        PaperDollItemSlotButton_OnEvent(CharacterMainHandSlot, 'CURSOR_CHANGED')
        PaperDollItemSlotButton_OnEvent(CharacterHeadSlot, 'CURSOR_CHANGED')
        assert(CharacterMainHandSlot:IsHighlightLocked())
        assert(not CharacterHeadSlot:IsHighlightLocked())
        ClearCursor()
        PaperDollItemSlotButton_OnEvent(CharacterMainHandSlot, 'CURSOR_CHANGED')
        assert(not CharacterMainHandSlot:IsHighlightLocked())
    "#,
    )
    .unwrap();
}

#[test]
fn forever_original_poi_vignette_selection() {
    let env = startup();
    env.exec(
        r#"
        A_Admin.SetVignettes({{vignetteGUID='Vignette-1', uiMapID=84, x=.2, y=.3},
            {vignetteGUID='Vignette-2', uiMapID=84, x=.4, y=.5}})
        local function click(guid)
            local button = CreateFrame('Button', nil, UIParent, 'POIButtonTemplate')
            button:SetVignette(guid)
            button:GetScript('OnClick')(button, 'LeftButton')
        end
        click('Vignette-1')
        assert(C_SuperTrack.GetSuperTrackedVignette() == 'Vignette-1')
        click('Vignette-2')
        assert(C_SuperTrack.GetSuperTrackedVignette() == 'Vignette-2')
    "#,
    )
    .unwrap();
}

#[test]
fn forever_original_poi_map_selection() {
    let env = startup();
    crate::common::area_points::supply_area_points(&env);
    env.exec(
        r#"
        local function click(id)
            local b = CreateFrame('Button', nil, UIParent, 'POIButtonTemplate')
            b:SetAreaPOIID(id)
            b:GetScript('OnClick')(b, 'LeftButton')
            local kind, selected = C_SuperTrack.GetSuperTrackedMapPin()
            assert(kind == Enum.SuperTrackingMapPinType.AreaPOI and selected == id)
        end
        click(7000); click(7001)
    "#,
    )
    .unwrap();
}

#[test]
fn forever_original_combat_text_supplied_damage_and_cast() {
    let env = startup();
    env.exec(
        r#"
        assert(C_AddOns.LoadAddOn('Blizzard_CombatText'))
        CombatTextTypeInfo.DAMAGE.show = 1
        CombatTextTypeInfo.SPELL_CAST.show = 1
        local messages = {}
        local consumer = {IsVisible=function() return true end,
            AddMessage=function(_, message) messages[#messages+1] = message end}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('COMBAT_TEXT_UPDATE')
        listener:SetScript('OnEvent', function(_, event, name)
            CombatTextMixin.OnEvent(consumer, event, name)
        end)
        A_Admin.FireEvent('COMBAT_TEXT_UPDATE', 'DAMAGE', 123)
        A_Admin.FireEvent('COMBAT_TEXT_UPDATE', 'SPELL_CAST', 'Fireball')
        assert(messages[1] == '-123' and messages[2] == '<Fireball>')
        assert(select('#', C_CombatText.GetCurrentEventInfo()) == 0)
    "#,
    )
    .unwrap();
}

fn load_lane_addon(env: &WowLuaEnv, name: &str) {
    let root = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let toc = wow_ui_sim::loader::find_toc_file(&root.join(name)).unwrap();
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
}

#[test]
fn forever_original_item_interaction_charge_cost_and_spell() {
    let env = startup();
    load_lane_addon(&env, "Blizzard_ItemInteractionUI");
    env.exec(ITEM_INTERACTION_DETAILS).unwrap();
}

const ITEM_INTERACTION_DETAILS: &str = r#"
    A_Admin.SetItemLocationInputs(105, false, {})
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, 6948, 1)
    A_Admin.AddBagItem(0, 2, 117, 1)
    local frame = ItemInteractionFrame
    local kind = Enum.UIItemInteractionType.ItemConversion
    frame.interactionType = kind
    for i, values in ipairs({{6948, 2245, 5, 60, 1234}, {117, 2245, 11, 120, 4321}}) do
        local descriptor = ('{"chargeInfo":{"newChargeAmount":1,"rechargeRate":600,"timeToNextCharge":%d},"interactionSpellId":%d,"conversionCosts":{"%d":{"currencyID":%d,"amount":%d}}}'):format(values[4], values[5], values[1], values[2], values[3])
        A_Admin.SetItemInteractionScenario(kind, {values[1]}, 4, 7, descriptor)
        assert(frame:GetRechargeMessage() == SL_SET_CONVERSION_RECHARGE_TIME:format(SecondsToTime(values[4])))
        frame:SetItemConversionExtendedCurrencyCost(ItemLocation:CreateFromBagAndSlot(0,i))
        assert(frame.cost == values[3] and frame.currencyTypeId == values[2])
        frame.castLineID = nil
        frame:OnEvent('UNIT_SPELLCAST_START', 'player', 'wrong', values[5]+1)
        assert(frame.castLineID == nil)
        frame:OnEvent('UNIT_SPELLCAST_START', 'player', 'cast'..i, values[5])
        assert(frame.castLineID == 'cast'..i)
    end
"#;

#[test]
fn forever_original_item_interaction_perform_selects_pending_item() {
    let env = startup();
    load_lane_addon(&env, "Blizzard_ItemInteractionUI");
    env.exec("A_Admin.SetItemLocationInputs(105,false,{}); A_Admin.ClearBags(); A_Admin.AddBagItem(0,1,6948,1); A_Admin.AddBagItem(0,2,117,1)").unwrap();
    let mut identities = Vec::new();
    for (slot, id) in [(1, 6948), (2, 117)] {
        env.exec(&format!("A_Admin.SetItemInteractionScenario(Enum.UIItemInteractionType.CleanseCorruption, {{{id}}}, 4, 7); assert(C_ItemInteraction.SetPendingItem(ItemLocation:CreateFromBagAndSlot(0,{slot})), 'selection rejected'); ItemInteractionFrame:CompleteItemInteraction()")).unwrap();
        identities.push(assert_performed_item(&env, slot, id));
        env.exec("C_ItemInteraction.ClearPendingItem()").unwrap();
    }
    assert_ne!(identities[0], identities[1]);
}

fn assert_performed_item(env: &WowLuaEnv, slot: i32, id: u32) -> u64 {
    let sim = env.state().borrow();
    let request = sim
        .item_interaction
        .as_ref()
        .unwrap()
        .last_performed_item
        .as_ref()
        .unwrap();
    assert_eq!(request.item_id, id);
    assert_eq!(request.location.bag_id, Some(0));
    assert_eq!(request.location.slot_index, Some(slot));
    request.identity
}

#[test]
fn forever_original_generic_display_buttons_acknowledge_and_close() {
    let env = startup();
    for (id, title) in [(501, "First"), (502, "Second")] {
        env.exec(&format!("A_Admin.ShowGenericWidgetDisplay({id}, '{title}', 'Continue', 400, 200); assert(UIWidgetCenterDisplayFrame:IsShown()); assert(UIWidgetCenterDisplayFrame.TitleContainer.Title:GetText() == '{title}'); UIWidgetCenterDisplayFrame.ExtraButton:Click()" )).unwrap();
        assert_eq!(
            env.state()
                .borrow()
                .generic_widget_display
                .last_acknowledged,
            Some(id)
        );
        assert_eq!(env.state().borrow().generic_widget_display.active, Some(id));
        env.exec("UIWidgetCenterDisplayFrame.CloseButton:Click(); assert(not UIWidgetCenterDisplayFrame:IsShown())").unwrap();
        assert_eq!(
            env.state().borrow().generic_widget_display.last_closed,
            Some(id)
        );
        assert_eq!(env.state().borrow().generic_widget_display.active, None);
    }
}

#[test]
fn forever_original_covenant_preview_closes_only_its_interaction() {
    let env = startup();
    load_lane_addon(&env, "Blizzard_CovenantPreviewUI");
    for other in [1, 8] {
        env.state()
            .borrow_mut()
            .active_player_interactions
            .extend([46, other]);
        env.exec("CovenantPreviewFrame:Show(); assert(CovenantPreviewFrame:IsShown()); CovenantPreviewFrame:HandleEscape(); assert(not CovenantPreviewFrame:IsShown())").unwrap();
        let sim = env.state().borrow();
        assert!(!sim.active_player_interactions.contains(&46));
        assert!(sim.active_player_interactions.contains(&other));
    }
}

#[test]
fn forever_original_hardcore_guild_handoff_resolves_members() {
    let env = startup();
    for name in ["Alpha", "Beta"] {
        env.exec(&format!(r#"A_Admin.SetGuildRoster([[ [{{"name":"{name}","guid":"Player-1-abc","rankIndex":1,"online":true}}] ]]); GuildHandoffName='{name}'"#)).unwrap();
        env.exec(GUILD_HANDOFF).unwrap();
    }
}

#[test]
fn forever_original_contribution_submits_selected_id() {
    let env = startup();
    load_lane_addon(&env, "Blizzard_Contribution");
    env.exec(CONTRIBUTION_INPUT).unwrap();
    for id in [501, 502] {
        env.exec(&format!(
            "ContributionMixin.Contribute({{contributionID={id}}})"
        ))
        .unwrap();
        assert_eq!(
            env.state()
                .borrow()
                .contribution_collectors
                .last_contribution_request,
            Some(id)
        );
    }
    env.exec("ContributionMixin.Contribute({contributionID=503})")
        .unwrap();
    assert_eq!(
        env.state()
            .borrow()
            .contribution_collectors
            .last_contribution_request,
        Some(502)
    );
}

const CONTRIBUTION_INPUT: &str = r#"
    local appearance = {stateName='', stateColor={r=1,g=1,b=1}, tooltipLine='', tooltipUseTimeRemaining=false, statusBarAtlas='', borderAtlas='', bannerAtlas=''}
    local rows = {}
    for id=501,503 do
        rows[#rows+1] = {contributionID=id, name='Contribution '..id, state=1, amount=0.5, startTime=100, description='', result=id==503 and Enum.ContributionResult.FailedConditionCheck or Enum.ContributionResult.Success, orderIndex=id-500, rewardQuestID=0, active=true, atlases={}, buffs={}, appearance=appearance}
    end
    A_Admin.SetContributionCollectors({{mapID=2248,areaPoiID=901,collectorCreatureID=301,name='Collector',atlasName='',x=0.2,y=0.3, contributions=rows}})
"#;

#[test]
fn forever_original_weekly_claim_submits_available_reward() {
    let env = startup();
    load_lane_addon(&env, "Blizzard_WeeklyRewards");
    env.exec(r#"A_Admin.SetVaultRewards(true,true); A_Admin.SetVaultSeason([[{"claimableRewardIds":[241,242]}]])"#).unwrap();
    for id in [241, 242] {
        env.exec(&format!(
            "StaticPopupDialogs.CONFIRM_SELECT_WEEKLY_REWARD.OnAccept(nil, {id})"
        ))
        .unwrap();
        assert_eq!(
            env.state().borrow().vault_season.last_claim_request,
            Some(id)
        );
    }
    env.exec("StaticPopupDialogs.CONFIRM_SELECT_WEEKLY_REWARD.OnAccept(nil, 243)")
        .unwrap();
    assert_eq!(
        env.state().borrow().vault_season.last_claim_request,
        Some(242)
    );
}

const GUILD_HANDOFF: &str = r#"
    local dialog = assert(StaticPopup_Show('HARDCORE_DEATH_GUILD_HANDOFF', 'Guild'))
    local edit = dialog:GetEditBox()
    local onChanged = StaticPopupDialogs.HARDCORE_DEATH_GUILD_HANDOFF.EditBoxOnTextChanged
    edit:SetText('Stranger')
    onChanged(edit)
    assert(not dialog:GetButton1():IsEnabled(), 'nonmember must be disabled')
    edit:SetText(GuildHandoffName)
    onChanged(edit)
    assert(dialog:GetButton1():IsEnabled(), 'member must be enabled')
    dialog:Hide()
"#;
