#![cfg(feature = "client-wowforever")]

use wow_ui_sim::c_api::c_housing::HousingArea;
use wow_ui_sim::c_api::forever_startup::PurchasableBankTab;
use wow_ui_sim::lua_api::WowLuaEnv;

fn load_startup(env: &WowLuaEnv) {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    crate::common::load_profile_framexml(env);
    for addon in wow_ui_sim::loader::discover_blizzard_startup_addons_for_screen(
        &ui,
        wow_ui_sim::screen::ScreenKind::Game,
    ) {
        wow_ui_sim::loader::load_startup_addon(
            &env.loader_env(),
            &addon.toc_path,
            addon.kind,
            None,
        )
        .unwrap_or_else(|error| panic!("{}: {error}", addon.name));
    }
}

fn startup() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    load_startup(&env);
    env
}

#[test]
fn forever_console_exec_updates_two_cvars() {
    let env = startup();
    env.exec(
        r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_Console'))
        RegisterCVar('laneConsoleScale', '0')
        for _, value in ipairs({'7', '14'}) do
            DeveloperConsole:ExecuteCommand('laneConsoleScale ' .. value)
            assert(GetCVar('laneConsoleScale') == value)
        end
    "#,
    )
    .unwrap();
}

#[test]
fn forever_console_control_tab_prints_matching_commands() {
    startup().exec(CONSOLE_MATCHES).unwrap();
}

