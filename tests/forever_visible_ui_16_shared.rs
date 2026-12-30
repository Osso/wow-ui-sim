#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn startup() -> WowLuaEnv {
    startup_with(|_| {})
}

fn startup_with(prepare: impl FnOnce(&WowLuaEnv)) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    prepare(&env);
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env
}

#[test]
fn original_forever_roll() {
    startup()
        .exec(include_str!(
            "fixtures/forever_visible_ui_16_shared/roll.lua"
        ))
        .unwrap();
}

#[test]
fn original_forever_charter_purchase() {
    let env = startup();
    env.exec(include_str!(
        "fixtures/forever_visible_ui_16_shared/registrar.lua"
    ))
    .unwrap();
    assert_eq!(
        env.state().borrow().world.guild_charter_name.as_deref(),
        Some("Audit Guild")
    );
}

#[test]
fn original_forever_settings_notification() {
    startup().exec(r#"
        assert(debug.getinfo(SettingsRegistrar.OnLoad, 'S').source:find('Blizzard_SettingsRegistrar.lua', 1, true))
        local count = 0
        local observer = CreateFrame('Frame')
        observer:RegisterEvent('SETTINGS_LOADED')
        observer:SetScript('OnEvent', function() count = count + 1 end)
        SettingsRegistrar:OnLoad()
        A_Admin.FireEvent('VARIABLES_LOADED')
        assert(count == 0)
        A_Admin.FireEvent('PLAYER_ENTERING_WORLD')
        assert(count == 1)
        SettingsRegistrar:OnLoad()
        A_Admin.FireEvent('PLAYER_ENTERING_WORLD')
        assert(count == 1)
        A_Admin.FireEvent('VARIABLES_LOADED')
        assert(count == 2)
    "#).unwrap();
}

#[test]
fn original_forever_area_poi_tooltip_reads_timer_metadata() {
    let env = startup();
    env.exec(r#"
        assert(debug.getinfo(AreaPoiUtil.TryShowTooltip).source:find('Blizzard_FrameXMLUtil/AreaPoiUtil.lua', 1, true))
        local region = CreateFrame('Frame', nil, UIParent)
        region.HasDisplayName = function() return false end
        local poi = {areaPoiID = 90001}
        A_Admin.SetAreaPoiTimerMetadata(90001, false)
        A_Admin.SetAreaPoiTimerMetadata(90002, true)
        assert(AreaPoiUtil.TryShowTooltip(region, 'ANCHOR_RIGHT', poi))
        poi.areaPoiID = 90002
        assert(not AreaPoiUtil.TryShowTooltip(region, 'ANCHOR_RIGHT', poi))
        A_Admin.SetAreaPoiTimerMetadata(90001, nil)
        poi.areaPoiID = 90001
        assert(not AreaPoiUtil.TryShowTooltip(region, 'ANCHOR_RIGHT', poi))
    "#).unwrap();
}

fn supply_currency_fixture(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::{CurrencyInfo, QuestRewardCurrency};
    let mut sim = env.state().borrow_mut();
    let mut quest = sim.quest_log_entries.entries[0].clone();
    quest.quest_id = 901001;
    quest.is_world_quest = true;
    quest.currency_rewards = vec![QuestRewardCurrency {
        currency_id: 90001,
        name: "Fixture Marks".into(),
        texture: "Interface\\Icons\\INV_Misc_QuestionMark".into(),
        total_reward_amount: 7,
        base_reward_amount: None,
    }];
    sim.quest_log_entries.entries.push(quest);
    sim.currency_info.insert(
        90001,
        CurrencyInfo {
            name: "Fixture Marks".into(),
            quality: 2,
            ..CurrencyInfo::default()
        },
    );
    sim.war_mode.reward_bonus = 25.0;
}

#[test]
fn original_forever_currency_reward_reads_bonus_and_faction() {
    let env = startup();
    supply_currency_fixture(&env);
    env.exec(r#"
        assert(debug.getinfo(QuestUtils_AddQuestCurrencyRewardsToTooltip).source:find('Blizzard_FrameXMLUtil/Mainline/QuestUtils.lua', 1, true))
        A_Admin.SetWarModeObservation(false, false, true)
        A_Admin.SetQuestWarModeEligibility(901001, true)
        local function render()
            GameTooltip:ClearLines()
            QuestUtils_AddQuestCurrencyRewardsToTooltip(901001, GameTooltip, nil, nil)
            return GameTooltip:NumLines()
        end
        A_Admin.SetWarModeCurrencyObservation(90001, true, false, nil)
        assert(render() == 2)
        A_Admin.SetWarModeCurrencyObservation(90001, false, false, nil)
        assert(render() == 1)
        A_Admin.SetWarModeCurrencyObservation(90001, true, false, 47)
        assert(render() == 1)
        A_Admin.SetWarModeCurrencyObservation(90001, true, false, nil)
        assert(render() == 2)
    "#).unwrap();
}

#[test]
fn original_forever_weekly_rewards_displays_sorted_progress() {
    let env = startup();
    env.exec(r#"
        assert(C_AddOns.LoadAddOn('Blizzard_WeeklyRewards'))
        assert(debug.getinfo(WeeklyRewardsActivityMixin.AddWorldRunsToTooltip).source:find('Blizzard_WeeklyRewards/Blizzard_WeeklyRewards.lua', 1, true))
        local activity = { info = { threshold = 4 } }
        local kind = Enum.WeeklyRewardChestThresholdType.World
        local function render(rows, tier, count)
            A_Admin.SetWeeklyRewardProgress(kind, rows)
            GameTooltip:ClearLines()
            WeeklyRewardsActivityMixin.AddWorldRunsToTooltip(activity)
            assert(GameTooltipTextLeft3:GetText() == WEEKLY_REWARDS_DELVE_TIER_INFO:format(tier, count))
        end
        render('[{"activityTierID":101,"difficulty":3,"numPoints":1},{"activityTierID":102,"difficulty":6,"numPoints":2},{"activityTierID":103,"difficulty":6,"numPoints":1}]', 6, 3)
        render('[{"activityTierID":201,"difficulty":4,"numPoints":4}]', 4, 4)
    "#).unwrap();
}

#[test]
fn original_forever_unit_frame_reads_surname_display_policy() {
    let env = startup();
    {
        let mut sim = env.state().borrow_mut();
        sim.player.name = "Ada Lovelace".into();
        sim.player.regional_unique_names_enabled = true;
    }
    env.exec(r#"
        assert(debug.getinfo(UnitFrame_Update).source:find('Blizzard_UnitFrame/Mainline/UnitFrame.lua', 1, true))
        local frame = CreateFrame('Frame')
        frame.unit = 'player'
        frame.name = frame:CreateFontString()
        A_Admin.SetSurnameDisplayPolicy(false)
        UnitFrame_Update(frame)
        assert(frame.name:GetText() == 'Ada')
        A_Admin.SetSurnameDisplayPolicy(true)
        UnitFrame_Update(frame)
        assert(frame.name:GetText() == 'Ada Lovelace')
    "#).unwrap();
}

#[test]
fn original_forever_external_event_click() {
    use wow_ui_sim::c_api::forever_startup::ExternalEvent;
    let env = startup();
    for url in [
        "https://example.invalid/first",
        "https://example.invalid/second",
    ] {
        env.state().borrow_mut().forever_startup.external_event = Some(ExternalEvent {
            url: url.into(),
            can_show: true,
            is_new: true,
        });
        env.exec("GameMenuFrameMixin.ExternalEventClickCallback(GameMenuFrame)")
            .unwrap();
        assert_eq!(env.state().borrow().last_launched_url.as_deref(), Some(url));
    }
}

#[test]
fn original_forever_legacy_loot_banner() {
    startup()
        .exec(
            r#"
        BossBanner_Play(BossBanner, {mode='KILL',name='Audit encounter',encounterID=71})
        BossBanner_Stop(BossBanner)
        A_Admin.SetLegacyLootMode(true)
        BossBanner_Play(BossBanner, {mode='LOOT'})
        assert(not BossBanner:IsShown())
        A_Admin.SetLegacyLootMode(false)
        BossBanner_Play(BossBanner, {mode='LOOT'})
        assert(BossBanner:IsShown())
    "#,
        )
        .unwrap();
}

#[test]
fn original_forever_confirmation_dialogs() {
    let env = startup();
    for (name, kind) in [
        ("CONFIRM_BINDER", "Binder"),
        ("XP_LOSS_NO_SICKNESS_NO_DURABILITY", "SpiritHealer"),
    ] {
        let id: i32 = env
            .eval(&format!("return Enum.PlayerInteractionType.{kind}"))
            .unwrap();
        env.state()
            .borrow_mut()
            .active_player_interactions
            .insert(id);
        env.exec(&format!(
            r#"
            local dialog = CreateFrame('Frame', nil, UIParent)
            dialog:Show()
            StaticPopupDialogs['{name}'].OnUpdate(dialog, 0.1)
            assert(dialog:IsShown())
            StaticPopupDialogs['{name}'].OnAccept(dialog)
            StaticPopupDialogs['{name}'].OnUpdate(dialog, 0.1)
            assert(not dialog:IsShown())
        "#
        ))
        .unwrap();
        assert_eq!(env.state().borrow().last_confirmed_interaction, Some(id));
        assert!(
            !env.state()
                .borrow()
                .active_player_interactions
                .contains(&id)
        );
    }
}

#[test]
fn original_forever_map_highlight_pulse() {
    startup().exec(MAP_HIGHLIGHT_PULSE).unwrap();
}

const MAP_HIGHLIGHT_PULSE: &str = r#"
    ToggleWorldMap()
    local id = WorldMapFrame:GetMapID()
    local pin = assert(WorldMapFrame:EnumeratePinsByTemplate('MapHighlightPinTemplate')())
    for _, sample in ipairs({{462279, .25, .3}, {462280, .5, .6}}) do
        A_Admin.SetMapHighlightPulse(id, {fileDataID=sample[1], texturePercentageX=1, texturePercentageY=1,
            textureX=sample[2], textureY=sample[3], scrollChildX=.1, scrollChildY=.2})
        pin:SetupHighlightPulse()
        assert(pin.PulseTexture:IsShown())
        assert(pin.PulseTexture:GetTexture()==sample[1])
        assert(math.abs(pin.PulseTexture:GetWidth()-sample[2]*pin:GetWidth())<.01)
        assert(math.abs(pin.PulseTexture:GetHeight()-sample[3]*pin:GetHeight())<.01)
    end
    A_Admin.SetMapHighlightPulse(id, nil)
    pin:SetupHighlightPulse()
    assert(not pin.PulseTexture:IsShown())
"#;

#[test]
fn original_forever_stance_storage() {
    let env = startup_with(crate::common::start_in_gamepad_style);
    env.exec("A_Admin.SetManualClock(100); A_Admin.AdvanceTime(.6)")
        .unwrap();
    for (bar, first) in [(7, 265), (8, 273)] {
        {
            let mut state = env.state().borrow_mut();
            state.has_bonus_action_bar = true;
            state.bonus_bar_index = bar;
        }
        env.exec(&format!(
            r#"
            local stance = GamepadMainActionBarFramePageUnit.actionBars.stanceBar
            stance:UpdateStanceBarState()
            assert(#stance.actionButtons>0)
            for index,button in ipairs(stance.actionButtons) do
                assert(button:GetID()=={first}+index-1)
            end
        "#
        ))
        .unwrap();
    }
}

#[test]
fn original_forever_travel_pass_lookup() {
    let env = startup();
    env.exec("ShowUIPanel(FriendsFrame); A_Admin.SetPartySize(1); A_Admin.SetPartyLeader(0)")
        .unwrap();
    let project = env.eval("return WOW_PROJECT_ID").unwrap();
    {
        let mut state = env.state().borrow_mut();
        for (index, account) in state.bnet_friends[0].game_accounts.iter_mut().enumerate() {
            account.wow_project_id = project;
            account.player_guid = format!("Player-1-{:08}", 87 + index);
            account.is_online = true;
        }
    }
    let uther = crate::common::bnet_friend_index(&env, "Uther");
    for (index, id) in [(2, 200001), (3, 200002)] {
        env.exec(&format!(r#"
            FriendsFrame_SetupTravelPassDropdown({uther}, FriendsFrame)
            local menu = assert(Menu.GetManager():GetOpenMenu())
            local choice
            menu:EnumerateElementDescriptions(function(i, desc) if i=={index} then choice=desc end end)
            assert(choice and choice:Pick(MenuInputContext.MouseButton, 'LeftButton'))
            Menu.GetManager():CloseMenus()
        "#)).unwrap();
        assert_eq!(
            env.state().borrow().last_bnet_invite_game_account_id,
            Some(id)
        );
    }
}
