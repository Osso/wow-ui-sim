#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[cfg(feature = "client-retail")]
use wow_ui_sim::c_api::c_pvp::catalog::HonorRewardInfo;
use wow_ui_sim::lua_api::WowLuaEnv;
#[cfg(feature = "client-retail")]
use wow_ui_sim::lua_api::state::MythicPlusRun;

#[cfg(feature = "client-retail")]
#[test]
fn pet_journal_rows_display_exact_catalog_pet_icons() {
    with_game(false, |env| {
        env.exec(
            r#"
        ToggleCollectionsJournal(2)
        local function check(speciesID, expectedName, icon)
            local row = PetJournal.ScrollBox:FindFrameByPredicate(function(frame, data)
                return frame:IsVisible() and data and data.speciesID == speciesID
            end)
            assert(row and row.name:GetText() == expectedName)
            assert(row.icon:GetTexture() == icon, tostring(row.icon:GetTexture()))
        end
        check(1266, 'Xu-Fu, Cub of Xuen', 877410)
        check(1387, 'Iron Starlette', 892829)
        check(3247, 'Pocopoc', 4327611)
    "#,
        )
        .unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn pet_journal_card_displays_catalog_ability_icons_and_levels() {
    with_game(false, |env| {
        env.exec(PET_ABILITY_CARDS).unwrap();
    });
}

#[cfg(feature = "client-retail")]
const PET_ABILITY_CARDS: &str = r#"
    ToggleCollectionsJournal(2)
    local function check(speciesID, ids, icons)
        local index
        for i=1,C_PetJournal.GetNumPets() do
            local _, species = C_PetJournal.GetPetInfoByIndex(i)
            if species == speciesID then index = i; break end
        end
        assert(index)
        PetJournal_ShowPetCard(index)
        local levels = {1,2,4,10,15,20}
        for i=1,6 do
            local spell = PetJournalPetCard['spell'..i]
            assert(spell:IsShown() and spell.abilityID == ids[i])
            assert(spell.icon:GetTexture() == icons[i])
            assert(tonumber(spell.LevelRequirement:GetText()) == levels[i])
        end
        local suppliedIDs, suppliedLevels = {0,0,0,0,0,0,99}, {}
        C_PetJournal.GetPetAbilityList(speciesID, suppliedIDs, suppliedLevels)
        assert(#suppliedIDs == 6 and #suppliedLevels == 6)
        for i=1,6 do assert(suppliedIDs[i] == ids[i] and suppliedLevels[i] == levels[i]) end
    end
    check(39, {384,389,459,202,392,278}, {133832,132997,132996,451161,134518,132281})
    check(1387, {459,566,208,390,640,282}, {132996,133836,135769,252187,136182,133035})
"#;

#[cfg(feature = "client-retail")]
#[test]
fn delve_picker_background_uses_supplied_texture_kit() {
    with_game(true, |env| {
        env.exec("A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.TieredEntrance)").unwrap();
        env.exec(DELVE_BACKGROUND_CHECK).unwrap();
        env.exec("CheckDelveBackground(1114, 5698, 'delve-entrance-background-fungal-folly')")
            .unwrap();
        supply_alternate_delve_background(env);
        env.exec("DelvesDifficultyPickerFrame:UpdateWidgets(); CheckDelveBackground(1319, 6053, 'delve-entrance-background-mycomancer-cavern')").unwrap();
    });
}

#[cfg(feature = "client-retail")]
fn supply_alternate_delve_background(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::ui_widget_manager::WidgetId;
    let mut state = env.state().borrow_mut();
    state.delve_entrance_background_widget_set_id = 1319;
    let inputs = &mut state.ui_widget_inputs;
    let mut record = inputs.texture_and_text[&WidgetId::from_number(5698.0)].clone();
    record.frame_texture_kit = "delve-entrance-background-mycomancer-cavern".into();
    inputs
        .texture_and_text
        .insert(WidgetId::from_number(6053.0), record);
    let mut set = inputs.sets[&WidgetId::from_number(1114.0)].clone();
    set.widgets[0].widget_id = 6053.0;
    inputs.sets.insert(WidgetId::from_number(1319.0), set);
}

#[cfg(feature = "client-retail")]
const DELVE_BACKGROUND_CHECK: &str = r#"
    function CheckDelveBackground(setID, id, atlas)
        local picker = DelvesDifficultyPickerFrame
        assert(picker:IsVisible())
        local container = picker.DelveBackgroundWidgetContainer
        assert(container.widgetSetID == setID)
        local frame = container.widgetFrames[id]
        assert(frame and frame:IsVisible() and frame.Background:IsVisible())
        assert(frame.Background:GetAtlas() == atlas, tostring(frame.Background:GetAtlas()))
        local x, y, width, height = frame.Background:GetScaledRect()
        local px, py, pw, ph = picker:GetScaledRect()
        assert(width == pw and height == ph and width == 584 and height == 384)
        assert(math.abs(x-px) < 0.01 and math.abs(y-py) < 0.01, string.format('background origin (%s,%s) versus picker (%s,%s)',x,y,px,py))
    end
"#;

/// Run `body` on a fresh copy of the game UI, with or without the shipped scenario.
fn with_game(shipped: bool, body: impl FnOnce(&WowLuaEnv)) {
    let shape = if shipped {
        "ui_fix_7_panels::shipped"
    } else {
        "ui_fix_7_panels::default"
    };
    crate::common::grouped_fixture::with_env(shape, || game_with_scenario(shipped), body);
}

fn game_with_scenario(shipped: bool) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    if shipped {
        env.state().borrow_mut().populate_shipped_scenario();
    }
    env.set_screen_size(1600.0, 1200.0);
    env.state().borrow_mut().addon_base_paths = vec![crate::common::blizzard_ui_dir()];
    crate::common::supply_empty_forever_spellbook_outfits(&env);
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.state().borrow_mut().lua_errors.clear();
    env
}

fn assert_clean(env: &WowLuaEnv) {
    let sim = env.state().borrow();
    assert!(sim.lua_errors.is_empty(), "{:?}", sim.lua_errors);
}

// Forever GroupFinder and PVPUI TOCs exclude camelot.
#[cfg(feature = "client-retail")]
const HONOR_PANEL: &str = r#"
    PVEFrame_ShowFrame('PVPUIFrame')
    assert(PVPUIFrame:IsVisible())
    local panel = PVPQueueFrame.HonorInset.CasualPanel.HonorLevelDisplay
    assert(panel:IsVisible())
    assert(panel.NextRewardLevel.LevelLabel:GetText() == '20')
    A_Admin.SetHonorLevel(20)
    panel:Update()
    assert(panel.NextRewardLevel.LevelLabel:GetText() == '40')
"#;

#[cfg(feature = "client-retail")]
#[test]
fn honor_panel_displays_successive_catalog_milestones() {
    with_game(false, |env| {
        env.exec("A_Admin.SetHonorLevel(10)").unwrap();
        for level in [20, 40] {
            env.state().borrow_mut().pvp_catalog.honor_rewards.insert(
                level,
                HonorRewardInfo {
                    honor_level_name: format!("Honor {level}"),
                    badge_file_data_id: 134400,
                    achievement_rewarded_id: 6,
                },
            );
        }
        env.exec(HONOR_PANEL).unwrap();
        assert_clean(env);
    });
}

#[cfg(feature = "client-retail")]
fn supply_run(env: &WowLuaEnv, score: f64) {
    let mut sim = env.state().borrow_mut();
    let season = sim.mythic_plus.current_season;
    sim.mythic_plus.run_history = vec![MythicPlusRun {
        map_challenge_mode_id: 399,
        level: 8,
        completed: true,
        season,
        run_score: score,
        this_week: true,
        duration_sec: 1490,
        #[cfg(feature = "retail-12-0-7")]
        completion_date: None,
    }];
}

#[cfg(feature = "client-retail")]
fn assert_mythic_score(env: &WowLuaEnv, score: i32) {
    env.exec(&format!(
        r#"
        PVEFrame_ShowFrame('ChallengesFrame')
        assert(ChallengesFrame:IsVisible())
        local label = ChallengesFrame.WeeklyInfo.Child.DungeonScoreInfo.Score
        assert(tonumber(label:GetText()) == {score}, label:GetText())
        PVEFrame:Hide()
    "#
    ))
    .unwrap();
    assert_clean(env);
}

#[cfg(feature = "client-retail")]
#[test]
fn mythic_panel_displays_season_score_from_run_history() {
    with_game(false, |env| {
        env.exec("A_Admin.SetPlayerLevel(GetMaxLevelForPlayerExpansion())")
            .unwrap();
        supply_run(env, 180.0);
        assert_mythic_score(env, 180);
        supply_run(env, 220.0);
        assert_mythic_score(env, 220);
    });
}

const VAULT_PANEL: &str = r#"
    A_Admin.ClearVault()
    A_Admin.SetVaultSeason([[{"tiers":[{"id":101,"difficultyId":2,"levels":[]},{"id":102,"difficultyId":23,"levels":[]}]}]])
    local kind = Enum.WeeklyRewardChestThresholdType.Activities
    A_Admin.SetVaultActivity(kind, 1, 1, 1, 0, 101, 10)
    A_Admin.SetVaultActivity(kind, 2, 4, 4, 8, 102, 11)
    A_Admin.SetVaultActivity(kind, 3, 8, 4, 0, 102, 12)
    WeeklyRewards_ShowUI()
    assert(WeeklyRewardsFrame:IsVisible())
    local first = WeeklyRewardsFrame:GetActivityFrame(kind, 1)
    local second = WeeklyRewardsFrame:GetActivityFrame(kind, 2)
    assert(first:IsVisible() and second:IsVisible())
    assert(first.Progress:GetText() == WEEKLY_REWARDS_HEROIC)
    assert(second.Progress:GetText() == WEEKLY_REWARDS_MYTHIC:format(8))
    local third = WeeklyRewardsFrame:GetActivityFrame(kind, 3)
    assert(third:IsVisible() and third.Progress:GetText() == GENERIC_FRACTION_STRING:format(4, 8))
"#;

#[test]
fn vault_panel_displays_heroic_and_mythic_tier_labels() {
    with_game(false, |env| {
        env.exec(VAULT_PANEL).unwrap();
        assert_clean(env);
    });
}

const WARDROBE_FILTER: &str = r#"
    A_Admin.SetTransmogSetCatalog({
        {setID=9901, name='Collected set', collected=true, validForCharacter=true},
        {setID=9902, name='Uncollected set', collected=false, validForCharacter=true},
    })
    ToggleCollectionsJournal(5)
    WardrobeCollectionFrame.SetsTab:Click()
    local filter = WardrobeCollectionFrame.FilterButton
    assert(filter:IsVisible() and not filter.ResetButton:IsShown())
    local list = WardrobeCollectionFrame.SetsCollectionFrame.ListContainer
    assert(list:IsVisible() and list.ScrollBox:GetDataProvider():GetSize() == 2)
    C_TransmogSets.SetBaseSetsFilter(LE_TRANSMOG_SET_FILTER_COLLECTED, false)
    filter:ValidateResetState()
    assert(filter.ResetButton:IsVisible())
    assert(list.ScrollBox:GetDataProvider():GetSize() == 1)
    assert(list.ScrollBox:GetDataProvider():FindElementDataByPredicate(function(row) return row.setID == 9902 end))
    filter.ResetButton:Click()
    assert(not filter.ResetButton:IsShown())
    assert(list.ScrollBox:GetDataProvider():GetSize() == 2)
    assert(C_TransmogSets.GetBaseSetsFilter(LE_TRANSMOG_SET_FILTER_COLLECTED))
"#;

#[test]
fn wardrobe_sets_filter_reset_button_tracks_filter_changes() {
    with_game(false, |env| {
        env.exec(WARDROBE_FILTER).unwrap();
        assert_clean(env);
    });
}

const QUEST_PORTRAIT: &str = r#"
    A_Admin.SetQuestLogEntry(990001, 'First portrait quest', false)
    ToggleQuestLog()
    QuestMapFrame_ShowQuestDetails(990001)
    assert(QuestMapFrame.DetailsFrame:IsVisible())
    assert(not QuestModelScene:IsShown())
    A_Admin.SetQuestPortraitGiver(990001, 50523, 'First greeting', 'First giver', 0, PORTRAIT_SCENE)
    QuestMapFrame_ShowQuestDetails(990001)
    assert(QuestModelScene:IsVisible())
    assert(QuestNPCModelNameText:GetText() == 'First giver')
    assert(QuestNPCModelText:GetText() == 'First greeting')
    A_Admin.SetQuestPortraitGiver(990001, -1, 'Second greeting', 'Second giver', 0, 596)
    QuestMapFrame_ShowQuestDetails(990001)
    assert(QuestNPCModelNameText:GetText() == 'Second giver')
    assert(QuestNPCModelText:GetText() == 'Second greeting')
    QuestMapFrame_ReturnFromQuestDetails()
    assert(not QuestMapFrame.DetailsFrame:IsShown())
"#;

#[test]
fn quest_details_display_supplied_portrait_name() {
    with_game(false, |env| {
        // The Forever table lacks the stock scene 309 (clean-room answer 487), so the offer gives one.
        if cfg!(feature = "client-wowforever") {
            env.exec("PORTRAIT_SCENE = 989").unwrap();
        }
        env.exec(QUEST_PORTRAIT).unwrap();
        assert_clean(env);
    });
}

// Forever selects Camelot spellbook; its default page has three known spells
// and no next page, not the Retail page-2 unlearned spell consumer.
#[cfg(feature = "client-retail")]
const SPELLBOOK_LEVEL: &str = r#"
    PlayerSpellsUtil.ToggleSpellBookFrame()
    local book = PlayerSpellsFrame.SpellBookFrame
    local pc = book.PagedSpellsFrame.PagingControls
    assert(pc.NextPageButton:IsEnabled())
    pc.NextPageButton:Click()
    local items = {}
    for _, item in book.PagedSpellsFrame:EnumerateFrames() do
        if item:IsVisible() and item.HasValidData and item:HasValidData() and item.isUnlearned then
            items[#items+1] = item
            if #items == 2 then break end
        end
    end
    assert(#items == 2, 'page 2 must have two unlearned spells')
    assert(items[1].spellBookItemInfo.spellID ~= items[2].spellBookItemInfo.spellID)
    for i, target in ipairs(items) do
        local level = UnitLevel('player') + i
        A_Admin.SetSpellLearnLevel(target.spellBookItemInfo.spellID, level)
        target:UpdateVisuals()
        assert(target.RequiredLevel:IsVisible())
        assert(target.RequiredLevel:GetText() == SPELLBOOK_AVAILABLE_AT:format(level))
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn second_spellbook_page_displays_distinct_learn_levels() {
    with_game(false, |env| {
        env.exec(SPELLBOOK_LEVEL).unwrap();
        assert_clean(env);
    });
}

// DelvesDifficultyPicker.toc allows only standard, not camelot/mainline Forever.
#[cfg(feature = "client-retail")]
fn assert_delve_tier(env: &WowLuaEnv, tier: i32, tree: u32, system: u32) {
    env.exec(&format!(r#"
        A_Admin.SetTieredEntranceAffixTree({tree})
        assert(C_Traits.GetSystemIDByTreeID({tree}) == {system})
        SetCVarTableValue("lastSelectedTieredEntranceTier", C_DelvesUI.GetTieredEntrancePDEID(), {tier})
        A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.TieredEntrance)
        local frame = DelvesDifficultyPickerFrame
        assert(frame:IsVisible() and frame.ChallengesContainerFrame:IsVisible())
        assert(frame.DelveRewardsContainerFrame:IsVisible())
        local rewards = frame.DelveRewardsContainerFrame.ScrollBox:GetDataProvider()
        assert(rewards:GetSize() == 2)
        local found = false
        for _, reward in rewards:Enumerate() do
            if reward.id == 228361 then
                assert(reward.quality == Enum.ItemQuality.Epic)
                assert(reward.name == "Seasoned Adventurer's Cache")
                found = true
            end
        end
        assert(found)
        assert(frame:GetSelectedTierInfo().tier == {tier})
        assert(frame.Dropdown.Text:GetText():find('Tier {tier}', 1, true))
        local width = frame.Dropdown.Text
        local short = width:GetUnboundedStringWidthForText(7)
        local long = width:GetUnboundedStringWidthForText(123456789)
        assert(short == width:GetUnboundedStringWidthForText('7'))
        assert(long == width:GetUnboundedStringWidthForText('123456789') and long > short)
        HideUIPanel(frame)
    "#)).unwrap();
    assert_clean(env);
}

#[cfg(feature = "client-retail")]
#[test]
fn delve_entrance_picker_coerces_numeric_dropdown_width() {
    with_game(false, |env| {
        // Test entrance selection before starting a delve. An active delve takes
        // precedence over the picker CVar in CheckForActiveDelveAndUpdate.
        assert_delve_tier(env, 2, 1262, 61);
        assert_delve_tier(env, 4, 1141, 30);
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn shipped_vault_displays_distinct_raid_thresholds() {
    with_game(true, |env| {
        env.exec(
            r#"
        WeeklyRewards_ShowUI()
        local kind = Enum.WeeklyRewardChestThresholdType.Raid
        for index, threshold in ipairs({2, 4, 6}) do
            local cell = WeeklyRewardsFrame:GetActivityFrame(kind, index)
            assert(cell:IsVisible())
            local text = cell.Threshold:GetText()
            assert(text:find('Defeat '..threshold..' Midnight Season 2', 1, true), text)
        end
    "#,
        )
        .unwrap();
        assert_clean(env);
    });
}

#[cfg(feature = "client-retail")]
const WARDROBE_DETAILS: &str = r#"
    local sets = WardrobeCollectionFrame.SetsCollectionFrame
    sets:SelectSet(3747)
    local head, shoulders
    for frame in sets.DetailsFrame.itemFramesPool:EnumerateActive() do
        if frame.sourceID == 194503 then head = frame end
        if frame.sourceID == 194501 then shoulders = frame end
    end
    assert(head and shoulders and head:IsVisible() and shoulders:IsVisible())
    assert(head.Favorite.Icon:IsShown() and not shoulders.Favorite.Icon:IsShown())
    assert(head.New:IsShown() and not shoulders.New:IsShown())
    assert(head.Icon:GetTexture() == 5567638 and shoulders.Icon:GetTexture() == 5567640)
    assert(sets.DetailsFrame.VariantSetsDropdown:IsShown())
    assert(sets.DetailsFrame.Label:GetText() == 'Normal')
    sets:SelectSet(3745)
    assert(sets.DetailsFrame.Label:GetText() == 'Heroic')
"#;

#[cfg(feature = "client-retail")]
#[test]
fn shipped_wardrobe_displays_collected_and_uncollected_sets() {
    with_game(true, |env| {
        env.exec(r#"A_Admin.SetCollectionObservation('{"favoriteAppearanceIds":[92027]}'); A_Admin.AddTransmogAppearance(194811,1,212427)"#).unwrap();
        env.exec(
            r#"
        ToggleCollectionsJournal(5)
        WardrobeCollectionFrame.SetsTab:Click()
        local list = WardrobeCollectionFrame.SetsCollectionFrame.ListContainer
        local function hasSet(id, name)
            return list.ScrollBox:GetDataProvider():FindElementDataByPredicate(
                function(row) return row.setID == id and row.name == name end)
        end
        assert(list:IsVisible() and list.ScrollBox:GetDataProvider():GetSize() == 2)
        assert(hasSet(3747, "Entombed Seraph's Radiance"))
        assert(hasSet(5446, "Luminant Verdict's Vestments"))
    "#,
        )
        .unwrap();
        env.exec(WARDROBE_DETAILS).unwrap();
        env.exec(r#"
        C_TransmogSets.SetBaseSetsFilter(LE_TRANSMOG_SET_FILTER_COLLECTED, false)
        local list = WardrobeCollectionFrame.SetsCollectionFrame.ListContainer
        local provider = list.ScrollBox:GetDataProvider()
        assert(provider:GetSize() == 1)
        assert(provider:FindElementDataByPredicate(function(row) return row.setID == 5446 and row.name == "Luminant Verdict's Vestments" end))
    "#).unwrap();
        assert_clean(env);
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn shipped_mythic_panel_displays_season_best_map_levels_and_icons() {
    with_game(true, |env| {
        env.exec(
            r#"
        PVEFrame_ShowFrame('ChallengesFrame')
        assert(ChallengesFrame:IsVisible())
        local icons = {}
        for _, icon in ipairs(ChallengesFrame.DungeonIcons) do icons[icon.mapID] = icon end
        assert(#ChallengesFrame.DungeonIcons == 8)
        local first, second, unrun = icons[399], icons[250], icons[585]
        assert(first.Icon:GetTexture() == 4746639 and first.HighestLevel:GetText() == '8')
        assert(second.Icon:GetTexture() == 2178734 and second.HighestLevel:GetText() == '6')
        assert(unrun.Icon:GetTexture() == 7479112 and not unrun.HighestLevel:IsShown())
        assert(ChallengesFrame.DungeonIcons[1].mapID == 399)
        first:OnEnter()
        assert(GameTooltip:GetLeftLine(1):GetText() == 'Ruby Life Pools')
        assert(GameTooltipTextLeft2:GetText():find('220', 1, true))
        GameTooltip:Hide()
        second:OnEnter()
        assert(GameTooltip:GetLeftLine(1):GetText() == 'Temple of Sethraliss')
        assert(GameTooltipTextLeft2:GetText():find('184', 1, true))
    "#,
        )
        .unwrap();
        assert_clean(env);
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn shipped_honor_panel_displays_actual_successive_rewards() {
    with_game(true, |env| {
        env.exec(
            r#"
        PVEFrame_ShowFrame('PVPUIFrame')
        local panel = PVPQueueFrame.HonorInset.CasualPanel.HonorLevelDisplay
        assert(panel:IsVisible())
        assert(panel.NextRewardLevel.LevelLabel:GetText() == '5')
        assert(panel.NextRewardLevel.RewardIcon:GetTexture() == 1455891)
        A_Admin.SetHonorLevel(5)
        panel:Update()
        assert(panel.NextRewardLevel.LevelLabel:GetText() == '10')
        assert(panel.NextRewardLevel.RewardIcon:GetTexture() == 1455892)
        A_Admin.SetHonorLevel(500)
        panel:Update()
        assert(panel.NextRewardLevel.LevelLabel:GetText() == '')
    "#,
        )
        .unwrap();
        assert_clean(env);
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn delve_entrance_uses_the_declared_title_region() {
    with_game(false, |env| {
        env.exec(r#"
        A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.TieredEntrance)
        local frame = DelvesDifficultyPickerFrame
        assert(frame:IsVisible())
        assert(frame.Title:GetText() == C_DelvesUI.GetDelveEntranceHeaderString())
        for _, title in ipairs({frame.Title:GetText(), 'The Seasoned Adventurer Entrance'}) do
            frame.Title:SetText(title)
            assert(frame.Title:GetWidth() == 270, 'wrong title region width')
            assert(frame.Title:GetRight() < frame.Description:GetLeft())
            assert(frame.Dropdown:GetTop() < frame.Title:GetBottom())
        end
    "#).unwrap();
        assert_clean(env);
    });
}