const CONSOLE_MATCHES: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_Console'))
    RegisterCVar('laneSearchAlpha', '0')
    RegisterCVar('laneSearchBeta', '0')
    A_Admin.SetControlKeyDown(true)
    local console = assert(DeveloperConsole)
    for _, suffix in ipairs({'Alpha', 'Beta'}) do
        console:Clear()
        local query = ('search' .. suffix):lower()
        console.EditBox:SetText(query)
        console.EditBox:SetCursorPosition(#query)
        console:OnEditBoxTabPressed()
        local messages = console.savedVars.messageHistory
        assert(#messages == 2 and messages[1][1] == "'laneSearch" .. suffix .. "'")
        assert(messages[2][1] == "1 matches for '" .. query .. "'")
    end
"#;

#[test]
fn forever_dungeon_menu_selects_normal_and_heroic() {
    startup()
        .exec(
            r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_UnitPopupShared'))
        for _, button in ipairs({UnitPopupDungeonDifficulty2ButtonMixin,
                                 UnitPopupDungeonDifficulty1ButtonMixin}) do
            button:OnClick()
            assert(GetDungeonDifficultyID() == button:GetDifficultyID())
        end
    "#,
        )
        .unwrap();
}

#[test]
fn forever_raid_menu_selects_mythic_and_normal() {
    let env = startup();
    env.exec(RAID_DIFFICULTIES).unwrap();
    for (button, expected) in [(3, 16), (1, 14)] {
        env.exec(&format!(
            "UnitPopupRaidDifficulty{button}ButtonMixin:OnClick()"
        ))
        .unwrap();
        assert_eq!(
            env.state().borrow().world.pending_raid_difficulty,
            Some((expected, false))
        );
        assert_eq!(env.eval::<i32>("return GetRaidDifficultyID()").unwrap(), 14);
    }
    env.exec(NONLEADER_DIFFICULTY).unwrap();
    assert_eq!(
        env.state().borrow().world.pending_raid_difficulty,
        Some((14, false))
    );
}

const NONLEADER_DIFFICULTY: &str = r#"
    A_Admin.SetPartySize(2)
    A_Admin.SetPartyLeader(1)
    assert(IsInGroup() and not UnitIsGroupLeader('player'))
    UnitPopupRaidDifficulty3ButtonMixin:OnClick()
    SetRaidDifficultyID(DifficultyUtil.ID.PrimaryRaidMythic, true)
"#;

#[test]
fn forever_legacy_raid_menu_selects_two_sizes() {
    let env = startup();
    env.exec(RAID_DIFFICULTIES).unwrap();
    for (button, expected) in [(2, 4), (1, 3)] {
        env.exec(&format!(
            "UnitPopupLegacyRaidDifficulty{button}ButtonMixin:OnClick()"
        ))
        .unwrap();
        assert_eq!(
            env.state().borrow().world.pending_legacy_raid_difficulty,
            Some((expected, false))
        );
        assert_eq!(
            env.eval::<i32>("return GetLegacyRaidDifficultyID()")
                .unwrap(),
            3
        );
    }
}

const RAID_DIFFICULTIES: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_UnitPopup'))
    A_Admin.SetDifficultyInfoObservations([=[[
       {"difficultyID":3,"name":"10 Normal","instanceType":"raid","maxPlayers":10,
        "isLegacy":true,"isHeroic":false,"isChallengeMode":false,"displayHeroic":false,
        "displayMythic":false,"isLFR":false,"isUserSelectable":true},
       {"difficultyID":4,"name":"25 Normal","instanceType":"raid","maxPlayers":25,
        "isLegacy":true,"isHeroic":false,"isChallengeMode":false,"displayHeroic":false,
        "displayMythic":false,"isLFR":false,"isUserSelectable":true},
       {"difficultyID":14,"name":"Primary normal","instanceType":"raid",
        "isLegacy":false,"isHeroic":false,"isChallengeMode":false,"displayHeroic":false,
        "displayMythic":false,"isLFR":false,"isUserSelectable":true},
       {"difficultyID":16,"name":"Primary mythic","instanceType":"raid",
        "isLegacy":false,"isHeroic":false,"isChallengeMode":false,"displayHeroic":false,
        "displayMythic":true,"isLFR":false,"isUserSelectable":true}
    ]]=])
    assert(DifficultyUtil.GetMaxPlayers(3) == 10)
    assert(DifficultyUtil.GetMaxPlayers(4) == 25)
"#;

#[test]
fn forever_skills_panel_shows_two_glancing_profiles() {
    let env = startup();
    env.exec(GLANCING_BLOWS).unwrap();
    for (level, adjusted, rank, chance, penalty) in [
        (60, false, 300, "40%", "25%"),
        (62, true, 310, "80%", "45%"),
    ] {
        let mut sim = env.state().borrow_mut();
        sim.player.level = level;
        sim.player.glancing_inputs.adjusted_mode = adjusted;
        sim.player.glancing_inputs.class_glancing_field = Some(0);
        drop(sim);
        env.exec(&format!(
            "ShowGlancingSkill({rank}, {chance:?}, {penalty:?})"
        ))
        .unwrap();
    }
}

const GLANCING_BLOWS: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_UIPanels_Game'))
    local detail = assert(SkillsFrame.SkillDetailFrame)
    function ShowGlancingSkill(rank, chance, penalty)
        detail:ResetRows()
        detail:AddWeaponSkillRows({skillID = 54, rank = rank, modifier = 0})
        local pool = detail.rowPools:GetPool('CharacterFrameSidePaneWrappedRowTemplate')
        for row in pool:EnumerateActive() do
            local text = row.Label:GetText()
            if text and text:find(chance, 1, true) and text:find(penalty, 1, true) then return end
        end
        error('missing expected glancing chance and penalty for ' .. rank)
    end
"#;

#[test]
fn forever_friends_story_tab_tooltip_follows_host_policy() {
    let env = startup();
    env.exec(
        r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_FriendsFrame'))
        A_Admin.SetInstanceInfo('Story raid', 'raid', DifficultyUtil.StoryRaidDifficultyID, 1)
        assert(DifficultyUtil.InStoryRaid())
    "#,
    )
    .unwrap();
    for enabled in [true, false] {
        env.state().borrow_mut().world.story_raid_social_tooltip = enabled;
        let visible: bool = env.eval(STORY_TOOLTIP).unwrap();
        assert_eq!(visible, enabled);
    }
}

const STORY_TOOLTIP: &str = r#"
    GameTooltip:Hide()
    FriendsFrame_OnShow(FriendsFrame)
    local enter = FriendsFrameTab3:GetScript('OnEnter')
    if enter then enter(FriendsFrameTab3) end
    return GameTooltip:IsShown() and GameTooltip:GetOwner() == FriendsFrameTab3
"#;

#[test]
fn forever_raf_legacy_button_tracks_affordable_reward() {
    let env = startup();
    env.state().borrow_mut().raf_system_enabled = true;
    env.exec(RAF_CLAIM).unwrap();
}

const RAF_CLAIM: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_RecruitAFriend'))
    A_Admin.AddRAFVersion(1, 4, 1, 3, 0, 0)
    A_Admin.AddRAFVersion(2, 5, 1, 4, 0, 1)
    local button = CreateFromMixins(RecruitAFriendClaimLegacyRewardsButtonMixin)
    for _, args in ipairs({{1, false}, {2, true}}) do
        button.nextReward = {rewardType = Enum.RafRewardType.Mount, rafVersion = args[1]}
        button:ClaimNextReward()
        assert(button.autoClaimRewards == args[2])
    end
    assert(C_RecruitAFriend.GetRAFInfo().claimInProgress)
"#;

#[test]
fn forever_raf_recruitment_popup_requests_refresh_when_enabled() {
    let env = startup();
    for enabled in [false, true] {
        env.state().borrow_mut().raf_system_enabled = enabled;
        env.exec("A_Admin.SetRafLinkGenerationAllowed(true)")
            .unwrap();
        env.exec(RAF_REFRESH).unwrap();
        assert_eq!(
            env.state().borrow().raf_recruitment_refresh_pending,
            enabled
        );
    }
}

const RAF_REFRESH: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_RecruitAFriend'))
    local button = RecruitAFriendFrame.RecruitmentButton
    button:OnClick()
    assert(RecruitAFriendRecruitmentFrame:IsShown())
    button:OnClick()
    assert(not RecruitAFriendRecruitmentFrame:IsShown())
"#;

#[test]
fn original_social_raid_tab_combines_support_and_availability() {
    startup().exec(RAID_TAB_AVAILABILITY).unwrap();
}

const RAID_TAB_AVAILABILITY: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_SocialUI'))
    local frame = assert(SocialUIFrame)
    local definitions = assert(frame.tabDefinitions)
    local raid = assert(definitions[SocialUITabType.RaidList])
    assert(#frame:FilterAvailableTabData({raid}) == 0)
    for _, case in ipairs({{false, true}, {true, false}, {true, true}}) do
        local supported, enabled = unpack(case)
        A_Admin.SetRaidListStatus(supported, enabled)
        local available = frame:FilterAvailableTabData({raid})
        assert((available[1] == raid) == (supported and enabled))
    end
"#;

#[test]
fn original_player_link_routes_who_for_two_display_names() {
    startup().exec(WHO_LINK_WITH_SURNAME).unwrap();
}

const WHO_LINK_WITH_SURNAME: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_UIPanels_Game'))
    local sent
    hooksecurefunc(C_FriendList, 'SendWho', function(query) sent = query end)
    SetModifiedClick('CHATLINK', 'SHIFT')
    A_Admin.SetShiftKeyDown(true)
    assert(IsModifiedClick('CHATLINK'))
    for _, names in ipairs({{'Alara Dawn', 'Alara-Dawn'}, {'Borin Stone', 'Borin-Stone'}}) do
        LinkUtil.ProcessLink('player:' .. names[1] .. ':0:SAY', names[1], {button='LeftButton'})
        assert(sent == WHO_TAG_EXACT .. names[2], tostring(sent))
    end
"#;

#[test]
fn original_narrator_selects_plain_or_replacement_message() {
    let env = startup();
    env.exec(TTS_OVERRIDE).unwrap();
    let replacement: String = env.eval("return UNKNOWN_LANG_TTS_MESSAGE").unwrap();
    let sim = env.state().borrow();
    let messages: Vec<_> = sim
        .voice_chat_speak_requests
        .iter()
        .map(|r| r.text.as_str())
        .collect();
    assert_eq!(
        messages,
        [
            "A clear greeting",
            &replacement,
            "No language marker",
            &replacement
        ]
    );
}

const TTS_OVERRIDE: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_ChatFrame'))
    SetCVar('textToSpeech', '1')
    A_Admin.SetTtsVoices({{voiceID=0, name='Fixture voice'}})
    C_TTSSettings.SetVoiceOption(Enum.TtsVoiceType.Standard, 0)
    C_TTSSettings.SetChatTypeEnabled('SAY', true)
    C_TTSSettings.SetSetting(Enum.TtsBoolSetting.AddCharacterNameToSpeech, false)
    local function narrate(text, language)
        TextToSpeech_StopAll()
        TextToSpeechFrame_MessageEventHandler(TextToSpeechFrame, 'CHAT_MSG_SAY',
            text, 'Visitor', nil, nil, nil, nil, nil, nil, nil, language)
    end
    A_Admin.SetTtsLanguageProficiency(7, 300, 300)
    narrate('A clear greeting', 7)
    A_Admin.SetTtsLanguageProficiency(7, 300, 299)
    narrate('An opaque greeting', 7)
    narrate('No language marker', 297)
    narrate('|L7-an embedded greeting|l', 297)
"#;

#[test]
fn original_tutorial_buttons_record_continue_and_skip() {
    let env = startup();
    env.exec(TUTORIAL_START_CHOICES).unwrap();
}

const TUTORIAL_START_CHOICES: &str = r#"
    assert(C_AddOns.LoadAddOn('Blizzard_NewPlayerExperience'))
    local frame = assert(TutorialKeyboardMouseFrame_Frame)
    frame:KeyboardMouseConfirmButton_OnClick()
    frame:KeyboardMouseSkipTutorialButton_OnClick()
    local choices = A_Admin.GetTutorialStartChoices()
    assert(#choices == 2 and choices[1] == false and choices[2] == true)
"#;

#[test]
fn original_debuff_frame_projects_two_warning_records() {
    let env = startup();
    env.exec("assert(C_AddOns.IsAddOnLoaded('Blizzard_BuffFrame'))")
        .unwrap();
    let mut aura = env.state().borrow().player.buffs[0].clone();
    aura.is_helpful = false;
    for (spell_id, expected) in [(9043, "Warning Alpha"), (9044, "Warning Beta")] {
        aura.spell_id = spell_id;
        env.state().borrow_mut().player.buffs = vec![aura.clone()];
        env.exec(&format!("A_Admin.SetDeadlyDebuffInfo({spell_id}, {expected:?}, 1, nil, 99); DebuffFrame:UpdateAuras()")).unwrap();
        let text: String = env
            .eval("return DebuffFrame.deadlyDebuffInfo[1].warningText")
            .unwrap();
        assert_eq!(text, expected);
    }
}

const DISCORD_GUILD_CONTROL_MENU: &str = r#"
    local function pick_data(description, data)
        for _, entry in description:EnumerateElementDescriptions() do
            if entry:GetData() == data then
                assert(entry:Pick(MenuInputContext.MouseButton, "LeftButton"))
                return
            end
        end
        error("menu description missing data " .. data)
    end
    A_Admin.SetGuildInfo("Test Guild", "Guild Master", 1)
    SetCVar("discordClientEnabled", "1")
    A_Admin.SetDiscordServers({
        { name = "North", channels = { { name = "general" }, { name = "raids" } } },
        { name = "South", channels = { { name = "guild" } } },
    })
    ShowUIPanel(GuildControlUI)
    GuildControlUI.dropdown:Click()
    pick_data(GuildControlUI.dropdown:GetMenuDescription(), 4)
    assert(GuildControlUI.selectedTab == 4)
    DiscordUnlinkFrame.button:Click()
    assert(C_Discord.IsUserOAuthed())
    local serverDropdown = GuildControlUI.discordFrame.serverDropdown
    serverDropdown:Click()
    pick_data(serverDropdown:GetMenuDescription(), 1)
    assert(GuildControlUI.discordFrame.channelListTitle:GetText():find("North", 1, true))
    local channelDropdown = GuildControlUI.discordFrame.channelDropdown
    channelDropdown:Click()
    local channels = channelDropdown:GetMenuDescription()
    assert(channels:HasElements())
    pick_data(channels, 2)
    assert(GuildControlUI.selectedDiscordChannel == 2)
    serverDropdown:Click()
    pick_data(serverDropdown:GetMenuDescription(), 2)
    assert(GuildControlUI.discordFrame.channelListTitle:GetText():find("South", 1, true))
    channelDropdown:Click()
    pick_data(channelDropdown:GetMenuDescription(), 1)
    assert(GuildControlUI.selectedDiscordChannel == 1)
"#;

#[test]
fn forever_gamepad_core_binding_context_tracks_interface_events() {
    let env = startup();
    env.exec(
        r#"
        local context = Enum.BindingContext.GamepadModeInGameCore
        assert(C_KeyBindings.IsBindingContextActive(context) == false)
        A_Admin.SetUsingGamepad(true)
        A_Admin.FireEvent("INPUT_DEVICE_INTERFACE_TRANSITION", Enum.InputDeviceInterfaceType.Gamepad, Enum.InputDeviceInterfaceType.Mkb)
        assert(C_KeyBindings.IsBindingContextActive(context) == true)
        A_Admin.SetUsingGamepad(false)
        A_Admin.FireEvent("INPUT_DEVICE_INTERFACE_TRANSITION", Enum.InputDeviceInterfaceType.Mkb, Enum.InputDeviceInterfaceType.Gamepad)
        assert(C_KeyBindings.IsBindingContextActive(context) == false)
        "#,
    )
    .expect("Gamepad Core activates and deactivates its binding context");
}

#[test]
fn forever_guild_control_menus_follow_supplied_discord_servers() {
    let env = startup();
    env.exec(DISCORD_GUILD_CONTROL_MENU)
        .expect("Guild Control menus show supplied Discord server and channel choices");
}

#[test]
fn forever_original_guild_menu_projects_discord_cvar() {
    let env = startup();
    env.state()
        .borrow()
        .cvars
        .register("discordClientEnabled", Some("0"));
    for enabled in [false, true] {
        assert!(
            env.state()
                .borrow()
                .cvars
                .set("discordClientEnabled", if enabled { "1" } else { "0" })
        );
        let found = env
            .eval::<bool>(
                r#"
            GuildControlUI_SetupSelected(1)
            GuildControlUI.dropdown:GenerateMenu()
            local description = GuildControlUI.dropdown:GetMenuDescription()
            for _, entry in description:EnumerateElementDescriptions() do
                if entry:GetData() == 4 then return true end
            end
            return false
            "#,
            )
            .unwrap();
        assert_eq!(found, enabled);
        assert_eq!(
            env.eval::<bool>("return C_Discord.IsEnabled()").unwrap(),
            enabled
        );
    }
}

#[test]
fn forever_original_raid_manager_projects_ping_availability() {
    let env = startup();
    env.exec(
        r#"
        CompactRaidFrameManager_OnLoad(CompactRaidFrameManager)
        local menu = CompactRaidFrameManager.displayFrame.RestrictPingsDropdown:GetMenuDescription()
        assert(not menu or not menu:HasElements())
        "#,
    )
    .unwrap();
    env.state().borrow_mut().forever_startup.ping_enabled = true;
    env.exec(
        r#"
        CompactRaidFrameManager_OnLoad(CompactRaidFrameManager)
        CompactRaidFrameManager.displayFrame.RestrictPingsDropdown:GenerateMenu()
        local menu = CompactRaidFrameManager.displayFrame.RestrictPingsDropdown:GetMenuDescription()
        assert(menu:HasElements())
        assert(C_Ping.IsPingSystemEnabled() == true)
        "#,
    )
    .unwrap();
}

#[test]
fn forever_original_bank_lock_consumer_projects_nullable_reason() {
    let env = startup();
    env.exec(
        r#"
        lockProbe = CreateFromMixins(BankPanelMixin)
        lockProbe.bankType = Enum.BankType.Character
        assert(lockProbe:IsBankTypeLocked() == false)
        assert(C_Bank.FetchBankLockedReason(Enum.BankType.Character) == nil)
        assert(select('#', C_Bank.FetchBankLockedReason(Enum.BankType.Character)) == 1)
        "#,
    )
    .unwrap();
    let bank_type = env.eval::<i32>("return Enum.BankType.Character").unwrap();
    let reason = env
        .eval::<i32>("return Enum.BankLockedReason.BankConversionFailed")
        .unwrap();
    env.state()
        .borrow_mut()
        .forever_startup
        .bank_locked_reasons
        .insert(bank_type, reason);
    env.exec(
        r#"
        assert(lockProbe:IsBankTypeLocked() == true)
        assert(C_Bank.FetchBankLockedReason(Enum.BankType.Character) == Enum.BankLockedReason.BankConversionFailed)
        assert(C_Bank.FetchBankLockedReason(Enum.BankType.Account) == nil)
        "#,
    ).unwrap();
}

#[test]
fn forever_original_tts_consumer_marks_character_settings_saved() {
    let env = startup();
    env.exec(
        r#"
        assert(C_TTSSettings.GetCharacterSettingsSaved() == false)
        TextToSpeechFrame.loaded = false
        TextToSpeechFrame.loadedEvents = {
            PLAYER_ENTERING_WORLD = true,
            VARIABLES_LOADED = true,
            ADDON_LOADED = true,
        }
        TextToSpeechFrame_CheckLoad(TextToSpeechFrame)
        assert(C_TTSSettings.GetCharacterSettingsSaved() == true)
        assert(select('#', C_TTSSettings.MarkCharacterSettingsSaved()) == 0)
        "#,
    )
    .unwrap();
}

#[test]
fn forever_original_game_housing_consumer_reads_spatial_state() {
    let env = startup();
    for area in [
        None,
        Some(HousingArea::HouseInterior),
        Some(HousingArea::PlotExterior),
    ] {
        env.state().borrow_mut().housing.current_housing_area = area;
        assert_eq!(
            env.eval::<bool>("return C_Housing.IsInsideHouseOrPlot()")
                .unwrap(),
            area.is_some()
        );
        if area.is_none() {
            env.exec("assert(GameEvent.HandlePlayerEnteringWorld(nil, 'PLAYER_ENTERING_WORLD', false, false) == true)").unwrap();
        } else {
            // 70532 Blizzard_HousingControls.toc: ## AllowLoadGameType: standard.
            // The sole HousingControls_LoadUI publisher is excluded from camelot.
            let error = env.eval::<String>(r#"
                assert(HousingControls_LoadUI == nil)
                local ok, error = pcall(GameEvent.HandlePlayerEnteringWorld, nil, 'PLAYER_ENTERING_WORLD', false, false)
                assert(not ok)
                return error
            "#).unwrap();
            assert_eq!(
                error,
                "...ce/AddOns/Blizzard_Game/Mainline/EventImplementation.lua:852: attempt to call a nil value"
            );
        }
    }
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let toc = wow_ui_sim::toc::TocFile::from_file(
        &ui.join("Blizzard_HousingControls/Blizzard_HousingControls.toc"),
    )
    .unwrap();
    assert!(toc.is_game_type_restricted());
    assert!(
        !env.eval::<bool>("return C_AddOns.IsAddOnLoaded('Blizzard_HousingControls')")
            .unwrap()
    );
}

#[test]
fn forever_original_gamepad_core_removes_temporary_cvars() {
    let env = WowLuaEnv::new().unwrap();
    assert!(env.state().borrow().cvars.set("SoftTargetEnemy", "2"));
    env.exec("C_CVar.SetTempCVar('SoftTargetEnemy', '7')")
        .unwrap();
    load_startup(&env);
    assert_eq!(
        env.state().borrow().cvars.get("SoftTargetEnemy").as_deref(),
        Some("2")
    );
    assert!(env.state().borrow().cvars.set("SoftTargetEnemy", "3"));
    env.exec("assert(GetCVar('SoftTargetEnemy') == '3'); assert(C_CVar.GetCVar('SoftTargetEnemy') == '3')").unwrap();
    assert_eq!(
        env.state().borrow().cvars.get("SoftTargetEnemy").as_deref(),
        Some("3")
    );
    let saved = env.state().borrow().cvars.get("SoftTargetEnemy");
    env.exec("C_CVar.SetTempCVar('SoftTargetEnemy', '9')")
        .unwrap();
    assert_eq!(
        env.eval::<String>("return GetCVar('SoftTargetEnemy')")
            .unwrap(),
        "9"
    );
    assert_eq!(
        env.eval::<String>("return C_CVar.GetCVar('SoftTargetEnemy')")
            .unwrap(),
        "9"
    );
    let core = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path()
        .unwrap()
        .join("Blizzard_Gamepad/Core.lua");
    env.exec(&std::fs::read_to_string(core).unwrap()).unwrap();
    assert_eq!(
        env.eval::<Option<String>>("return GetCVar('SoftTargetEnemy')")
            .unwrap(),
        saved
    );
    assert_eq!(env.state().borrow().cvars.get("SoftTargetEnemy"), saved);
    assert!(env.state().borrow().cvars.set("SoftTargetEnemy", "4"));
    env.exec("assert(GetCVar('SoftTargetEnemy') == '4'); assert(C_CVar.GetCVar('SoftTargetEnemy') == '4')").unwrap();
    assert_eq!(
        env.state().borrow().cvars.get("SoftTargetEnemy").as_deref(),
        Some("4")
    );
}

#[test]
fn forever_original_bank_tabs_project_maximum_state() {
    let env = startup();
    let bank_type = env.eval::<i32>("return BankPanel.bankType").unwrap();
    env.exec(
        r#"
        BankPanel:RefreshBankTabs()
        assert(BankPanel.PurchaseTab:IsShown())
        assert(C_Bank.HasMaxBankTabs(BankPanel.bankType) == false)
        "#,
    )
    .unwrap();
    env.state()
        .borrow_mut()
        .forever_startup
        .max_bank_tab_types
        .insert(bank_type);
    env.exec(
        r#"
        BankPanel:RefreshBankTabs()
        assert(not BankPanel.PurchaseTab:IsShown())
        assert(C_Bank.HasMaxBankTabs(BankPanel.bankType) == true)
        assert(select('#', C_Bank.HasMaxBankTabs(BankPanel.bankType)) == 1)
        "#,
    )
    .unwrap();
}

/// Both pairs flip each control, so a constant or no-op producer fails one.
const TTS_CHECKBOX_PAIRS: &str = r#"
    local panel = TextToSpeechFrame.PanelContainer
    local name = Enum.TtsBoolSetting.AddCharacterNameToSpeech
    local narrate = Enum.TtsBoolSetting.NarrateMyMessages
    local function checked(button) return button:GetChecked() and true or false end
    for _, pair in ipairs({ { true, false }, { false, true } }) do
        C_TTSSettings.SetSetting(name, pair[1])
        C_TTSSettings.SetSetting(narrate, pair[2])
        TextToSpeechFrame_Update(TextToSpeechFrame)
        assert(checked(panel.AddCharacterNameToSpeechCheckButton) == pair[1])
        assert(checked(panel.NarrateMyMessagesCheckButton) == pair[2])
        assert(C_TTSSettings.GetSetting(name) == pair[1])
        assert(select('#', C_TTSSettings.GetSetting(narrate)) == 1)
    end
"#;

#[test]
fn forever_original_tts_checkboxes_project_bool_settings() {
    let env = startup();
    env.exec(TTS_CHECKBOX_PAIRS).unwrap();
}

#[test]
fn forever_original_ping_menu_projects_party_restriction() {
    let env = startup();
    env.state().borrow_mut().forever_startup.ping_enabled = true;
    for restriction in [0, 3] {
        env.exec(&format!("C_PartyInfo.SetRestrictPings({restriction})"))
            .unwrap();
        let selected = env
            .eval::<i32>(
                r#"
            CompactRaidFrameManager_OnLoad(CompactRaidFrameManager)
            local dropdown = CompactRaidFrameManager.displayFrame.RestrictPingsDropdown
            dropdown:GenerateMenu()
            local description = dropdown:GetMenuDescription()
            local selected, count = nil, 0
            for _, entry in description:EnumerateElementDescriptions() do
                if entry:IsSelected() then
                    selected, count = entry:GetData(), count + 1
                end
            end
            assert(count == 1)
            assert(Enum.RestrictPingsTo.None == 0 and Enum.RestrictPingsTo.TankHealer == 3)
            return selected
            "#,
            )
            .unwrap();
        assert_eq!(selected, i32::from(restriction));
    }
}

#[test]
fn forever_original_bank_first_slot_reads_optional_offer() {
    let env = startup();
    env.exec(
        r#"
        BankFrame:PurchaseFirstSlot()
        assert(C_Bank.FetchNextPurchasableBankTabData(Enum.BankType.Character) == nil)
        assert(select('#', C_Bank.FetchNextPurchasableBankTabData(Enum.BankType.Character)) == 1)
        "#,
    )
    .unwrap();
    let bank_type = env.eval::<i32>("return Enum.BankType.Character").unwrap();
    env.state()
        .borrow_mut()
        .forever_startup
        .next_bank_tabs
        .insert(
            bank_type,
            PurchasableBankTab {
                tab_cost: 4200,
                can_afford: false,
                purchase_prompt_title: "Bank tab offer".to_owned(),
                purchase_prompt_body: "A supplied paid tab".to_owned(),
                purchase_prompt_confirmation: "Confirm tab offer".to_owned(),
            },
        );
    env.exec(
        r#"
        BankFrame:PurchaseFirstSlot()
        local data = C_Bank.FetchNextPurchasableBankTabData(Enum.BankType.Character)
        assert(data.tabCost == 4200 and data.canAfford == false)
        assert(data.purchasePromptTitle == "Bank tab offer")
        assert(data.purchasePromptBody == "A supplied paid tab")
        assert(data.purchasePromptConfirmation == "Confirm tab offer")
        assert(C_Bank.FetchNextPurchasableBankTabData(Enum.BankType.Account) == nil)
        "#,
    )
    .unwrap();
    env.state()
        .borrow_mut()
        .forever_startup
        .next_bank_tabs
        .clear();
    env.exec("BankFrame:PurchaseFirstSlot(); assert(C_Bank.FetchNextPurchasableBankTabData(Enum.BankType.Character) == nil)").unwrap();
}

#[test]
fn forever_original_social_consumer_accepts_raid_status_event() {
    let env = startup();
    env.exec(
        r#"
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('SOCIAL_UI_RAID_LIST_SYSTEM_STATUS_UPDATED')
        assert(frame:IsEventRegistered('SOCIAL_UI_RAID_LIST_SYSTEM_STATUS_UPDATED'))
        "#,
    )
    .unwrap();
    assert!(
        !env.state()
            .borrow()
            .lua_errors
            .iter()
            .any(|error| error.contains("SOCIAL_UI_RAID_LIST_SYSTEM_STATUS_UPDATED"))
    );
}

#[test]
fn forever_trade_menu_requires_full_control() {
    startup()
        .exec(
            r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_UnitPopupShared'))
        for _, enabled in ipairs({true, false}) do
            A_Admin.SetPlayerFullControl(enabled)
            assert(UnitPopupTradeButtonMixin:IsEnabled({unit = 'player'}) == enabled)
        end
    "#,
        )
        .unwrap();
}

#[test]
fn forever_paper_doll_displays_supplied_rune_recharge() {
    startup().exec(RUNE_RECHARGE).unwrap();
}

const RUNE_RECHARGE: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_UIPanels_Game'))
    A_Admin.SetPlayerClass(6)
    A_Admin.SetManualClock(100)
    local frame = CreateFrame('Frame', nil, UIParent, 'CharacterStatFrameTemplate')
    assert(PaperDollFrame_SetRuneRegen(frame, 'player') == 0)
    local haste = math.max(0, GetHaste())
    for _, length in ipairs({4, 7}) do
        A_Admin.SpendRune(1, length)
        local duration = length / (1 + haste / 100)
        assert(math.abs(PaperDollFrame_SetRuneRegen(frame, 'player') - duration) < 0.001)
        assert(frame:IsShown() and frame.Value:GetText() == format(STAT_RUNE_REGEN_FORMAT, duration))
        A_Admin.AdvanceTime(length + 1)
    end
"#;

// Forever 1.60.1.70707 has one UIExpansionDisplayInfo row: level 0, release type 1.
#[test]
fn forever_expansion_display_follows_the_pinned_record() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(GetClientDisplayExpansionLevel() == 0 and GetAccountExpansionLevel() == 0)
        assert(not CanUpgradeToCurrentExpansion())
        local info = GetExpansionDisplayInfo(0)
        assert(info.logo == 8205333 and info.banner == "GarrMission_MissionIcon-Blacksmithing")
        assert(info.highResBackgroundID == 7955575 and info.lowResBackgroundID == 7955575)
        assert(info.textureKit == "")
        assert(info.glueAmbianceSoundKit == 9902 and info.glueMusicSoundKit == 47598)
        assert(info.glueCreditsSoundKit == 10763)
        assert(#info.features == 3 and info.features[1].icon == 236669)
        assert(info.features[2].icon == 236567 and info.features[2].text == "Journey to Level 60")
        assert(info.features[3].icon == 1064187)
        assert(GetExpansionDisplayInfo(0, 1).logo == 8205333)
        assert(GetExpansionDisplayInfo(0, 2) == nil)
        assert(GetExpansionDisplayInfo(1) == nil and GetExpansionDisplayInfo(10) == nil)
    "#,
    )
    .unwrap();
}

#[test]
fn forever_character_lock_checks_expansion_offer() {
    with_glue(&["Blizzard_GlueXML"], |env| {
        let current: i32 = env.eval("return GetClientDisplayExpansionLevel()").unwrap();
        for (owned, available) in [(current - 1, true), (current, false)] {
            env.state().borrow_mut().account_expansion_level = Some(owned);
            let unlock: bool = env
                .eval(
                    r#"
                local row = { lockCharacterSelectButton = { isLockedByExpansion = true } }
                return CharacterSelectListNotificationButtonMixin.CanUnlockByExpansionPurchase(row)
            "#,
                )
                .unwrap();
            assert_eq!(unlock, available);
        }
    });
}

fn with_glue(roots: &[&str], run: impl FnOnce(&WowLuaEnv)) {
    crate::common::blizzard_addon_harness::with_blizzard_addon_glue_smoke_shape(
        roots,
        &[],
        |env, _| run(env),
    );
}

fn timerunning_click(script: &str, notification: fn(i32) -> LiveEventClick) {
    with_glue(&["Blizzard_TimerunningCharacterCreate"], |env| {
        let seasons: (i32, i32) = env
            .eval(
                r#"
            local seasons = Constants.TimerunningConsts
            return seasons.TIMERUNNING_SEASON_PANDARIA, seasons.TIMERUNNING_SEASON_LEGION
        "#,
            )
            .unwrap();
        for season in [seasons.0, seasons.1] {
            env.state().borrow_mut().active_timerunning_season_id = season;
            env.exec(script).unwrap();
        }
        assert_eq!(
            env.state().borrow().live_event_clicks,
            [notification(seasons.0), notification(seasons.1)]
        );
    });
}

use wow_ui_sim::c_api::c_live_event::LiveEventClick;

#[test]
fn forever_timerunning_banner_dispatches_the_selected_season() {
    timerunning_click("TimerunningEventBanner:OnClick()", LiveEventClick::Banner);
}

#[test]
fn forever_timerunning_popup_dispatches_the_selected_season() {
    timerunning_click(
        r#"
        TimerunningChoicePopup:Show()
        local choice = TimerunningChoiceDialogCreateTimerunning
        choice:OnShow()
        choice.SelectButton:GetScript('OnClick')(choice.SelectButton)
    "#,
        LiveEventClick::Popup,
    );
}

fn ping_ui() -> WowLuaEnv {
    let env = startup();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.exec(
        r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_PingUI'))
        Manager = assert(__secureenv.PingManager)
        PingErrors = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('PING_SYSTEM_ERROR')
        listener:SetScript('OnEvent', function(_, _, text) table.insert(PingErrors, text) end)
        A_Admin.SetManualClock(100)
        SetCVar('enablePings', 1)
    "#,
    )
    .unwrap();
    env
}

#[test]
fn forever_ping_receiver_distinguishes_unit_frame_and_blocker() {
    ping_ui().exec(PING_RECEIVERS).unwrap();
}

const PING_RECEIVERS: &str = r#"
    local function place(frame, strata)
        frame:SetFrameStrata(strata)
        frame:SetSize(80, 80)
        frame:SetPoint('BOTTOMLEFT', WorldFrame, 'BOTTOMLEFT', 300, 300)
    end
    local unit = CreateFrame('Frame', nil, nil, 'PingableUnitFrameTemplate')
    unit.unit = 'player'
    place(unit, 'DIALOG')
    local target = Manager:DeterminePingTarget(340, 340)
    assert(target.targetState == Enum.PingSetTargetState.Ok and target.hasUITarget)
    assert(target.uiTargetInfo.guid == UnitGUID('player'))
    local blocker = CreateFrame('Frame')
    blocker:SetToplevel(true)
    place(blocker, 'FULLSCREEN_DIALOG')
    local blocked = Manager:DeterminePingTarget(340, 340)
    assert(blocked.targetState == Enum.PingSetTargetState.Failed and not blocked.hasUITarget)
    assert(not (C_PingSecure and C_PingSecure.GetTargetPingReceiver))
"#;

#[test]
fn forever_ping_drag_displays_error_only_in_drag_mode() {
    ping_ui()
        .exec(
            r#"
        assert(not PingFrame.radialParent)
        SetCVar('pingMode', Enum.PingMode.ClickDrag)
        PingListenerFrame:OnDragStart()
        assert(#PingErrors == 1 and PingErrors[1] == PING_FAILED_GENERIC)
        SetCVar('pingMode', Enum.PingMode.KeyDown)
        PingListenerFrame:OnDragStart()
        assert(#PingErrors == 1)
    "#,
        )
        .unwrap();
}

fn pending_ping(guid: &str, position: [f32; 3]) -> PingPendingTarget {
    PingPendingTarget {
        target_guid: guid.into(),
        position,
        transport_guid: "Transport-0-0-0-0-1-0".into(),
    }
}

use wow_ui_sim::c_api::c_ping_secure::PingPendingTarget;

#[test]
fn forever_ping_cancel_clears_unit_and_point_targets() {
    let env = ping_ui();
    let guid: String = env.eval("return UnitGUID('player')").unwrap();
    for pending in [
        pending_ping(&guid, [0.0; 3]),
        pending_ping("", [4.0, 5.0, 6.0]),
    ] {
        env.state().borrow_mut().ping_pending = pending;
        env.exec("Manager:CancelPendingPing()").unwrap();
        assert_eq!(
            env.state().borrow().ping_pending,
            PingPendingTarget::default()
        );
    }
}

#[test]
fn forever_ping_manager_reports_unresolved_unit_but_accepts_self() {
    ping_ui()
        .exec(
            r#"
        Manager:SendPing(Enum.PingSubjectType.Assist, {guid = UnitGUID('player')})
        assert(#PingErrors == 0)
        Manager:SendPing(Enum.PingSubjectType.Assist, {guid = 'Creature-0-0-0-0-12345-0000000000'})
        assert(#PingErrors == 1 and PingErrors[1] == PING_FAILED_OUT_OF_PING_AREA)
    "#,
        )
        .unwrap();
}

#[test]
fn forever_ping_manager_consumes_pending_unit_and_reports_empty_target() {
    let env = ping_ui();
    let guid: String = env.eval("return UnitGUID('player')").unwrap();
    env.state().borrow_mut().ping_pending = pending_ping(&guid, [0.0; 3]);
    env.exec(
        r#"
        Manager:SendPing(Enum.PingSubjectType.Assist, {})
        assert(#PingErrors == 0)
        Manager:SendPing(Enum.PingSubjectType.Assist, {})
        assert(#PingErrors == 1 and PingErrors[1] == PING_FAILED_GENERIC)
    "#,
    )
    .unwrap();
    assert_eq!(
        env.state().borrow().ping_pending,
        PingPendingTarget::default()
    );
}

fn original_cast_bar() -> WowLuaEnv {
    let env = startup();
    env.exec("LaneCastBar = CreateFrame('StatusBar', nil, UIParent, 'NamePlateCastingBarTemplate'); LaneCastBar.unit = 'player'; LaneCastBar.CastTargetNameText:Show(); LaneCastBar.highlightWhenCastTarget = true").unwrap();
    env
}

fn supply_cast_recipient(env: &WowLuaEnv, name: &str, guid: String) {
    env.exec("A_Admin.SetCasting(2061, 'Flash Heal', 'Interface/Icons/Spell_Holy_FlashHeal', 2)")
        .unwrap();
    let state = env.state();
    let mut sim = state.borrow_mut();
    sim.plain_global_inputs
        .cast_target_classes
        .insert(guid.clone(), "MAGE".into());
    sim.casting.as_mut().unwrap().target = Some(wow_ui_sim::lua_api::state::CastTargetSnapshot {
        guid,
        name: name.into(),
        is_player: true,
    });
}

#[test]
fn lane21_nameplate_cast_indicator_tracks_self_and_other() {
    let env = original_cast_bar();
    let local = env.eval("return UnitGUID('player')").unwrap();
    for (guid, expected) in [(local, true), ("Player-100-00007029".into(), false)] {
        supply_cast_recipient(&env, "Recipient", guid);
        let shown: bool = env.eval("LaneCastBar:UpdateHighlightWhenCastTarget(); return LaneCastBar.CastTargetIndicator:IsShown()").unwrap();
        assert_eq!(shown, expected);
    }
}

#[test]
fn lane21_nameplate_cast_text_tracks_two_recipients() {
    let env = original_cast_bar();
    for (name, guid) in [
        ("Celene", "Player-100-00007029"),
        ("Mara", "Player-100-00007030"),
    ] {
        supply_cast_recipient(&env, name, guid.into());
        let text: String = env.eval("LaneCastBar:UpdateTargetNameText(); return LaneCastBar.CastTargetNameText:GetText()").unwrap();
        assert_eq!(text, name);
    }
}

#[test]
fn lane21_friend_menu_rejects_a_different_server() {
    let env = startup();
    env.exec("A_Admin.SetTarget('Liora', 60, 1, false)")
        .unwrap();
    let local: String = env.eval("return UnitGUID('player')").unwrap();
    let realm = local.split('-').nth(1).unwrap().parse::<u32>().unwrap();
    for (server, expected) in [(realm, true), (realm + 1, false)] {
        env.state()
            .borrow_mut()
            .current_target
            .as_mut()
            .unwrap()
            .guid = format!("Player-{server}-00007029");
        let enabled: bool = env
            .eval("return UnitPopupAddCharacterFriendButtonMixin:IsEnabled({unit = 'target'})")
            .unwrap();
        assert_eq!(enabled, expected);
    }
}

#[test]
fn lane21_hybrid_minimap_follows_two_location_maps() {
    let env = startup();
    env.exec(
        "assert(HybridMinimap_LoadUI()); assert(C_AddOns.IsAddOnLoaded('Blizzard_HybridMinimap'))",
    )
    .unwrap();
    for map_id in [1411, 1429] {
        let selected: (i32, bool) = env
            .eval(&format!(
                r#"
            A_Admin.SetMinimapPresentationState(' {{ "uiMapId": {map_id} }} ')
            HybridMinimap:CheckMap()
            return HybridMinimap.MapCanvas:GetMapID(), HybridMinimap:IsShown()
        "#
            ))
            .unwrap();
        assert_eq!(selected, (map_id, true));
    }
}

#[test]
fn lane21_social_catalog_filters_two_tag_sets() {
    startup()
        .exec(
            r#"
        local interests = SocialUIUtil.GetSupportedBattleNetFriendTagInterestsForCurrentGameType()
        local roles = SocialUIUtil.GetSupportedBattleNetFriendTagRolesForCurrentGameType()
        local t = Enum.BattleNetFriendTag
        local expected = {t.Professions, t.PvP, t.Raiding, t.Dungeons, t.Questing, t.Roleplaying}
        assert(#interests == #expected, 'supported interest count')
        for i, id in ipairs(expected) do assert(interests[i] == id) end
        expected = {t.DamagerRole, t.HealerRole, t.TankRole}
        assert(#roles == #expected, 'supported role count')
        for i, id in ipairs(expected) do assert(roles[i] == id) end
        assert(not C_BattleNet.IsFriendTagSupportedForCurrentGameType(t.Delves))
        assert(not C_BattleNet.IsFriendTagSupportedForCurrentGameType(10))
    "#,
        )
        .unwrap();
}

#[test]
fn lane21_game_mode_promo_labels_follow_the_record() {
    with_glue(&["Blizzard_GameModeSelect"], |env| {
        env.exec("LanePromoOne = 'Hearth'; LanePromoTwo = 'Voyage'; local parent = CreateFrame('Frame', nil, UIParent); parent:Hide(); LanePromo = CreateFrame('Button', nil, parent, 'GameModePromoButtonTemplate')").unwrap();
        for (id, key, expected) in [
            (71, "LanePromoOne", "Hearth"),
            (72, "LanePromoTwo", "Voyage"),
        ] {
            env.state()
                .borrow_mut()
                .game_rules
                .display
                .promo_global_strings
                .insert(id, key.into());
            let labels: (String, String) = env.eval(&format!("LanePromo.gameModeRecordID = {id}; LanePromo:OnShow(); return LanePromo.PromoText.Label:GetText(), LanePromo.PromoText.BGLabel:GetText()")).unwrap();
            assert_eq!(labels, (expected.into(), expected.into()));
        }
    });
}

#[test]
fn lane21_game_mode_changes_the_selected_display() {
    with_glue(&["Blizzard_GameModeSelect"], |env| {
        env.state()
            .borrow_mut()
            .game_rules
            .characterless_login_active = true;
        for (record, screen) in [(71, "Hearth"), (72, "Voyage")] {
            env.state().borrow_mut().game_rules.display.rows.insert(
                record,
                wow_ui_sim::c_api::game_mode_display::GameModeRow {
                    glue_screen_name: screen.into(),
                    ..Default::default()
                },
            );
            let display: String = env.eval(&format!("GameModeFrameMixin.ChangeGameMode(nil, {record}); return C_GameRules.GetGameModeGlueScreenName()")).unwrap();
            assert_eq!(display, screen);
        }
    });
}

#[test]
fn lane21_ping_hover_arms_timer_only_for_live_cooldown() {
    use wow_ui_sim::c_api::PingCooldownInterval;
    let env = ping_ui();
    for (end, expected) in [(99_000, false), (102_000, true)] {
        env.state().borrow_mut().ping_burst.interval = PingCooldownInterval {
            start_time_ms: 98_000,
            end_time_ms: end,
        };
        let armed: bool = env
            .eval("PingListenerFrame:OnEnter(); return PingListenerFrame.cooldownTimer ~= nil")
            .unwrap();
        assert_eq!(armed, expected);
    }
}

#[test]
fn lane21_ping_binding_uses_press_and_release() {
    ping_ui()
        .exec(
            r#"
        SetCVar('pingMode', Enum.PingMode.ClickDrag)
        SetCVar('InputDeviceInterfaceStyle', Enum.InputDeviceInterfaceType.Mkb)
        PingListenerFrame:Hide()
        RunBinding('TOGGLEPINGLISTENER', 'down')
        assert(PingListenerFrame:IsShown(), 'press shows the original listener')
        RunBinding('TOGGLEPINGLISTENER', 'up')
        assert(not PingListenerFrame:IsShown(), 'release hides the original listener')
    "#,
        )
        .unwrap();
}

const LANE_MACRO_PING_FRAMES: &str = r#"
    local function place(frame, x, strata)
        frame:SetFrameStrata(strata)
        frame:SetSize(80, 80)
        frame:SetPoint('BOTTOMLEFT', WorldFrame, 'BOTTOMLEFT', x, 300)
    end
    local blocker = CreateFrame('Frame')
    blocker:SetToplevel(true)
    place(blocker, 300, 'FULLSCREEN_DIALOG')
    local unit = CreateFrame('Frame', nil, nil, 'PingableUnitFrameTemplate')
    unit.unit = 'player'
    place(unit, 500, 'DIALOG')
"#;

#[test]
fn lane21_macro_ping_routes_blocker_and_unit_through_manager() {
    let env = ping_ui();
    env.exec(LANE_MACRO_PING_FRAMES).unwrap();
    let assist = env.eval("return Enum.PingSubjectType.Assist").unwrap();
    env.state()
        .borrow_mut()
        .ping_texture_kits
        .by_type
        .insert(assist, "Assist".into());
    let height = env.state().borrow().screen_height;
    env.state().borrow_mut().mouse_position = Some((340.0, height - 340.0));
    env.exec("PingUtil.SendMacroPing(Enum.PingSubjectType.Attack); assert(#PingErrors == 1 and PingErrors[1] == PING_FAILED_GENERIC)").unwrap();
    env.state().borrow_mut().mouse_position = Some((540.0, height - 340.0));
    env.exec("PingUtil.SendMacroPing(Enum.PingSubjectType.Assist); assert(#PingErrors == 1); assert(Manager.pingSpotPool:GetNumActive() == 1)")
        .unwrap();
}

#[test]
fn original_promo_missing_record_clears_labels() {
    with_glue(&["Blizzard_GameModeSelect"], |env| {
        env.exec(r#"
            local parent = CreateFrame('Frame', nil, UIParent); parent:Hide()
            local promo = CreateFrame('Button', nil, parent, 'GameModePromoButtonTemplate')
            for _, id in ipairs({0, 734}) do
                promo.PromoText.Label:SetText('previous')
                promo.PromoText.BGLabel:SetText('previous')
                promo.gameModeRecordID = id; promo:OnShow()
                assert(not promo.PromoText.Label:GetText() or promo.PromoText.Label:GetText()=='')
                assert(not promo.PromoText.BGLabel:GetText() or promo.PromoText.BGLabel:GetText()=='')
            end
        "#).unwrap();
    });
}

#[test]
fn original_voice_status_reads_native_message_rows() {
    startup().exec(r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_Channels'))
        for _, row in ipairs({
            {Enum.VoiceChatStatusCode.TooManyRequests, 1096, LE_GAME_ERR_VOICE_CHAT_TOO_MANY_REQUESTS, 'ERR_VOICE_CHAT_TOO_MANY_REQUESTS'},
            {Enum.VoiceChatStatusCode.ChannelNameTooShort, 1092, LE_GAME_ERR_VOICE_CHAT_CHANNEL_NAME_TOO_SHORT, 'ERR_VOICE_CHAT_CHANNEL_NAME_TOO_SHORT'},
        }) do
            assert(row[3] == row[2], 'wrong voice message index')
            local name, sound, vocal = GetGameMessageInfo(row[2])
            assert(name == row[4] and sound == nil and vocal == nil, 'wrong voice message metadata')
            assert(Voice_GetGameErrorStringFromStatusCode(row[1]) == _G[row[4]] .. VOICE_CHAT_ERROR_CODE_FORMATTER:format(row[1]))
        end
    "#).unwrap();
}

#[test]
fn lane22_voice_status_projects_supplied_message_names() {
    startup().exec(VOICE_STATUS_MESSAGES).unwrap();
}

const VOICE_STATUS_MESSAGES: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_Channels'))
    local code = Enum.VoiceChatStatusCode.TooManyRequests
    local other = Enum.VoiceChatStatusCode.ChannelNameTooShort
    local errorIndex = LE_GAME_ERR_VOICE_CHAT_TOO_MANY_REQUESTS
    local otherIndex = LE_GAME_ERR_VOICE_CHAT_CHANNEL_NAME_TOO_SHORT
    assert(Voice_GetGameErrorStringFromStatusCode(code) == ERR_VOICE_CHAT_TOO_MANY_REQUESTS .. VOICE_CHAT_ERROR_CODE_FORMATTER:format(code))
    A_Admin.SetGameMessageInfo(errorIndex, 'ERR_INV_FULL')
    A_Admin.SetGameMessageInfo(otherIndex, 'ERR_BADATTACKPOS')
    assert(Voice_GetGameErrorStringFromStatusCode(code) == ERR_INV_FULL .. VOICE_CHAT_ERROR_CODE_FORMATTER:format(code))
    assert(Voice_GetGameErrorStringFromStatusCode(other) == ERR_BADATTACKPOS .. VOICE_CHAT_ERROR_CODE_FORMATTER:format(other))
"#;

#[test]
fn lane22_benchmark_slash_command_sets_and_clears_mode() {
    startup()
        .exec(
            r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_ChatFrameBase'))
        local command = assert(SlashCmdList.BENCHMARK)
        A_Admin.SetGlobalObservations('{"taxiBenchmarkMode":false}')
        command('1')
        assert(GetTaxiBenchmarkMode() == true)
        command('0')
        assert(GetTaxiBenchmarkMode() == false)
    "#,
        )
        .unwrap();
}

fn assert_ping_action_observations(field: &str, first: u32, second: u32) {
    let env = ping_ui();
    env.exec(&format!(
        "PingActionField = {field:?}; PingFirst = {first}; PingSecond = {second}"
    ))
    .unwrap();
    supply_ping_kit(&env, 6, "Assist");
    supply_ping_kit(&env, 7, "Attack");
    env.exec(PING_ACTION_OBSERVATIONS).unwrap();
}

fn supply_ping_kit(env: &WowLuaEnv, id: i32, name: &str) {
    env.state()
        .borrow_mut()
        .ping_texture_kits
        .by_type
        .insert(id, name.into());
}

const PING_ACTION_OBSERVATIONS: &str = r#"
    SetCVar('enablePings', 0)
    Manager:SendPing(nil, {[PingActionField] = PingFirst})
    assert(#PingErrors == 1 and PingErrors[1] == PING_FAILED_DISABLED_BY_SETTINGS)
    SetCVar('enablePings', 1)
    -- Pinned PingConstantsDocumentation.lua:61–62 declares ActionReady=6 and ActionOnCooldown=7.
    A_Admin.SetPingActionObservation(PingActionField, PingFirst, 6)
    A_Admin.SetPingActionObservation(PingActionField, PingSecond, 7)
    Manager:SendPing(nil, {[PingActionField] = PingFirst}, 340, 340)
    Manager:SendPing(nil, {[PingActionField] = PingSecond}, 540, 340)
    assert(#PingErrors == 1)
    local kits = {}
    for spot in Manager.pingSpotPool:EnumerateActive() do kits[spot.GlowIn:GetAtlas()] = true end
    assert(kits.Ping_SpotGlw_Assist_In and kits.Ping_SpotGlw_Attack_In)
"#;

#[test]
fn lane22_player_item_ping_distinguishes_action_observations() {
    assert_ping_action_observations("itemID", 6948, 1728);
}

#[test]
fn lane22_player_spell_ping_distinguishes_action_observations() {
    assert_ping_action_observations("spellID", 133, 116);
}

#[test]
fn lane22_player_spell_category_ping_distinguishes_action_observations() {
    assert_ping_action_observations("spellCategoryID", 4, 30);
}

#[test]
fn lane22_world_ping_target_selection_uses_supplied_hit() {
    let env = ping_ui();
    env.set_screen_size(1600.0, 1200.0);
    env.exec(
        r#"
        local function worldPoint(x, y)
            return not __secureenv.C_PingSecure.GetTargetPingReceiver(x, y)
        end
        local points = {}
        for x=500,1400,100 do
            for y=400,900,100 do
                if worldPoint(x,y) then points[#points+1] = {x,y} end
            end
        end
        local a,b = assert(points[1]), assert(points[2])
        local first = Manager:DeterminePingTarget(unpack(a))
        assert(first.targetState == Enum.PingSetTargetState.Failed and not first.hasUITarget)
        A_Admin.SetPingWorldHit(b[1], b[2], UnitGUID('player'))
        local second = Manager:DeterminePingTarget(unpack(b))
        assert(second.targetState == Enum.PingSetTargetState.Ok and not second.hasUITarget)
        assert(second.allowRadialWheel)
    "#,
    )
    .unwrap();
}

#[test]
fn lane22_immediate_world_ping_selects_at_cursor() {
    let env = ping_ui();
    let height = env.state().borrow().screen_height;
    env.state().borrow_mut().mouse_position = Some((850.0, height - 650.0));
    supply_ping_kit(&env, 5, "Assist");
    env.exec(
        r#"
        Manager:SendContextualWorldPing(850, 650)
        assert(#PingErrors == 1 and PingErrors[1] == PING_FAILED_GENERIC)
        A_Admin.SetPingWorldHit(950, 650, UnitGUID('player'))
        "#,
    )
    .unwrap();
    let height = env.state().borrow().screen_height;
    env.state().borrow_mut().mouse_position = Some((950.0, height - 650.0));
    env.exec("Manager:SendContextualWorldPing(950, 650); assert(#PingErrors == 1); assert(Manager.pingSpotPool:GetNumActive() == 1)").unwrap();
}

#[test]
fn lane22_stabled_pet_diet_tooltip_uses_two_food_lists() {
    let env = startup();
    env.exec(STABLE_DIET).unwrap();
    for (slot, family) in [(2, "Cat"), (3, "Turtle")] {
        env.state()
            .borrow_mut()
            .stable_reads
            .pets
            .insert(slot, diet_pet(family, slot));
    }
    env.exec(STABLE_DIET_ROWS).unwrap();
}

fn diet_pet(family: &str, slot: u32) -> wow_ui_sim::c_api::c_stable_info::forever::PetInfo {
    wow_ui_sim::c_api::c_stable_info::forever::PetInfo {
        native_record_id: slot,
        native_flags: 2,
        icon: 132203,
        name: family.into(),
        level: 42,
        family_name: family.into(),
        specialization: String::new(),
        pet_type: "Beast".into(),
        pet_abilities: vec![],
        spec_abilities: vec![],
        display_id: 1166,
        is_favorite: false,
        is_exotic: false,
        ui_model_scene_id: 718,
        pet_number: slot,
        creature_id: 299,
        spec_id: 1,
        loyalty_level: 6,
        loyalty_name: "Best Friend".into(),
        happiness_level: 3,
        experience: 0,
        experience_needed: 0,
    }
}

const STABLE_DIET: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_FrameXML'))
    DietIndicator = CreateFrame('Frame', nil, UIParent)
    Mixin(DietIndicator, PetHappinessIndicatorMixin)
    DietIndicator.tooltipData = { happiness = 3 }
    DietIndicator.stabledPetID = 2
    DietIndicator:OnEnter()
    assert(GameTooltipTextLeft2:GetText() == PET_DIET_TEMPLATE:format(NONE))
"#;

const STABLE_DIET_ROWS: &str = r#"
    -- Native order unknown; simulator uses food ID order from retained data.
    local expected = {[2] = {'Meat','Fish'}, [3] = {'Fish','Fungus','Fruit','Raw Fish'}}
    for slot, foods in pairs(expected) do
        GameTooltip:Hide()
        DietIndicator.stabledPetID = slot
        DietIndicator:OnEnter()
        assert(GameTooltipTextLeft2:GetText() == PET_DIET_TEMPLATE:format(table.concat(foods, PET_FOOD_DELIMIT)))
    end
"#;

#[test]
fn lane22_nearest_enemy_player_slash_ignores_creatures_and_cycles_players() {
    let env = startup();
    env.exec("A_Admin.SetEnemyPool({name='Creature'}, {name='Red Player'}, {name='Blue Player'})")
        .unwrap();
    for unit in env.state().borrow_mut().enemy_pool.iter_mut().skip(1) {
        unit.is_player = true;
    }
    env.exec(NEAREST_ENEMY_PLAYER).unwrap();
}

const NEAREST_ENEMY_PLAYER: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_ChatFrameBase'))
    ClearTarget()
    for _, name in ipairs({'Red Player', 'Blue Player', 'Red Player'}) do
        ChatFrame1EditBox:SetText(SLASH_TARGET_NEAREST_ENEMY_PLAYER1)
        ChatEdit_SendText(ChatFrame1EditBox, false)
        assert(UnitName('target') == name, tostring(UnitName('target')))
    end
"#;

#[test]
fn lane22_unit_popup_requests_invite_only_for_grouped_remote_player() {
    startup()
        .exec(
            r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_UnitPopup'))
        A_Admin.SetTarget('Liora', 60, 1, false)
        local context = {unit='target'}
        assert(UnitPopupInviteButtonMixin:CanShow(context))
        assert(not UnitPopupRequestInviteButtonMixin:CanShow(context))
        A_Admin.SetUnitGroupMembershipObservation(UnitGUID('target'), LE_PARTY_CATEGORY_HOME, true)
        assert(not UnitPopupInviteButtonMixin:CanShow(context))
        assert(UnitPopupRequestInviteButtonMixin:CanShow(context))
    "#,
        )
        .unwrap();
}

fn original_camelot_binding(name: &str) -> String {
    use wow_ui_sim::xml::{XmlElement, parse_xml_file};
    let path = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path()
        .unwrap()
        .join("Blizzard_FrameXML/Bindings_Camelot.xml");
    parse_xml_file(&path)
        .unwrap()
        .elements
        .into_iter()
        .find_map(|element| match element {
            XmlElement::Binding(binding) if binding.name.as_deref() == Some(name) => binding.body,
            _ => None,
        })
        .unwrap()
}

#[test]
fn lane23_self_highlight_binding_reports_each_state() {
    let env = startup();
    let body = original_camelot_binding("TOGGLESELFHIGHLIGHT");
    for expected in ["SELF_HIGHLIGHT_OFF", "SELF_HIGHLIGHT_ON"] {
        env.exec("UIErrorsFrame:Clear()").unwrap();
        env.exec(&body).unwrap();
        let text: String = env.eval(&format!("return {expected}")).unwrap();
        assert_eq!(crate::common::message_texts(&env, "UIErrorsFrame"), [text]);
    }
}

#[test]
fn lane23_ghost_button_ports_to_supplied_destination() {
    let env = startup();
    env.state().borrow_mut().player.can_port_graveyard = true;
    env.state().borrow_mut().death_release.is_ghost = true;
    env.exec("assert(GhostFrame and GhostFrame:GetScript('OnClick'))")
        .unwrap();
    for world in [(123.0, 456.0), (789.0, 321.0)] {
        let destination = wow_ui_sim::c_api::c_map::PlayerWorldPosition {
            ui_map: 12,
            continent: 0,
            world,
        };
        env.state().borrow_mut().death_release.port_destination = Some(destination);
        env.exec("SetGhostFrameShown(true); GhostFrame:GetScript('OnClick')(GhostFrame)")
            .unwrap();
        assert_eq!(env.state().borrow().player_world_position.world, world);
    }
}

#[test]
fn lane23_url_confirmation_selects_index_and_map() {
    let env = startup();
    let rows = [
        (41, Some(12), "https://example.invalid/one"),
        (41, Some(13), "https://example.invalid/two"),
    ];
    for (index, param, url) in rows {
        env.state()
            .borrow_mut()
            .indexed_urls
            .insert((index, param), url.to_owned());
    }
    for (index, param, url) in rows {
        env.exec(&format!(
            "StaticPopupDialogs.CONFIRM_LAUNCH_URL.OnAccept(nil, {{index={index}, mapID={}}})",
            param.unwrap()
        ))
        .unwrap();
        assert_eq!(env.state().borrow().last_launched_url.as_deref(), Some(url));
    }
}

#[test]
fn lane23_raf_summon_menu_uses_relationships() {
    startup()
        .exec(
            r#"
        A_Admin.SetTarget('Liora', 60, 1, false)
        local context = {unit='target'}
        local guid = UnitGUID('target')
        A_Admin.SetRAFLinkedGUID(guid, false)
        assert(not UnitPopupRafSummonButtonMixin:CanShow(context))
        A_Admin.SetRAFLinkedGUID(guid, true)
        assert(UnitPopupRafSummonButtonMixin:CanShow(context))
    "#,
        )
        .unwrap();
}

#[test]
fn lane23_pet_duel_menu_uses_pair_eligibility() {
    let env = startup();
    env.exec("A_Admin.SetTarget('Liora', 60, 1, false)")
        .unwrap();
    let player: String = env.eval("return UnitGUID('player')").unwrap();
    let target: String = env.eval("return UnitGUID('target')").unwrap();
    env.exec("assert(not UnitPopupPetBattleDuelButtonMixin:CanShow({unit='target'}))")
        .unwrap();
    env.state()
        .borrow_mut()
        .pet_battles
        .runtime
        .duel_eligible_pairs
        .insert((player, target));
    env.exec("assert(UnitPopupPetBattleDuelButtonMixin:CanShow({unit='target'}))")
        .unwrap();
}

#[test]
fn lane23_report_frame_submits_distinct_targets() {
    let env = startup();
    env.exec(
        r#"
        for _, guid in ipairs({'Player-1-00000031', 'Player-1-00000042'}) do
            ReportFrame.reportInfo = ReportInfo:CreateReportInfoFromType(Enum.ReportType.Friend)
            ReportFrame.reportPlayerLocation = PlayerLocation:CreateFromGUID(guid)
            ReportFrame.selectedMajorType = Enum.ReportMajorCategory.InappropriateName
            ReportFrame.minorCategoryFlags:ClearAll()
            ReportFrame.Comment.EditBox:SetText('Report probe '..guid)
            ReportFrame:SendReport()
        end
    "#,
    )
    .unwrap();
    let sim = env.state().borrow();
    let reports = &sim.submitted_reports;
    assert_eq!(reports.len(), 2);
    assert_eq!(reports[0].target_guid.as_deref(), Some("Player-1-00000031"));
    assert_eq!(reports[1].target_guid.as_deref(), Some("Player-1-00000042"));
}

#[test]
fn lane23_interact_binding_targets_eligible_units() {
    let env = startup();
    let binding = original_camelot_binding("INTERACTTARGET");
    for name in ["Liora", "Maren"] {
        env.exec(&format!("A_Admin.SetTarget('{name}', 60, 1, false)"))
            .unwrap();
        let guid = {
            let mut sim = env.state().borrow_mut();
            let target = sim.current_target.as_mut().unwrap();
            target.interaction.interactable = true;
            target.interaction.in_range = true;
            target.guid.clone()
        };
        env.exec(&binding).unwrap();
        assert_eq!(
            env.state().borrow().last_interacted_guid.as_deref(),
            Some(guid.as_str())
        );
    }
}

#[test]
fn lane23_interact_icon_uses_supplied_cursor_art() {
    let env = startup();
    env.exec(
        r#"
        TargetUnit('enemy1')
        local f = CreateFrame('Frame')
        icon = f:CreateTexture()
        expectedIcon = f:CreateTexture()
        bar = { PageUnit = { actionBars = { topBar = { Right = {
            ActionButton1 = { SpecialActionIcon = icon }
        } } } } }
        Mixin(bar, GamepadMainActionBarFrameMixin)
    "#,
    )
    .unwrap();
    for texture in [
        r"Interface\Cursor\Interact",
        r"Interface\Cursor\UnableLootAll",
    ] {
        let mut sim = env.state().borrow_mut();
        let target = sim.current_target.as_mut().unwrap();
        target.interaction.interactable = true;
        target.interaction.in_range = true;
        let guid = target.guid.clone();
        sim.unit_cursor_art.insert(guid, texture.to_owned());
        drop(sim);
        env.exec(&format!("expectedIcon:SetTexture([[{texture}]]); bar:UpdateInteractIcons(); assert(icon:GetTexture() == expectedIcon:GetTexture())")).unwrap();
    }
}

#[test]
fn lane23_censored_chat_report_selects_sender_guid_and_name() {
    startup()
        .exec(
            r#"
        for i, name in ipairs({'Lyria-TestRealm', 'Maren-TestRealm'}) do
            local id = 91000 + i
            local guid = 'Player-1-0000000' .. i
            A_Admin.SetRetainedChatLineSender(id, guid, name)
            local link = LinkUtil.FormatLink(LinkTypes.ReportCensoredMessage, 'Report chat', id)
            local linkData, display = LinkUtil.SplitLink(link)
            LinkUtil.ProcessLink(linkData, display, {})
            local report = assert(ReportFrame:GetAttribute('initiate_report'))
            assert(report.reportInfo.reportedChatInline)
            assert(report.reportInfo.reportTarget == guid)
            assert(report.playerName == name)
        end
    "#,
        )
        .unwrap();
}

#[test]
fn lane23_pvp_report_submits_two_afk_requests() {
    let env = startup();
    env.exec(
        r#"
        for _, name in ipairs({'Liora', 'Maren'}) do
            ReportFrame.reportInfo = ReportInfo:CreateReportInfoFromType(Enum.ReportType.PvP)
            ReportFrame.playerName = name
            ReportFrame:SendReport()
        end
    "#,
    )
    .unwrap();
    assert_eq!(env.state().borrow().afk_report_requests, ["Liora", "Maren"]);
}
