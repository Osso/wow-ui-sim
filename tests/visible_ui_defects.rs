#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-retail")]
pub(crate) fn retail_visible_ui_env(shipped: bool) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    if shipped {
        env.state().borrow_mut().populate_shipped_scenario();
    }
    env.set_screen_size(1600.0, 1200.0);
    env.state().borrow_mut().addon_base_paths = vec![crate::common::blizzard_ui_dir()];
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env
}

fn supply_friends(env: &WowLuaEnv) {
    let project: i32 = env.eval("return WOW_PROJECT_ID").unwrap();
    let mut sim = env.state().borrow_mut();
    let online = &mut sim.bnet_friends[0];
    online.account_name = "OnlineProbe".into();
    online.battle_tag = "OnlineProbe#1234".into();
    online.game_accounts[0].wow_project_id = project;
    online.game_accounts[0].area_name = "Ironforge".into();
    online.game_accounts[0].rich_presence = "Ironforge".into();
    let offline = &mut sim.bnet_friends[1];
    offline.account_name = "OfflineProbe".into();
    offline.battle_tag = "OfflineProbe#5678".into();
    offline.game_accounts.clear();
    offline.last_online_time = 0;
}

#[test]
fn friends_rows_show_online_and_offline_accounts() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    supply_friends(&env);
    env.exec(r#"
        A_Admin.SetPlayerBattleNetInfo('LocalProbe#1234',42,nil,nil,nil,nil,nil,true,true)
        A_Admin.FireEvent('BN_CONNECTED')
        A_Admin.FireEvent('FRIENDLIST_UPDATE')
        ToggleFriendsFrame()
        for _, allowed in ipairs({false,true}) do
            A_Admin.SetCanFormCrossFactionParties(allowed)
            FriendsFrame_GetInviteRestriction(1)
        end
        local online, offline
        for _, button in ipairs({FriendsListFrame.ScrollBox.ScrollTarget:GetChildren()}) do
            if button.name and button:IsVisible() then
                local text = button.name:GetText() or ''
                if text:find('OnlineProbe',1,true) then online=button end
                if text:find('OfflineProbe',1,true) then offline=button end
            end
        end
        assert(online and online.info:GetText():find('Ironforge',1,true), 'online friend row and location')
        assert(offline and offline.info:GetText()==FRIENDS_LIST_OFFLINE, 'offline friend row and status')
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn pet_journal_card_displays_species_type() {
    with_blizzard_addon_startup_shape(&["Blizzard_Collections"], &[], |env, _| {
        {
            let mut sim = env.state().borrow_mut();
            sim.world.pets[0].pet_type = 9;
            sim.world.pets[2].pet_type = 7;
        }
        env.exec(r#"
            ToggleCollectionsJournal(2)
            for _, case in ipairs({{1, 'Mechanical'}, {3, 'Beast'}}) do
                local petID = C_PetJournal.GetPetInfoByIndex(case[1])
                PetJournal_SelectPet(PetJournal, petID)
                assert(PetJournalPetCard:IsVisible())
                assert(PetJournalPetCard.TypeInfo.type:GetText()==case[2], case[2]..' pet type expected')
            end
        "#).unwrap();
    });
}

#[test]
fn paper_doll_parry_uses_supplied_percentages() {
    #[cfg(feature = "client-wowforever")]
    {
        let env = crate::common::forever_game_env();
        assert_parry_rows(&env);
    }
    #[cfg(feature = "client-retail")]
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, _| {
        assert_parry_rows(env);
    });
}

fn assert_parry_rows(env: &WowLuaEnv) {
    env.exec("ToggleCharacter('PaperDollFrame')").unwrap();
    for chance in [12.0, 27.0] {
        env.state().borrow_mut().player.stats.parry_chance = chance;
        #[cfg(feature = "client-retail")]
        let display: String = env
            .eval(
                r#"
            local row = CharacterStatsPane.statsFramePool:Acquire()
            PaperDollFrame_SetParry(row, 'player')
            assert(row:IsVisible() and row.Label:GetText():find(STAT_PARRY, 1, true))
            return row.Value:GetText()
        "#,
            )
            .unwrap();
        #[cfg(feature = "client-wowforever")]
        let display = forever_parry_row(env);
        let expected = if cfg!(feature = "client-wowforever") {
            format!("{chance:.1}%")
        } else {
            format!("{chance:.0}%")
        };
        assert_eq!(display, expected);
    }
}

// Camelot's original provider calculates against a hidden pool; its visible row
// uses CharacterStatFrameScrollBoxBaseElementMixin:Init. Exercise the real label
// template and data provider independently of the virtual scrollbox allocation.
#[cfg(feature = "client-wowforever")]
fn forever_parry_row(env: &WowLuaEnv) -> String {
    env.eval(r#"
        local pane = CharacterFrame:GetStatsPane()
        pane:UpdateStats()
        local data = pane.ScrollBox:GetDataProvider():FindElementDataByPredicate(function(e) return e.name == 'PARRY' end)
        assert(data and pane:IsVisible())
        local row = CreateFrame('Frame', nil, pane, 'CharacterStatFrameScrollBoxLabelElementTemplate')
        row:SetPoint('TOP')
        row:Init(data)
        assert(row:IsVisible() and row.Label:GetText():find(STAT_PARRY, 1, true))
        local display = row.Value:GetText()
        row:Hide()
        return display
    "#).unwrap()
}

fn supply_heirloom_specializations(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::item_spell::item_spec::{ItemSpecRecord, level_band};
    let mut sim = env.state().borrow_mut();
    let band = level_band(sim.player.level);
    let warrior = sim.world.heirlooms[0].clone();
    let mut mage = sim.world.heirlooms[4].clone();
    let mut warrior = warrior;
    warrior.name = "Warrior heirloom".into();
    mage.name = "Mage heirloom".into();
    let [warrior_spec, mage_spec] = if cfg!(feature = "client-wowforever") { [1491, 1482] } else { [71, 62] };
    for (id, spec) in [(warrior.item_id, warrior_spec), (mage.item_id, mage_spec)] {
        sim.item_spec_records.insert(
            (id, band),
            ItemSpecRecord {
                no_traits_and_specializations: false,
                no_stat_traits: false,
                reject_unmatched: true,
                item_flag_27: false,
                specialization_ids: vec![spec],
            },
        );
    }
    sim.world.heirlooms = vec![warrior, mage];
}

#[test]
fn heirloom_class_filter_selects_visible_items() {
    with_blizzard_addon_startup_shape(&["Blizzard_Collections"], &[], |env, _| {
        supply_heirloom_specializations(env);
        env.exec(
            r#"
            ToggleCollectionsJournal(COLLECTIONS_JOURNAL_TAB_INDEX_HEIRLOOMS)
            for _, case in ipairs({{1, 'Warrior heirloom'}, {8, 'Mage heirloom'}}) do
                HeirloomsJournal:SetClassAndSpecFilters(case[1], 0)
                local names = {}
                for _, row in ipairs(HeirloomsJournal.heirloomEntryFrames) do
                    if row:IsVisible() then names[#names+1] = row.name:GetText() end
                end
                assert(#names==1 and names[1]==case[2], 'wrong visible heirloom class rows')
            end
        "#,
        )
        .unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn heirloom_default_catalog_filters_real_weapon_and_armor_rows() {
    with_blizzard_addon_startup_shape(&["Blizzard_Collections"], &[], |env, _| {
        env.exec(r#"
            ToggleCollectionsJournal(COLLECTIONS_JOURNAL_TAB_INDEX_HEIRLOOMS)
            for _, case in ipairs({{2,'Polished Helm of Valor','Balanced Heartseeker'}, {4,'Balanced Heartseeker','Polished Helm of Valor'}}) do
                HeirloomsJournal:SetClassAndSpecFilters(case[1], 0)
                local names = {}
                for _, row in ipairs(HeirloomsJournal.heirloomEntryFrames) do
                    if row:IsVisible() then names[row.name:GetText()] = true end
                end
                assert(names[case[2]], 'missing eligible heirloom '..case[2])
                assert(not names[case[3]], 'ineligible heirloom '..case[3])
            end
        "#).unwrap();
    });
}

#[cfg(feature = "client-retail")]
fn supply_dungeon_reward(env: &WowLuaEnv, reward_id: u32, quantity: i32) {
    use wow_ui_sim::lua_api::state::{LfgTooltipReward, LfgTooltipRewardGroup};
    let mut sim = env.state().borrow_mut();
    let dungeon = sim
        .lfd_dungeons
        .iter()
        .find(|row| row.dungeon_id == 1203)
        .unwrap();
    let group = LfgTooltipRewardGroup {
        dungeon_id: 1203,
        dungeon_type_id: dungeon.type_id,
        rewards: vec![LfgTooltipReward {
            reward_id,
            quantity,
            is_currency: false,
        }],
        ..Default::default()
    };
    sim.lfg_tooltip_reward_groups = vec![group];
    sim.lfg_tooltip_rewards_ready = true;
}

#[cfg(feature = "client-retail")]
#[test]
fn dungeon_finder_displays_replaced_reward_items() {
    with_blizzard_addon_startup_shape(&["Blizzard_GroupFinder"], &[], |env, _| {
        env.exec("PVEFrame_ToggleFrame()").unwrap();
        for (item, count, name) in [(6948, 2, "Hearthstone"), (2852, 3, "Copper Chain Pants")] {
            supply_dungeon_reward(env, item, count);
            env.exec("LFDQueueFrame_SetType(1203)").unwrap();
            let (visible, label, quantity): (bool, String, String) = env.eval(r#"
                local row = LFDQueueFrameRandomScrollFrameChildFrameItem1
                return row:IsVisible(), LFDQueueFrameRandomScrollFrameChildFrameItem1Name:GetText(), row.Count:GetText()
            "#).unwrap();
            assert!(visible);
            assert_eq!(label, name);
            assert_eq!(quantity, count.to_string());
        }
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn achievement_summary_orders_and_dates_player_completions() {
    use wow_ui_sim::c_api::c_calendar::CivilDateTime;
    with_blizzard_addon_startup_shape(&["Blizzard_AchievementUI"], &[], |env, _| {
        env.exec(
            r#"
            ToggleAchievementFrame(false)
            AchievementFrameSummary_Update()
            local buttons = AchievementFrameSummaryAchievements.buttons
            assert(buttons[2].Label:GetText() == '50 Quests Completed')
            assert(buttons[3].Label:GetText() == 'Professional Journeyman')
            assert(buttons[2].DateCompleted:GetText()=='')
            assert(AchievementFrameSummaryCategoriesCategory1.Label:GetText()=='Characters')
            assert(AchievementFrameSummaryCategoriesCategory4.Label:GetText()=='Delves')
        "#,
        )
        .unwrap();
        for (id, month, day) in [(6, 3, 7), (776, 5, 19)] {
            env.state().borrow_mut().calendar_now = CivilDateTime {
                year: 2026,
                month,
                day,
                hour: 12,
                minute: 0,
            };
            env.exec(&format!("A_Admin.SetAchievementEarned({id}, true)"))
                .unwrap();
        }
        env.exec(
            r#"
            AchievementFrameSummary_Update()
            local buttons = AchievementFrameSummaryAchievements.buttons
            assert(buttons[1]:IsVisible() and buttons[1].Label:GetText()=='Explore Elwynn Forest')
            assert(buttons[1].DateCompleted:GetText()==FormatShortDate(19,5,2026))
            assert(buttons[2]:IsVisible() and buttons[2].Label:GetText()=='Level 10')
            assert(buttons[2].DateCompleted:GetText()==FormatShortDate(7,3,2026))
            assert(buttons[3].DateCompleted:GetText()=='')
        "#,
        )
        .unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn challenges_tab_uses_season_not_running_instance() {
    with_blizzard_addon_startup_shape(&["Blizzard_GroupFinder"], &[], |env, _| {
        env.exec("A_Admin.SetPlayerLevel(GetMaxLevelForPlayerExpansion())")
            .unwrap();
        for available in [false, true] {
            {
                let mut sim = env.state().borrow_mut();
                sim.mythic_plus.season_active = available;
                sim.mythic_plus.is_active = !available;
            }
            env.exec("PVEFrame_ToggleFrame()").unwrap();
            let (visible, enabled): (bool, bool) = env
                .eval("return PVEFrame.tab3:IsVisible(), PVEFrame.tab3:IsEnabled()")
                .unwrap();
            assert!(visible);
            assert_eq!(enabled, available);
            env.exec("PVEFrame_ToggleFrame()").unwrap();
        }
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn mount_equipment_label_and_slot_follow_player_level() {
    with_blizzard_addon_startup_shape(&["Blizzard_Collections"], &[], |env, _| {
        env.exec(r#"
            A_Admin.SetPlayerLevel(9)
            ToggleCollectionsJournal(COLLECTIONS_JOURNAL_TAB_INDEX_MOUNTS)
            MountJournal_UpdateEquipment(MountJournal)
            assert(MountJournal.SlotRequirementLabel:IsVisible())
            assert(MountJournal.SlotRequirementLabel:GetText() == MOUNT_EQUIPMENT_UNLOCK_REQUIREMENT:format(10))
            assert(not MountJournal.SlotButton:IsShown())
            A_Admin.SetPlayerLevel(10)
            MountJournal_UpdateEquipment(MountJournal)
            assert(not MountJournal.SlotRequirementLabel:IsShown())
            assert(MountJournal.SlotButton:IsVisible())
            assert(MountJournal.SlotLabel:IsVisible())
        "#).unwrap();
    });
}

// Camelot disables the summary and surfaces achievements as Legacy Challenges.
#[cfg(feature = "client-retail")]
const ACHIEVEMENT_PROGRESS_CASE: &str = r#"
    local first, second = 116, 503
    local firstCategory, secondCategory = 169, 96
    local firstTotal, secondTotal, total = 1, 1, 15
    local function progress(cid)
        for i = 1, 12 do
            local frame = _G['AchievementFrameSummaryCategoriesCategory'..i]
            if frame:IsShown() and frame:GetID() == cid then return frame.Text:GetText() end
        end
    end
    local function check(id, firstCount, secondCount, expectedDate)
        ToggleAchievementFrame(false)
        AchievementFrameSummary_Update()
        local row = AchievementFrameSummaryAchievements.buttons[1]
        assert(row:IsVisible() and row.id == id, 'missing earned summary row')
        assert(row.DateCompleted:GetText() == expectedDate)
        assert(AchievementFrame.Header.Points:GetText() == '10')
        assert(AchievementFrameSummaryCategoriesStatusBarText:GetText() == '1/'..total)
        assert(progress(firstCategory) == firstCount..'/'..firstTotal)
        assert(progress(secondCategory) == secondCount..'/'..secondTotal)
        ToggleAchievementFrame(false)
    end
    A_Admin.SetAchievementEarned(first, true)
    check(first, 1, 0, FormatShortDate(7, 3, 2026))
    A_Admin.SetAchievementEarned(first, false)
    A_Admin.SetAchievementEarned(second, true)
    check(second, 0, 1, FormatShortDate(7, 3, 2026))
"#;

#[cfg(feature = "client-retail")]
#[test]
fn achievement_summary_progress_matches_completed_records() {
    use wow_ui_sim::c_api::c_calendar::CivilDateTime;
    with_blizzard_addon_startup_shape(&["Blizzard_AchievementUI"], &[], |env, _| {
        env.state().borrow_mut().calendar_now = CivilDateTime { year: 2026, month: 3, day: 7, hour: 12, minute: 0 };
        env.exec(ACHIEVEMENT_PROGRESS_CASE).unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_statistics_display_supplied_quest_completion_counts() {
    for completed in [vec![80000, 80001], vec![80000, 80001, 80002, 80003]] {
        with_blizzard_addon_startup_shape(&["Blizzard_AchievementUI"], &[], |env, _| {
            env.state()
                .borrow_mut()
                .quest_log_entries
                .completed_quest_ids = completed.iter().copied().collect();
            env.exec("ToggleAchievementFrame(); AchievementFrameTab3:Click()")
                .unwrap();
            let quantity: String = env.eval(r#"
                for _, row in AchievementFrameStats.ScrollBox:EnumerateFrames() do
                    if row:IsVisible() and row:GetText() == 'Quests completed' then return row.Value:GetText() end
                end
                error('missing visible quest completion statistic')
            "#).unwrap();
            assert_eq!(quantity, completed.len().to_string());
        });
    }
}

// The Forever GroupFinder TOC explicitly excludes Camelot.
#[cfg(feature = "client-retail")]
const DUNGEON_FINDER_BODY: &str = r#"
    LFDQueueFrame_SetType(1203)
    local body = LFDQueueFrameRandomScrollFrameChildFrame
    local row = LFDQueueFrameRandomScrollFrameChildFrameItem1
    return body.rewardsLabel:IsVisible(), body.MoneyReward:IsVisible(), body.MoneyReward.Name:GetText(),
        body.xpAmount:IsVisible(), body.xpAmount:GetText(), row and row:IsVisible() or false
"#;

#[cfg(feature = "client-retail")]
#[test]
fn dungeon_finder_hides_empty_rewards_and_projects_supplied_money_and_xp() {
    with_blizzard_addon_startup_shape(&["Blizzard_GroupFinder"], &[], |env, _| {
        env.exec("A_Admin.SetPlayerLevel(75); PVEFrame_ToggleFrame()").unwrap();
        let empty: (bool, bool, Option<String>, bool, Option<String>, bool) = env.eval(DUNGEON_FINDER_BODY).unwrap();
        assert!(!empty.0 && !empty.1 && !empty.3 && !empty.5);
        supply_dungeon_reward_summary(env);
        let populated: (bool, bool, String, bool, String, bool) = env.eval(DUNGEON_FINDER_BODY).unwrap();
        // The original LFGFrame retries only when truncated; both denominations fit here.
        let (amount, money): (i32, String) = env.eval("return select(2, GetLFGDungeonRewards(1203)), GetMoneyString(123400)").unwrap();
        assert_eq!(amount, 123400);
        assert_eq!(populated, (true, true, money, true, "975".into(), true));
    });
}

#[cfg(feature = "client-retail")]
fn supply_dungeon_reward_summary(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::{LfgTooltipReward, LfgTooltipRewardGroup};
    let mut sim = env.state().borrow_mut();
    let dungeon_type_id = sim.lfd_dungeons.iter().find(|row| row.dungeon_id == 1203).unwrap().type_id;
    sim.lfg_tooltip_reward_groups = vec![LfgTooltipRewardGroup {
        dungeon_id: 1203,
        dungeon_type_id,
        money_amount: 123400,
        experience_gained: 975,
        rewards: vec![LfgTooltipReward { reward_id: 6948, quantity: 1, is_currency: false }],
        ..Default::default()
    }];
    sim.lfg_tooltip_rewards_ready = true;
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_wardrobe_row_icons_follow_representative_source_items() {
    let env = crate::common::panel_fixtures::setup_env();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        ToggleCollectionsJournal(5)
        WardrobeCollectionFrame.SetsTab:Click()
        local list = WardrobeCollectionFrame.SetsCollectionFrame.ListContainer
        local icons = {}
        for _, row in list.ScrollBox:EnumerateFrames() do
            if row:IsVisible() then icons[row.setID] = row.IconFrame.Icon:GetTexture() end
        end
        assert(icons[5446] == 7319583, tostring(icons[5446]))
        assert(icons[3747] == 5567638, tostring(icons[3747]))
    "#,
    )
    .unwrap();
}

#[cfg(feature = "gui")]
#[test]
fn original_bag_headers_remain_drawn_after_column_wrap() {
    let env = crate::common::panel_fixtures::setup_env();
    for id in 1..=4 {
        let mut sim = env.state().borrow_mut();
        let bag = sim.bag_info.get_mut(&id).unwrap();
        bag.name = Some("Netherweave Bag".into());
        bag.item_id = Some(21841);
    }
    env.exec("SetCVar('combinedBags', '0')").unwrap();
    for (width, height) in [(1600, 1200), (1200, 900)] {
        env.set_screen_size(width as f32, height as f32);
        env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
        env.exec("ToggleAllBags()").unwrap();
        let (image, rects) = render_original_bag_titles(&env, width, height);
        assert!(rects[4].x < rects[0].x, "fourth bag must wrap to a new column");
        for (index, rect) in rects.iter().enumerate() {
            assert!(gold_title_pixels(&image, rect) > 10, "bag {} has no drawn title at {width}x{height}", index + 1);
        }
        env.exec("CloseAllBags()").unwrap();
    }
}

#[cfg(feature = "gui")]
fn render_original_bag_titles(env: &WowLuaEnv, width: u32, height: u32) -> (image::RgbaImage, Vec<wow_ui_sim::LayoutRect>) {
    use wow_ui_sim::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
    use wow_ui_sim::render::{GlyphAtlas, WowFontSystem, headless::render_to_image};
    use wow_ui_sim::texture::TextureManager;
    let mut fonts = WowFontSystem::new();
    let mut glyphs = GlyphAtlas::new();
    let mut sim = env.state().borrow_mut();
    sim.ensure_layout_rects();
    let buckets = sim.get_strata_buckets().unwrap().clone();
    let rects = (1..=5).map(|index| {
        let id = sim.widgets.get_id_by_name(&format!("ContainerFrame{index}TitleText")).unwrap();
        assert!(sim.widgets.is_ancestor_visible(id));
        let title = sim.widgets.get(id).unwrap();
        assert!(title.layout_rect.is_some());
        title.layout_rect.unwrap()
    }).collect();
    let batch = build_quad_batch_for_registry(RegistryQuadBatchParams::new(&sim.widgets, (width as f32, height as f32), &buckets)
        .root_name(Some("ContainerFrameContainer")).text_ctx(Some((&mut fonts, &mut glyphs))));
    let (pixels, size, _) = glyphs.texture_data();
    let image = render_to_image(&batch, &mut TextureManager::new(), width, height, Some((pixels, size)));
    (image, rects)
}

#[cfg(feature = "gui")]
fn gold_title_pixels(image: &image::RgbaImage, rect: &wow_ui_sim::LayoutRect) -> usize {
    let left = rect.x.max(0.0) as u32;
    let top = rect.y.max(0.0) as u32;
    let right = ((rect.x + rect.width).ceil() as u32).min(image.width());
    let bottom = ((rect.y + rect.height).ceil() as u32).min(image.height());
    (top..bottom).flat_map(|y| (left..right).map(move |x| (x,y)))
        .filter(|&(x,y)| {
            let [r,g,b,_] = image.get_pixel(x,y).0;
            r > 120 && g > 100 && f32::from(b) < f32::from(g) * 0.6
        }).count()
}

#[test]
fn edit_mode_grid_stays_below_translucent_dialog_at_two_spacings() {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec("ShowUIPanel(EditModeManagerFrame)").unwrap();
    let mut counts = Vec::new();
    for spacing in [20, 40] {
        env.exec(&format!("EditModeManagerFrame.Grid:SetGridSpacing({spacing}); EditModeManagerFrame.Grid:Show()")).unwrap();
        counts.push(assert_grid_before_dialog(&env));
    }
    assert!(counts[0] > counts[1] && counts[1] > 2);
}

fn assert_grid_before_dialog(env: &WowLuaEnv) -> usize {
    let mut sim = env.state().borrow_mut();
    let buckets = sim.get_strata_buckets().unwrap().clone();
    let order: Vec<_> = buckets.iter().flatten().copied().collect();
    let manager = sim.widgets.get(sim.widgets.get_id_by_name("EditModeManagerFrame").unwrap()).unwrap();
    let grid = sim.widgets.get(manager.children_keys["Grid"]).unwrap();
    let border = sim.widgets.get(manager.children_keys["Border"]).unwrap();
    let bg = sim.widgets.get(border.children_keys["Bg"]).unwrap();
    assert_eq!(bg.color_texture.unwrap().a, 0.8);
    let background_index = order.iter().position(|&id| id == bg.id).unwrap();
    let title_index = order.iter().position(|&id| id == manager.children_keys["Title"]).unwrap();
    let lines: Vec<_> = grid.children.iter().filter(|&&id| sim.widgets.is_ancestor_visible(id)).collect();
    for &&id in &lines {
        let index = order.iter().position(|&entry| entry == id).unwrap();
        assert!(index < background_index && index < title_index);
    }
    lines.len()
}

#[cfg(feature = "client-retail")]
#[test]
fn dungeon_finder_selects_level_appropriate_random_dungeon_names() {
    with_blizzard_addon_startup_shape(&["Blizzard_GroupFinder"], &[], |env, _| {
        env.exec("PVEFrame_ToggleFrame()").unwrap();
        for (level, id, name) in [(70, 2516, "Random Dungeon (The War Within)"), (90, 2748, "Random Heroic (Midnight: Season 1)")] {
            env.exec(&format!("A_Admin.SetPlayerLevel({level}); LFDQueueFrame_SetType(GetRandomDungeonBestChoice())")).unwrap();
            let (actual_id, title): (i32, String) = env.eval("return LFDQueueFrame.type, LFDQueueFrame.TypeDropdown:GetText()").unwrap();
            assert_eq!((actual_id, title.as_str()), (id, name));
        }
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn contribution_active_record_requires_supplied_appearance() {
    let env = retail_visible_ui_env(true);
    env.exec(CONTRIBUTION_APPEARANCE_ROWS).unwrap();
    assert!(
        env.exec("A_Admin.SetContributionCollectors(contributionProbe)")
            .is_err()
    );
    env.exec(r#"
        A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.ContributionCollector)
        assert(ContributionCollectionFrame:IsVisible())
        for id, name in pairs({[501]='First',[502]='Second'}) do
            local entry=ContributionCollectionFrame:FindContribution(id)
            assert(entry:IsVisible() and entry.State.Text:GetText()==name)
        end
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
const CONTRIBUTION_APPEARANCE_ROWS: &str = r#"
        local function row(id, name, color)
            return {contributionID=id, name=name, state=1, amount=0.5, startTime=100,
                description=name, result=Enum.ContributionResult.Success, orderIndex=id,
                rewardQuestID=0, active=true, appearance={stateName=name,
                    stateColor=color, tooltipLine='', tooltipUseTimeRemaining=false,
                    statusBarAtlas='', borderAtlas='', bannerAtlas=''}}
        end
        contributionProbe={{mapID=2248, areaPoiID=901, collectorCreatureID=301,
            name='Collector', atlasName='', x=0.2, y=0.3, contributions={
                row(501,'First',{r=1,g=0,b=0}), row(502,'Second',{r=0,g=1,b=0})}}}
        A_Admin.SetContributionCollectors(contributionProbe)
        contributionProbe[1].contributions[2].appearance=nil
    "#;

#[cfg(feature = "client-retail")]
#[test]
fn guild_control_discord_labels_fit_original_link_controls() {
    let env = retail_visible_ui_env(true);
    env.exec(r#"
        A_Admin.SetGuildInfo('Audit Guild','Champion',42)
        A_Admin.SetGuildRanks({{name='Leader',flags=65535},{name='Officer',flags=7},{name='Member',flags=1}})
        A_Admin.SetDiscordServers({{name='North',channels={{name='general'}}},
            {name='South',channels={{name='raids'}}}})
        SetCVar('discordClientEnabled','1')
        GuildControlUI_Show()
        assert(DiscordUnlinkFrame:IsVisible())
        local b=DiscordUnlinkFrame.button
        assert(b:GetText()=='Setup OAuth' and b.Text:GetStringWidth() <= b:GetWidth())
        assert(DiscordUnlinkFrame.unlinkedTitle:GetText():find('authenticate',1,true))
        b:Click()
        for i, names in ipairs({{'North','general'},{'South','raids'}}) do
            C_Discord.GuildLink(i,1)
            A_Admin.FireEvent('DISCORD_LINK_UPDATE')
            assert(DiscordLinkFrame:IsVisible())
            assert(DiscordLinkFrame.linkedTitle:GetText()=='Discord Linked')
            assert(DiscordLinkFrame.linkedServer:GetText()=='Server: '..names[1])
            assert(DiscordLinkFrame.linkedChannel:GetText()=='Channel: '..names[2])
            local button=DiscordLinkFrame.SeparateStream.Button
            button:Click()
            assert(C_Discord.IsGuildSettingSet(Enum.DiscordGuildSettings.SeparateStream)==button:GetChecked())
        end
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
const SUPPLIED_CAMPAIGNS: &str = r#"
    A_Admin.SetPlayerLevel(20)
    A_Admin.SetPlayerEffectiveLevel(20)
    A_Admin.SetPlayerChromieEligibility(true)
    A_Admin.SetChromieTimeCampaigns({
        {id=111,name='First Campaign',description='First Description',mapAtlas='ChromieTime-Portrait-Chrome',previewAtlas='ChromieTime-Button-Frame',completed=false,alreadyOn=false,recommended=false,sortPriority=10},
        {id=222,name='Second Campaign',description='Second Description',mapAtlas='ChromieTime-Portrait-Chrome',previewAtlas='ChromieTime-Button-Frame',completed=false,alreadyOn=false,recommended=true,sortPriority=20},
    })
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.ChromieTime)
    assert(ChromieTimeFrame:IsVisible())
    local buttons = {}
    for b in ChromieTimeFrame.ExpansionOptionsPool:EnumerateActive() do buttons[b.buttonInfo.id]=b end
    assert(buttons[111]:IsVisible() and buttons[222]:IsVisible())
    assert(buttons[222]:GetLeft()<buttons[111]:GetLeft())
    assert(not ChromieTimeFrame.SelectButton:IsEnabled())
    for _, c in ipairs({{111,'First Campaign','First Description'},{222,'Second Campaign','Second Description'}}) do
        buttons[c[1]]:Click()
        assert(ChromieTimeFrame.SelectButton:IsEnabled())
        local info=ChromieTimeFrame.CurrentlySelectedExpansionInfoFrame
        assert(info.Name:GetText()==c[2] and info.Description:GetText()==c[3])
        ChromieTimeFrame.SelectButton:Click()
        assert(C_ChromieTime.GetChromieTimeExpansionOption(c[1]).alreadyOn)
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn chromie_time_buttons_sort_and_select_supplied_campaigns() {
    let env = retail_visible_ui_env(true);
    env.exec(SUPPLIED_CAMPAIGNS).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn chromie_time_heading_uses_center_and_edge_constraints() {
    let env = retail_visible_ui_env(true);
    env.exec(r#"
        A_Admin.SetPlayerLevel(20)
        A_Admin.SetPlayerEffectiveLevel(20)
        A_Admin.SetPlayerChromieEligibility(true)
        A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.ChromieTime)
        local frame=ChromieTimeFrame
        for _, width in ipairs({1200,1400}) do
            frame:SetWidth(width)
            local title=frame.Title
            local left,right=title:GetLeft(),title:GetRight()
            local detail=table.concat({width,frame:GetLeft(),frame:GetRight(),left,right,title:GetWidth(),title.Text:GetLeft(),title.Text:GetRight()},',')
            assert(math.abs(left-frame:GetLeft()-30)<1,detail)
            assert(math.abs(frame:GetRight()-right-30)<1,detail)
            assert(math.abs(title:GetWidth()-(width-60))<1,detail)
            assert(math.abs((title.Text:GetLeft()+title.Text:GetRight())/2-(left+right)/2)<1,detail)
            assert(title.Text:GetLeft()>=frame:GetLeft() and title.Text:GetRight()<=frame:GetRight(),detail)
        end
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn obliterum_action_tracks_supplied_pending_item() {
    let env = retail_visible_ui_env(true);
    env.exec(r#"
        A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.ObliterumForge)
        local f=ObliterumForgeFrame
        assert(f:IsVisible() and not f.ObliterateButton:IsEnabled())
        for _, id in ipairs({6948, 117}) do
            local _,link=C_Item.GetItemInfo(id)
            assert(link)
            A_Admin.SetPendingObliterateItem(id,link)
            assert(f.ObliterateButton:IsEnabled())
            assert(C_TradeSkillUI.GetPendingObliterateItemID()==id)
            C_TradeSkillUI.ClearPendingObliterateItem()
            assert(not f.ObliterateButton:IsEnabled())
        end
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
const BULLETIN_REPLY: &str = r#"
    A_Admin.SetNeighborhoodBulletinReply([[{"info":{"neighborhoodType":0,"neighborhoodOwnerType":0,
        "neighborhoodName":"Oak Grove","neighborhoodGUID":"Neighborhood-1","ownerGUID":"Player-1-00000001"},
        "textureSuffix":"dawnmeadow","members":[
        {"playerGUID":"Player-1-00000002","residentName":"Ada","residentType":0,"isOnline":true,"plotID":2},
        {"playerGUID":"Player-1-00000003","residentName":"Bran","residentType":0,"isOnline":false,"plotID":11}]}]])
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.HousingBulletinBoard)
    local board=HousingBulletinBoardFrame
    local tab=board.ResidentsTab
    assert(board:IsVisible() and not tab.LoadingSpinner:IsShown())
    assert(tab.NeighborhoodNameText:GetText()=='Oak Grove')
    local rows={}
    tab.ScrollBox:ForEachFrame(function(row) rows[row.NameFrame.Name:GetText()]=row end)
    assert(rows.Ada and rows.Bran)
    assert(rows.Ada.Status:GetText()==NEIGHBORHOOD_ROSTER_COLUMN_STATUS_ONLINE)
    assert(rows.Bran.Status:GetText()==NEIGHBORHOOD_ROSTER_COLUMN_STATUS_OFFLINE)
    assert(rows.Ada.Plot:GetText()==NEIGHBORHOOD_ROSTER_COLUMN_PLOT_FORMAT:format(2))
    assert(rows.Bran.Plot:GetText()==NEIGHBORHOOD_ROSTER_COLUMN_PLOT_FORMAT:format(11))
"#;

#[cfg(feature = "client-retail")]
#[test]
fn bulletin_board_request_displays_supplied_roster() {
    let env = retail_visible_ui_env(true);
    env.exec(BULLETIN_REPLY).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn runeforge_modes_initialize_currency_and_missing_items() {
    let env = retail_visible_ui_env(true);
    env.exec(r#"
        for _,c in ipairs({{false,'{"currencies":[2032]}',1,RUNEFORGE_LEGENDARY_ERROR_NO_BASE_ITEM_AVAILABLE},
            {true,'{"currencies":[2032,2245]}',2,RUNEFORGE_LEGENDARY_ERROR_NO_LEGENDARY_AVAILABLE}}) do
            A_Admin.SetRuneforgeAvailability(c[2])
            A_Admin.FireEvent('RUNEFORGE_LEGENDARY_CRAFTING_OPENED',c[1])
            local f=RuneforgeFrame
            local b=f.CreateFrame.CraftItemButton
            assert(f:IsVisible() and not b:IsEnabled())
            assert(b.errorString==c[4])
            local count=0
            for row in f.CurrencyDisplay.currencyFramePool:EnumerateActive() do
                assert(row:IsVisible())
                count=count+1
            end
            assert(count==c[3])
            HideUIPanel(f)
        end
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn inspect_talents_button_follows_supplied_valid_reply() {
    let env = retail_visible_ui_env(true);
    env.exec(
        r#"
        InspectUnit('party1')
        A_Admin.FireEvent('INSPECT_READY',UnitGUID('party1'))
        local b=InspectPaperDollItemsFrame.InspectTalents
        assert(b:IsVisible() and not b:IsEnabled())
        A_Admin.SetValidInspectTalentData('party1',65)
        A_Admin.FireEvent('INSPECT_READY',UnitGUID('party1'))
        assert(b:IsEnabled())
        b:Click()
        assert(PlayerSpellsFrame and PlayerSpellsFrame:IsVisible())
        assert(PlayerSpellsFrame:GetInspectUnit()=='party1')
        HideUIPanel(PlayerSpellsFrame)
        InspectUnit('party1')
        A_Admin.FireEvent('INSPECT_READY',UnitGUID('party1'))
        assert(b:IsVisible() and not b:IsEnabled())
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
const SOULBIND_VIEW: &str = r#"
    A_Admin.SetCovenantRenown(1,1,{{level=1,locked=false,isMilestone=false,isCapstone=false}},false,false)
    A_Admin.SetSoulbindView([[{"activeId":1,"trees":{"1":{"editable":false,"nodes":[
        {"ID":501,"row":0,"column":0,"spellID":35395,"icon":135891,"state":0,"conduitID":0,"conduitRank":0,"parentNodeIDs":[]},
        {"ID":502,"row":0,"column":2,"spellID":20271,"icon":135959,"state":0,"conduitID":0,"conduitRank":0,"parentNodeIDs":[]}
    ]}}}]])
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.Soulbind)
    assert(SoulbindViewer:IsVisible())
    local a=SoulbindViewer.Tree.nodeFrames[501]
    local b=SoulbindViewer.Tree.nodeFrames[502]
    assert(a:IsVisible() and b:IsVisible() and a:GetLeft()<b:GetLeft())
    assert(a.Icon:GetTexture()~=b.Icon:GetTexture())
"#;

#[cfg(feature = "client-retail")]
#[test]
fn soulbind_viewer_constructs_supplied_tree_nodes() {
    let env = retail_visible_ui_env(true);
    env.exec(SOULBIND_VIEW).unwrap();
}

#[cfg(feature = "client-retail")]
const RUNEFORGE_CLASSIFICATION_ROUTES: &str = r#"
    A_Admin.SetRuneforgeAvailability([[{"currencies":[2032],"baseItems":[2840],"modifierItems":[2840,2835]}]])
    A_Admin.FireEvent('RUNEFORGE_LEGENDARY_CRAFTING_OPENED',false)
    local f=RuneforgeFrame
    local b=f.CreateFrame.CraftItemButton
    assert(f:IsVisible() and not b:IsEnabled())
    assert(b.errorString==RUNEFORGE_LEGENDARY_ERROR_NO_POWER)
    local modifiers=f.CraftingFrame.ModifierFrame
    assert(not modifiers.FirstSlot.ErrorTexture:IsShown())
    assert(not modifiers.SecondSlot.ErrorTexture:IsShown())
    HideUIPanel(f)
    A_Admin.SetRuneforgeAvailability([[{"currencies":[2032],"legendaryItems":[2840],"maxLevelItems":[2840]}]])
    A_Admin.FireEvent('RUNEFORGE_LEGENDARY_CRAFTING_OPENED',true)
    assert(f:IsVisible() and not b:IsEnabled())
    assert(b.errorString==RUNEFORGE_LEGENDARY_ERROR_ALL_MAX_LEVEL)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn runeforge_item_and_modifier_filters_follow_supplied_inventory_classification() {
    let env = retail_visible_ui_env(true);
    env.exec(RUNEFORGE_CLASSIFICATION_ROUTES).unwrap();
}
