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
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env
}

/// Run `body` on a fresh copy of the shipped-scenario Retail UI.
#[cfg(feature = "client-retail")]
fn with_shipped_retail_ui(body: impl FnOnce(&WowLuaEnv)) {
    crate::common::grouped_fixture::with_env(
        "visible_ui_defects::shipped",
        || retail_visible_ui_env(true),
        body,
    );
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
    crate::common::collection_rows::supply_heirlooms(env);
    let mut sim = env.state().borrow_mut();
    let band = level_band(sim.player.level);
    let warrior = sim.world.heirlooms[0].clone();
    let mut mage = sim.world.heirlooms[4].clone();
    let mut warrior = warrior;
    warrior.name = "Warrior heirloom".into();
    mage.name = "Mage heirloom".into();
    let [warrior_spec, mage_spec] = if cfg!(feature = "client-wowforever") {
        [1491, 1482]
    } else {
        [71, 62]
    };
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
        .find(|row| row.dungeon_id == 2604)
        .unwrap();
    let group = LfgTooltipRewardGroup {
        dungeon_id: 2604,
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
            env.exec("LFDQueueFrame_SetType(2604)").unwrap();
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
            assert(buttons[2].DateCompleted:GetText()==nil)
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
            assert(buttons[3].DateCompleted:GetText()==nil)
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
        env.state().borrow_mut().calendar_now = CivilDateTime {
            year: 2026,
            month: 3,
            day: 7,
            hour: 12,
            minute: 0,
        };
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
    LFDQueueFrame_SetType(2604)
    local body = LFDQueueFrameRandomScrollFrameChildFrame
    local row = LFDQueueFrameRandomScrollFrameChildFrameItem1
    return body.rewardsLabel:IsVisible(), body.MoneyReward:IsVisible(), body.MoneyReward.Name:GetText(),
        body.xpAmount:IsVisible(), body.xpAmount:GetText(), row and row:IsVisible() or false
"#;

#[cfg(feature = "client-retail")]
#[test]
fn dungeon_finder_hides_empty_rewards_and_projects_supplied_money_and_xp() {
    with_blizzard_addon_startup_shape(&["Blizzard_GroupFinder"], &[], |env, _| {
        env.exec("A_Admin.SetPlayerLevel(75); PVEFrame_ToggleFrame()")
            .unwrap();
        let empty: (bool, bool, Option<String>, bool, Option<String>, bool) =
            env.eval(DUNGEON_FINDER_BODY).unwrap();
        assert!(!empty.0 && !empty.1 && !empty.3 && !empty.5);
        supply_dungeon_reward_summary(env);
        let populated: (bool, bool, String, bool, String, bool) =
            env.eval(DUNGEON_FINDER_BODY).unwrap();
        // The original LFGFrame retries only when truncated; both denominations fit here.
        let (amount, money): (i32, String) = env
            .eval("return select(2, GetLFGDungeonRewards(2604)), GetMoneyString(123400)")
            .unwrap();
        assert_eq!(amount, 123400);
        assert_eq!(populated, (true, true, money, true, "975".into(), true));
    });
}

#[cfg(feature = "client-retail")]
fn supply_dungeon_reward_summary(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::{LfgTooltipReward, LfgTooltipRewardGroup};
    let mut sim = env.state().borrow_mut();
    let dungeon_type_id = sim
        .lfd_dungeons
        .iter()
        .find(|row| row.dungeon_id == 2604)
        .unwrap()
        .type_id;
    sim.lfg_tooltip_reward_groups = vec![LfgTooltipRewardGroup {
        dungeon_id: 2604,
        dungeon_type_id,
        money_amount: 123400,
        experience_gained: 975,
        rewards: vec![LfgTooltipReward {
            reward_id: 6948,
            quantity: 1,
            is_currency: false,
        }],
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
        assert!(
            rects[4].x < rects[0].x,
            "fourth bag must wrap to a new column"
        );
        for (index, rect) in rects.iter().enumerate() {
            assert!(
                gold_title_pixels(&image, rect) > 10,
                "bag {} has no drawn title at {width}x{height}",
                index + 1
            );
        }
        env.exec("CloseAllBags()").unwrap();
    }
}

#[cfg(feature = "gui")]
fn render_original_bag_titles(
    env: &WowLuaEnv,
    width: u32,
    height: u32,
) -> (image::RgbaImage, Vec<wow_ui_sim::LayoutRect>) {
    use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
    use sim_gui::render::{GlyphAtlas, WowFontSystem, headless::render_to_image};
    use wow_ui_sim::texture::TextureManager;
    let mut fonts = WowFontSystem::new();
    let mut glyphs = GlyphAtlas::new();
    let mut sim = env.state().borrow_mut();
    sim.ensure_layout_rects();
    let buckets = sim.get_strata_buckets().unwrap().clone();
    let rects = (1..=5)
        .map(|index| {
            let id = sim
                .widgets
                .get_id_by_name(&format!("ContainerFrame{index}TitleText"))
                .unwrap();
            assert!(sim.widgets.is_ancestor_visible(id));
            let title = sim.widgets.get(id).unwrap();
            assert!(title.layout_rect.is_some());
            title.layout_rect.unwrap()
        })
        .collect();
    let batch = build_quad_batch_for_registry(
        RegistryQuadBatchParams::new(&sim.widgets, (width as f32, height as f32), &buckets)
            .root_name(Some("ContainerFrameContainer"))
            .text_ctx(Some((&mut fonts, &mut glyphs))),
    );
    let (pixels, size, _) = glyphs.texture_data();
    let image = render_to_image(
        &batch,
        &mut TextureManager::new(),
        width,
        height,
        Some((pixels, size)),
    )
    .expect("headless render");
    (image, rects)
}

#[cfg(feature = "gui")]
fn gold_title_pixels(image: &image::RgbaImage, rect: &wow_ui_sim::LayoutRect) -> usize {
    let left = rect.x.max(0.0) as u32;
    let top = rect.y.max(0.0) as u32;
    let right = ((rect.x + rect.width).ceil() as u32).min(image.width());
    let bottom = ((rect.y + rect.height).ceil() as u32).min(image.height());
    (top..bottom)
        .flat_map(|y| (left..right).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let [r, g, b, _] = image.get_pixel(x, y).0;
            r > 120 && g > 100 && f32::from(b) < f32::from(g) * 0.6
        })
        .count()
}

#[test]
fn edit_mode_grid_stays_below_translucent_dialog_at_two_spacings() {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec("ShowUIPanel(EditModeManagerFrame)").unwrap();
    let mut counts = Vec::new();
    for spacing in [20, 40] {
        env.exec(&format!(
            "EditModeManagerFrame.Grid:SetGridSpacing({spacing}); EditModeManagerFrame.Grid:Show()"
        ))
        .unwrap();
        counts.push(assert_grid_before_dialog(&env));
    }
    assert!(counts[0] > counts[1] && counts[1] > 2);
}

fn assert_grid_before_dialog(env: &WowLuaEnv) -> usize {
    let mut sim = env.state().borrow_mut();
    let buckets = sim.get_strata_buckets().unwrap().clone();
    let order: Vec<_> = buckets.iter().flatten().copied().collect();
    let manager = sim
        .widgets
        .get(sim.widgets.get_id_by_name("EditModeManagerFrame").unwrap())
        .unwrap();
    let grid = sim.widgets.get(manager.children_keys["Grid"]).unwrap();
    let border = sim.widgets.get(manager.children_keys["Border"]).unwrap();
    let bg = sim.widgets.get(border.children_keys["Bg"]).unwrap();
    assert_eq!(bg.color_texture.unwrap().a, 0.8);
    let background_index = order.iter().position(|&id| id == bg.id).unwrap();
    let title_index = order
        .iter()
        .position(|&id| id == manager.children_keys["Title"])
        .unwrap();
    let lines: Vec<_> = grid
        .children
        .iter()
        .filter(|&&id| sim.widgets.is_ancestor_visible(id))
        .collect();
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
        for (level, id, name) in [
            (70, 2516, "Random Dungeon (The War Within)"),
            (90, 3226, "Random Heroic (Midnight: Season 2)"),
        ] {
            env.exec(&format!("A_Admin.SetPlayerLevel({level}); LFDQueueFrame_SetType(GetRandomDungeonBestChoice())")).unwrap();
            let (actual_id, title): (i32, String) = env
                .eval("return LFDQueueFrame.type, LFDQueueFrame.TypeDropdown:GetText()")
                .unwrap();
            assert_eq!((actual_id, title.as_str()), (id, name));
        }
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn contribution_active_record_requires_supplied_appearance() {
    with_shipped_retail_ui(|env| {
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
    });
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
    with_shipped_retail_ui(|env| {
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
    });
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
    with_shipped_retail_ui(|env| {
        env.exec(SUPPLIED_CAMPAIGNS).unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn chromie_time_heading_uses_center_and_edge_constraints() {
    with_shipped_retail_ui(|env| {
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
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn obliterum_action_tracks_supplied_pending_item() {
    with_shipped_retail_ui(|env| {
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
    });
}

/// The slot takes the item of the cursor, and the button casts the spell that destroys it.
#[cfg(feature = "client-retail")]
#[test]
fn obliterum_button_destroys_the_dropped_item() {
    const SCRIPT: &str = r#"
        A_Admin.SetManualClock(100)
        A_Admin.SetObliterateItemEligible(6948, true)
        A_Admin.AddBagItem(0, 5, 6948, 1)
        A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.ObliterumForge)
        C_Container.PickupContainerItem(0, 5)
        ObliterumForgeFrame.ItemSlot:Click()
        assert(C_TradeSkillUI.GetPendingObliterateItemID() == 6948)
        ObliterumForgeFrame.ObliterateButton:Click()
        assert(select(9, UnitCastingInfo("player")) == 193024)
        assert(C_Container.GetContainerItemID(0, 5) == 6948, "the cast still runs")
        A_Admin.AdvanceTime(2)
        --@ the cast ends
        assert(C_Container.GetContainerItemID(0, 5) == nil)
        assert(C_TradeSkillUI.GetPendingObliterateItemID() == nil)
        assert(not ObliterumForgeFrame.ObliterateButton:IsEnabled())
    "#;
    with_shipped_retail_ui(|env| {
        let forge = env.eval("return Enum.PlayerInteractionType.ObliterumForge");
        let mut sim = env.state().borrow_mut();
        sim.active_player_interactions.insert(forge.unwrap());
        drop(sim);
        crate::common::player_cast::run_with_cast_ends(env, SCRIPT);
    });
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
    with_shipped_retail_ui(|env| {
        env.exec(BULLETIN_REPLY).unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn bulletin_board_invite_button_tracks_neighborhood_manager() {
    with_shipped_retail_ui(|env| {
        env.exec(BULLETIN_REPLY).unwrap();
        env.exec(
            r#"
            local board = HousingBulletinBoardFrame
            local info = {neighborhoodOwnerType = Enum.NeighborhoodOwnerType.Charter,
                          neighborhoodName = 'Oak Grove'}
            for _, manager in ipairs({false, true, false}) do
                A_Admin.SetHousingNeighborhoodManager(manager)
                A_Admin.FireEvent('NEIGHBORHOOD_INFO_UPDATED', info)
                assert(board.ResidentsTab.InviteResidentButton:IsVisible() == manager,
                       'invite permission differs from supplied manager status')
            end
        "#,
        )
        .unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn bulletin_board_popups_change_the_visible_roster() {
    const BULLETIN_BOARD: i32 = 72;
    with_shipped_retail_ui(|env| {
        env.exec(BULLETIN_REPLY).unwrap();
        env.state()
            .borrow_mut()
            .active_player_interactions
            .insert(BULLETIN_BOARD);
        env.exec(
            r#"
            BoardTab = HousingBulletinBoardFrame.ResidentsTab
            function BoardRow(name)
                local found
                BoardTab.ScrollBox:ForEachFrame(function(row)
                    if row.NameFrame.Name:GetText() == name then found = row end
                end)
                return found
            end
            function ConfirmPopup(which)
                local popup = StaticPopup_FindVisible(which)
                popup:GetButton1():Click()
                assert(not StaticPopup_FindVisible(which))
            end
            assert(not BoardRow('Ada').NameFrame.RankIcon:IsShown())
            BoardTab:TryAddManager('Player-1-00000002', 'Ada')
            ConfirmPopup('HOUSING_BULLETIN_ADD_MANAGER_CONFIRMATION')
            BoardTab:TryEvictResident(11)
            ConfirmPopup('HOUSING_BULLETIN_EVICT_CONFIRMATION')
            assert(BoardRow('Bran'), 'the row stays until the reply')
        "#,
        )
        .unwrap();
        env.process_timers().unwrap();
        env.exec(
            r#"
            assert(BoardRow('Ada').NameFrame.RankIcon:IsShown(), 'a manager has the rank icon')
            assert(not BoardRow('Bran'), 'the evicted resident has no row')
        "#,
        )
        .unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn housing_market_shop_tracks_supplied_featured_availability() {
    with_shipped_retail_ui(|env| {
        crate::common::housing_market::supply_chair_and_lamp(env);
        env.set_server_mirrored_cvar("bpayStoreEnable", "1")
            .unwrap();
        env.exec(
            r#"
            assert(C_AddOns.IsAddOnLoaded('Blizzard_HousingEventHandler'))
            A_Admin.SetHousingMarketShopEnabled(true)
            for _, case in ipairs({{'[5001]', true, 1}, {'[]', false, 0}, {'[77001]', true, 0}}) do
                A_Admin.SetHousingFeaturedBundleIDs(case[1])
                assert(#C_HousingCatalog.GetFeaturedBundles() == case[3])
                assert(HousingFramesUtil.IsHousingMarketShopAvailable() == case[2],
                       'market shop gate must reflect raw featured collection')
            end
            A_Admin.SetHousingMarketShopEnabled(false)
            assert(not HousingFramesUtil.IsHousingMarketShopAvailable())
        "#,
        )
        .unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn exterior_hide_decor_checkbox_tracks_visibility_changes() {
    with_shipped_retail_ui(|env| {
        env.exec(
            r#"
            local mode = Enum.HouseEditorMode.ExteriorCustomization
            A_Admin.SetHouseEditorStatus(true, Enum.HousingResult.Success, mode)
            A_Admin.SetHouseEditorModeAvailability(mode, Enum.HousingResult.Success)
            HousingFramesUtil.ToggleHouseEditor()
            A_Admin.CompleteHouseEditorModeChange(Enum.HousingResult.Success)
            local frame = HouseEditorFrame.ExteriorCustomizationModeFrame
            local button = frame.CoreOptionsPanel.HideDecorButton.Button
            assert(frame:IsVisible() and button:IsVisible(), 'exterior option unavailable')
            for _, hidden in ipairs({true, false, true}) do
                C_HouseExterior.SetExteriorDecorHidden(hidden)
                assert(button:GetChecked() == hidden, 'visibility event not reflected by checkbox')
            end
            button:Click()
            assert(not C_HouseExterior.IsExteriorDecorHidden())
            button:Click()
            assert(C_HouseExterior.IsExteriorDecorHidden())
        "#,
        )
        .unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn runeforge_modes_initialize_currency_and_missing_items() {
    with_shipped_retail_ui(|env| {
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
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn inspect_talents_button_follows_supplied_valid_reply() {
    with_shipped_retail_ui(|env| {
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
    });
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
    with_shipped_retail_ui(|env| {
        env.exec(SOULBIND_VIEW).unwrap();
    });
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
    with_shipped_retail_ui(|env| {
        env.exec(RUNEFORGE_CLASSIFICATION_ROUTES).unwrap();
    });
}

const COMMODITY_BUY: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.ClearAuctionBrowseResults()
    A_Admin.ClearAuctionCommoditySearchResults()
    A_Admin.ClearBags()
    A_Admin.SetMoney(1000000)
    A_Admin.AddAuctionBrowseResult(14342, 0, 97, 10, false)
    A_Admin.AddAuctionCommoditySearchResult(14342, 2, 300, 301, 'HighSeller')
    A_Admin.AddAuctionCommoditySearchResult(14342, 3, 100, 302, 'LowSeller')
    A_Admin.AddAuctionCommoditySearchResult(14342, 5, 200, 303, 'MidSeller')
    ShowAuctionHouseFrame()
    local auction = AuctionHouseFrame
    auction.SearchBar.SearchBox:SetText('Mooncloth')
    auction.SearchBar.SearchButton:Click()
    A_Admin.AdvanceTime(0.5)
    local scroll = auction.BrowseResultsFrame.ItemList.ScrollBox
    local row = assert(scroll:FindFrameByPredicate(function(_, index) return index == 1 end), 'Mooncloth browse row')
    local buy = auction.CommoditiesBuyFrame.BuyDisplay
    local initialPrice
    hooksecurefunc(buy, 'SetPrice', function(_, unit, total)
        if total > 0 and not initialPrice then
            initialPrice = {unit, total}
        end
    end)
    row:Click()
    assert(buy:IsVisible() and buy:GetItemID() == 14342, 'Mooncloth buy panel')
    assert(buy:GetQuantitySelected() == 1, 'initial quantity')
    assert(initialPrice and initialPrice[1] == 97 and initialPrice[2] == 97, 'preview uses the browse minimum')
    A_Admin.AdvanceTime(0.5)
    assert(buy.UnitPrice:GetAmount() == 100 and buy.TotalPrice:GetAmount() == 100, 'loaded one-unit price')
    local lots = auction.CommoditiesBuyFrame.ItemList.ScrollBox
    local dialog = auction.BuyDialog
    local quote
    dialog:HookScript('OnEvent', function(_, event, ...)
        if event == 'COMMODITY_PRICE_UPDATED' then quote = {n = select('#', ...), ...} end
    end)
    for _, case in ipairs({{2, 8, 1300}, {1, 2, 600}}) do
        local rowIndex, quantity, total = unpack(case)
        local lot = assert(lots:FindFrameByPredicate(function(_, index) return index == rowIndex end), 'commodity lot')
        lot:Click('LeftButton')
        local unitPrice = math.ceil(total / quantity)
        assert(buy:GetQuantitySelected() == quantity, 'lot click picks the cumulative quantity')
        assert(buy.UnitPrice:GetAmount() == unitPrice and buy.TotalPrice:GetAmount() == total,
            ('preview for %d units'):format(quantity))
        quote = nil
        buy.BuyButton:Click()
        A_Admin.AdvanceTime(0.5)
        assert(dialog.BuyNowButton:IsVisible() and dialog.BuyNowButton:IsEnabled(), 'quote enables Buy Now')
        assert(dialog.PriceFrame:GetAmount() == total, 'quoted total')
        assert(quote and quote.n == 2 and quote[1] == unitPrice and quote[2] == total, 'price event amounts')
        local money = GetMoney()
        local stock = C_AuctionHouse.GetCommoditySearchResultsQuantity(14342)
        dialog.BuyNowButton:Click()
        A_Admin.AdvanceTime(0.5)
        assert(not dialog:IsShown(), 'purchase closes the original dialog')
        assert(GetMoney() == money - total, 'purchase charges the quoted total')
        assert(C_AuctionHouse.GetCommoditySearchResultsQuantity(14342) == stock - quantity, 'purchase removes stock')
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn retail_commodity_dialog_confirms_two_quantities() {
    with_shipped_retail_ui(|env| {
        env.exec(COMMODITY_BUY).unwrap();
    });
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_commodity_dialog_confirms_two_quantities() {
    crate::common::forever_game_env()
        .exec(COMMODITY_BUY)
        .unwrap();
}

const RAID_SELF_AURAS: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetPartySize(4)
    C_PartyInfo.ConvertToRaid()
    A_Admin.FireEvent('GROUP_ROSTER_UPDATE')
    local member = CompactRaidGroup1Member1
    assert(member:IsVisible() and UnitIsUnit('player', member.unit), 'original raid row is the player')
    local function visibleDebuff(icon)
        for _, child in ipairs({member:GetChildren()}) do
            if child:IsVisible() and child.Icon and child.Icon:IsVisible() and child.DebuffBorder
                and child.DebuffBorder:IsVisible() and child.Icon:GetTexture() == icon then return true end
        end
        return false
    end
    for _, case in ipairs({{589, 'Shadow Word: Pain', 136207}, {172, 'Corruption', 136118}}) do
        local spell, name, icon = unpack(case)
        assert(not visibleDebuff(icon), 'fixture must start without the supplied icon')
        A_Admin.AddDebuff(spell, name, icon, 30, 1, 'Magic')
        A_Admin.FireEvent('UNIT_AURA', member.unit, {isFullUpdate = true})
        A_Admin.AdvanceTime(0.5)
        assert(visibleDebuff(icon), ('raid row did not paint spell %d'):format(spell))
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn retail_compact_raid_self_alias_paints_player_auras() {
    with_shipped_retail_ui(|env| {
        env.exec(RAID_SELF_AURAS).unwrap();
    });
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_compact_raid_self_alias_paints_player_auras() {
    crate::common::forever_game_env()
        .exec(RAID_SELF_AURAS)
        .unwrap();
}

#[cfg(feature = "client-retail")]
const RETAIL_BULK_CRAFT: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 4, 2840, 4)
    ToggleProfessionsBook()
    PrimaryProfession1SpellButtonBottom:Click()
    -- The page opens with the newest expansion line; these recipes are Classic ones.
    ProfessionsFrame:SetProfessionInfo(C_TradeSkillUI.GetProfessionInfoBySkillLineID(2477))
    A_Admin.AdvanceTime(0.5)
    local page = ProfessionsFrame.CraftingPage
    assert(page:IsVisible())
    page:SelectRecipe(C_TradeSkillUI.GetRecipeInfo(2662))
    assert(page.SchematicForm:GetRecipeInfo().recipeID == 2662, 'Copper Chain Pants')
    for _, case in ipairs({{4, 1}, {28, 7}}) do
        A_Admin.AddBagItem(0, 4, 2840, case[1])
        A_Admin.FireEvent('BAG_UPDATE_DELAYED')
        A_Admin.AdvanceTime(0.5)
        assert(page.CreateAllButton:IsVisible() and page.CreateMultipleInputBox:IsVisible(), 'bulk controls hidden')
        local text = page.CreateAllButton:GetText()
        assert(text:find('[' .. case[2] .. ']', 1, true), text)
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn retail_professions_show_bulk_controls_for_two_reagent_counts() {
    with_shipped_retail_ui(|env| {
        env.exec(RETAIL_BULK_CRAFT).unwrap();
    });
}

#[cfg(feature = "client-retail")]
const RETAIL_RUNES: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.UnequipItem(1)
    assert(RuneFrame:IsVisible() and #RuneFrame.Runes == 6, 'original Death Knight rune bar')
    assert(type(GetRuneCooldown) == 'function', 'GetRuneCooldown is missing')
    local states = RuneButtonMixin.VisualState
    for _, rune in ipairs(RuneFrame.Runes) do assert(rune.visualState == states.Ready) end
    local events = {}
    RuneFrame:HookScript('OnEvent', function(_, event, slot, added)
        if event == 'RUNE_POWER_UPDATE' then events[#events + 1] = {slot, added} end
    end)
    A_Admin.SpendRune(1, 4)
    A_Admin.SpendRune(2, 7)
    A_Admin.SpendRune(3, 7)
    A_Admin.SpendRune(4, 7)
    local start, duration = GetRuneCooldown(1)
    local waitingStart, _, waitingReady = GetRuneCooldown(4)
    assert(math.abs(duration - 4 / (1 + GetHaste() / 100)) < 0.001, 'recharge uses supplied base and haste')
    assert(not waitingReady and waitingStart == start + duration, 'fourth rune waits for the first lane')
    assert(RuneFrame.Runes[1].visualState ~= states.Ready and RuneFrame.Runes[2].visualState ~= states.Ready, 'spend dims runes')
    assert(events[1][1] == 1 and events[1][2] == false and events[4][1] == 4, 'spend event payload')
    A_Admin.AdvanceTime(duration + 0.01)
    assert(RuneFrame.Runes[1].visualState == states.Ready and RuneFrame.Runes[2].visualState ~= states.Ready, 'first rune recovers')
    assert(events[5][1] == 1 and events[5][2] == true, 'ready event payload')
    A_Admin.AdvanceTime(7)
    assert(RuneFrame.Runes[2].visualState == states.Ready and RuneFrame.Runes[4].visualState == states.Ready,
        'parallel and queued runes recover')
    local haste = GetHaste()
    A_Admin.EquipItem(1, 221125)
    local changedHaste = GetHaste()
    assert(changedHaste ~= haste, 'equipment must change the modeled haste')
    A_Admin.SpendRune(1, 4)
    local _, changedDuration = GetRuneCooldown(1)
    assert(math.abs(changedDuration - 4 / (1 + changedHaste / 100)) < 0.000001, 'new gear changes recharge')
    assert(math.abs(changedDuration - duration) > 0.000001)
    assert(RuneFrame.Runes[1].visualState ~= states.Ready)
    A_Admin.AdvanceTime(changedDuration + 0.01)
    assert(RuneFrame.Runes[1].visualState == states.Ready)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn retail_rune_frame_follows_two_recharge_deadlines() {
    let env = crate::common::blizzard_addon_harness::new_blizzard_addon_env(
        &crate::common::blizzard_ui_dir(),
    );
    env.exec("A_Admin.SetPlayerClass(6)").unwrap();
    crate::common::load_game_startup_inventory(&env);
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.exec(RETAIL_RUNES).unwrap();
}

#[cfg(feature = "client-retail")]
const RETAIL_LOOT_ROLL_CLOSE: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.StartLootRoll(71, 30000, 'First', 'Interface\\Icons\\INV_Misc_Rune_01', 1, 1)
    A_Admin.StartLootRoll(72, 40000, 'Second', 'Interface\\Icons\\INV_Misc_Rune_01', 1, 1)
    A_Admin.AdvanceTime(1)
    assert(GroupLootFrame1:IsVisible() and GroupLootFrame2:IsVisible(), 'both original rolls are open')
    assert(GroupLootFrame1.Timer:GetValue() == 29000 and GroupLootFrame2.Timer:GetValue() == 39000)
    A_Admin.EndLootRoll(72)
    assert(GroupLootFrame1:IsVisible() and not GroupLootFrame2:IsShown(), 'explicit end closes only its roll')
    A_Admin.AdvanceTime(29)
    assert(not GroupLootFrame1:IsShown(), 'deadline closes its original roll frame')
"#;

#[cfg(feature = "client-retail")]
#[test]
fn retail_loot_roll_dialog_closes_on_end_and_expiry() {
    with_shipped_retail_ui(|env| {
        env.exec(RETAIL_LOOT_ROLL_CLOSE).unwrap();
    });
}

#[cfg(feature = "client-retail")]
const RETAIL_STANCES: &str = r#"
    for _, case in ipairs({{1, 386164}, {11, 768}, {2, 465}}) do
        A_Admin.SetPlayerClass(case[1])
        assert(StanceButton1:IsVisible(), 'first form paints on the original stance bar')
        local button = StanceButton1
        assert(button.spellID == case[2], 'class must paint its own form: got '..tostring(button.spellID))
        assert(button.icon:IsVisible() and button.icon:GetTexture(), 'original stance icon paints')
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn retail_stance_bar_selects_class_forms() {
    with_shipped_retail_ui(|env| {
        env.exec(RETAIL_STANCES).unwrap();
    });
}

#[cfg(feature = "client-retail")]
const RETAIL_READY_CHECK: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetPartySize(2)
    A_Admin.SetPartyMember(1, 'Thrynn', 2, 20)
    A_Admin.SetPartyLeader(0)
    for _, elapsed in ipairs({8, 19}) do
        C_PartyInfo.DoReadyCheck()
        local duration = GetReadyCheckTimeLeft()
        A_Admin.FireEvent('READY_CHECK', 'party1', duration)
        assert(ReadyCheckListenerFrame:IsVisible() and ReadyCheckFrameYesButton:IsVisible())
        A_Admin.AdvanceTime(elapsed)
        assert(ReadyCheckListenerFrame:IsVisible() and GetReadyCheckTimeLeft() == duration - elapsed)
        A_Admin.AdvanceTime(duration - elapsed)
        assert(not ReadyCheckFrame:IsShown() and GetReadyCheckTimeLeft() == 0)
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn retail_ready_check_prompt_closes_at_the_deadline() {
    with_shipped_retail_ui(|env| {
        env.exec(RETAIL_READY_CHECK).unwrap();
    });
}

#[cfg(feature = "client-retail")]
const RETAIL_KEYBIND_ROW: &str = r#"
    A_Admin.SetManualClock(100)
    local function findCategory(categories)
        for _, category in ipairs(categories) do
            if category:GetName() == 'Keybindings' then return category end
            local child = category.subcategories and findCategory(category.subcategories)
            if child then return child end
        end
    end
    local function findChild(frame, matches)
        if matches(frame) then return frame end
        for _, child in ipairs({frame:GetChildren()}) do
            local result = findChild(child, matches)
            if result then return result end
        end
    end
    SettingsPanel:Open()
    SettingsPanel:SelectCategory(assert(findCategory(SettingsPanel:GetAllCategories())), true)
    local header = assert(findChild(SettingsPanel, function(frame)
        return frame:IsVisible() and frame.Button and frame.Button.Text
            and frame.Button.Text:GetText() == 'Interface Panel'
    end))
    header.Button:Click('LeftButton')
    local row = assert(findChild(SettingsPanel, function(frame)
        return frame.Button1 and frame.Button1:IsVisible() and frame.Button1:GetText() == 'BACKSPACE'
    end))
    for _, key in ipairs({'F7', 'SHIFT-F7'}) do
        row.Button1:Click('LeftButton')
        assert(KeybindListener:IsListening())
        KeybindListener:GetScript('OnKeyDown')(KeybindListener, 'LSHIFT')
        assert(KeybindListener:IsListening(), 'a modifier alone is no binding')
        KeybindListener:GetScript('OnKeyDown')(KeybindListener, key)
        A_Admin.AdvanceTime(0)
        assert(GetBindingKey('TOGGLEBACKPACK') == key)
        assert(row.Button1:IsVisible() and row.Button1:GetText() == GetBindingText(key))
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn retail_settings_binding_row_refreshes_twice() {
    with_shipped_retail_ui(|env| {
        env.exec(RETAIL_KEYBIND_ROW).unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn original_soulbind_socket_transactions_and_links() {
    let env = retail_visible_ui_env(true);
    env.exec(include_str!("fixtures/soulbind_socket_snapshot.lua"))
        .unwrap();
    env.exec(include_str!("fixtures/soulbind_socket_transactions.lua"))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_soulbind_socket_transactions_and_links() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(include_str!("fixtures/soulbind_socket_snapshot.lua"))
        .unwrap();
    env.exec(include_str!("fixtures/soulbind_socket_forever.lua"))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_soulbind_viewer_uses_supplied_state() {
    let env = soulbind_selection_env();
    env.exec(include_str!("fixtures/soulbind_socket_snapshot.lua"))
        .unwrap();
    env.exec(include_str!("fixtures/soulbind_viewer_forever.lua"))
        .unwrap();
    for other_active in [false, true] {
        env.exec("SoulbindViewer:OpenSoulbind(1)").unwrap();
        let soulbind: i32 = env
            .eval("return Enum.PlayerInteractionType.Soulbind")
            .unwrap();
        let other: i32 = env
            .eval("return Enum.PlayerInteractionType.Merchant")
            .unwrap();
        {
            let mut sim = env.state().borrow_mut();
            sim.active_player_interactions.insert(soulbind);
            if other_active {
                sim.active_player_interactions.insert(other);
            }
        }
        env.exec("SoulbindViewer:Hide()").unwrap();
        let sim = env.state().borrow();
        assert!(!sim.active_player_interactions.contains(&soulbind));
        assert_eq!(
            sim.active_player_interactions.contains(&other),
            other_active
        );
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn soulbind_selection_env() -> WowLuaEnv {
    #[cfg(feature = "client-retail")]
    return retail_visible_ui_env(true);
    #[cfg(feature = "client-wowforever")]
    {
        let env = crate::common::forever_game_env();
        env.exec(include_str!("fixtures/forever_kyrian_covenant.lua"))
            .unwrap();
        env
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_soulbind_activation_and_branch_selection() {
    let env = soulbind_selection_env();
    env.exec(include_str!("fixtures/soulbind_selection_snapshot.lua"))
        .unwrap();
    env.exec(include_str!("fixtures/soulbind_selection_routes.lua"))
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_soulbind_collection_socket_lookup() {
    let env = soulbind_selection_env();
    env.exec(include_str!("fixtures/soulbind_selection_snapshot.lua"))
        .unwrap();
    env.exec(include_str!("fixtures/soulbind_collection_routes.lua"))
        .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_ui32_cooldown() {
    let env = retail_visible_ui_env(true);
    env.exec(include_str!("fixtures/ui32_cooldown.lua"))
        .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_ui32_soulbind() {
    let env = retail_visible_ui_env(true);
    env.exec(include_str!("fixtures/soulbind_socket_snapshot.lua"))
        .unwrap();
    env.exec(include_str!("fixtures/ui32_soulbind.lua"))
        .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_ui32_toy() {
    let env = retail_visible_ui_env(true);
    env.exec(include_str!("fixtures/ui32_toy.lua")).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_ui32_achievement() {
    for id in [948, 1017] {
        let env = retail_visible_ui_env(true);
        let route = include_str!("fixtures/ui32_achievement.lua");
        env.exec(&format!("local id = {id}\n{route}")).unwrap();
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_ui32_guild() {
    let env = retail_visible_ui_env(true);
    env.exec(include_str!("fixtures/ui32_guild.lua")).unwrap();
}

#[test]
fn original_runeforge_catalog_and_quotes() {
    let env = soulbind_selection_env();
    env.exec(include_str!("fixtures/runeforge_catalog_quotes.lua"))
        .unwrap();
}

#[test]
fn original_runeforge_availability() {
    let env = soulbind_selection_env();
    env.exec(include_str!("fixtures/runeforge_availability.lua"))
        .unwrap();
}

#[test]
fn original_combine_bags_checkbox_changes_container_mode() {
    let env = crate::common::panel_fixtures::setup_env();
    #[cfg(feature = "client-wowforever")]
    env.exec(
        r#"
        function presetBagCategory()
            for _, category in ipairs(SettingsPanel:GetAllCategories()) do
                if category:GetName() == PRESET_LABEL then return category:GetID() end
            end
            error('missing original Preset category')
        end
    "#,
    )
    .unwrap();
    env.exec(COMBINE_BAGS_CHECKBOX).unwrap();
}

const COMBINE_BAGS_CHECKBOX: &str = r#"
        local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
        if popup then popup:GetButton2():Click() end
        A_Admin.SetManualClock(100)
        for _, combined in ipairs({true, false}) do
            SettingsPanel:Open()
            if presetBagCategory then Settings.OpenToCategory(presetBagCategory()) end
            A_Admin.AdvanceTime(.4)
            local c, f = nil, EnumerateFrames()
            while f do
                if f:IsVisible() and f.Checkbox and f.Checkbox:IsVisible() and f.Text and f.Text.GetText and f.Text:GetText() == USE_COMBINED_BAGS_TEXT then c = f.Checkbox; break end
                f = EnumerateFrames(f)
            end
            assert(c and c:IsEnabled())
            if c:GetChecked() == combined then c:Click(); A_Admin.AdvanceTime(.3) end
            c:Click(); A_Admin.AdvanceTime(.3)
            assert(c:GetChecked() == combined)
            SettingsPanel:ExitWithCommit(true); A_Admin.AdvanceTime(.4)
            CloseAllBags(); OpenAllBags(); A_Admin.AdvanceTime(.4)
            assert(ContainerFrameSettingsManager:IsUsingCombinedBags() == combined)
            assert(ContainerFrameCombinedBags:IsVisible() == combined)
            CloseAllBags()
        end
    "#;

#[cfg(feature = "client-retail")]
#[test]
fn original_customer_recipe_rows_open_order_form() {
    let env = retail_visible_ui_env(true);
    env.state()
        .borrow_mut()
        .crafting
        .reagents
        .order_posting_fees
        .extend([((46625, 0, 2), 12500), ((46644, 0, 2), 64000)]);
    env.exec(CUSTOMER_RECIPE_ROWS).unwrap();
}

#[cfg(feature = "client-retail")]
const CUSTOMER_RECIPE_ROWS: &str = r#"
        local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
        if popup then popup:GetButton2():Click() end
        A_Admin.SetManualClock(100)
        ShowProfessionsCustomerOrdersFrame(); A_Admin.AdvanceTime(.4)
        local frame = ProfessionsCustomerOrdersFrame
        local function row(text)
            local f = EnumerateFrames()
            while f do
                if f:IsVisible() and f:IsObjectType('Button') then
                    if f:GetText() == text then return f end
                    for _, r in ipairs({f:GetRegions()}) do if r:IsObjectType('FontString') and r:GetText() == text then return f end end
                end
                f = EnumerateFrames(f)
            end
        end
        assert(row('Weapons')):Click(); A_Admin.AdvanceTime(.4)
        for _, spell in ipairs({365729, 365730}) do
            frame.BrowseOrders.SearchBar.SearchButton:Click(); A_Admin.AdvanceTime(.4)
            local target
            for _, r in ipairs({frame.BrowseOrders.RecipeList.ScrollBox.ScrollTarget:GetChildren()}) do
                if r:IsVisible() and r.option and r.option.spellID == spell then target = r end
            end
            assert(target and target:IsEnabled()); target:Click(); A_Admin.AdvanceTime(.4)
            assert(frame.Form:IsVisible() and not frame.BrowseOrders:IsVisible(), 'order form must open')
            assert(frame.Form.order.spellID == spell and frame.Form.ProfessionText:GetText():find('Blacksmithing',1,true))
            frame.Form:SetOrderRecipient(Enum.CraftingOrderType.Public)
            frame.Form:SetDuration(Enum.CraftingOrderDuration.Long)
            assert(frame.Form.PaymentContainer.PostingFeeMoneyDisplayFrame:GetAmount() == (spell == 365729 and 12500 or 64000))
            frame.Form.BackButton:Click(); A_Admin.AdvanceTime(.4)
        end
    "#;

#[cfg(feature = "client-retail")]
#[test]
fn original_equipment_rows_drag_to_action_button() {
    let env = retail_visible_ui_env(true);
    env.exec(EQUIPMENT_ROWS_DRAG).unwrap();
}

#[cfg(feature = "client-retail")]
const EQUIPMENT_ROWS_DRAG: &str = r#"
        local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
        if popup then popup:GetButton2():Click() end
        A_Admin.SetManualClock(100); A_Admin.SetPlayerClass(8)
        ToggleCharacter('PaperDollFrame'); A_Admin.AdvanceTime(.4)
        PaperDollSidebarTab3:Click(); A_Admin.AdvanceTime(.4)
        local pane = PaperDollFrame.EquipmentManagerPane
        local a = ActionButton12
        for _, name in ipairs({'Audit Gear','Audit Travel'}) do
            local new
            for _, f in ipairs({pane.ScrollBox.ScrollTarget:GetChildren()}) do if f:IsVisible() and f:IsObjectType('Button') and not f.setID then new = f end end
            assert(new and new:IsEnabled()); new:Click(); A_Admin.AdvanceTime(.4)
            local editor = GearManagerPopupFrame
            editor.BorderBox.IconSelectorEditBox:SetText(name); A_Admin.AdvanceTime(.4)
            assert(editor.BorderBox.OkayButton:IsEnabled())
            editor.BorderBox.OkayButton:Click(); A_Admin.AdvanceTime(.4)
            assert(not editor:IsVisible(), "equipment editor still visible")
        end
        for _, name in ipairs({'Audit Gear','Audit Travel'}) do
            local id = C_EquipmentSet.GetEquipmentSetID(name)
            assert(id, "equipment set missing: "..name)
            local row
            for _, f in ipairs({pane.ScrollBox.ScrollTarget:GetChildren()}) do if f:IsVisible() and f.setID == id then row = f end end
            assert(row, "equipment row missing")
            PickupAction(a.action); ClearCursor()
            row:GetScript('OnDragStart')(row)
            assert(GetCursorInfo() == 'equipmentset')
            a:GetScript('OnReceiveDrag')(a); A_Admin.AdvanceTime(.4)
            assert(GetActionInfo(a.action) == 'equipmentset' and select(2,GetActionInfo(a.action)) == id)
            assert(GetCursorInfo() == nil and a.Name:GetText() == name)
            assert(a.icon:GetTexture() ~= nil)
        end
    "#;

fn item_consumer_env() -> WowLuaEnv {
    #[cfg(feature = "client-retail")]
    return retail_visible_ui_env(true);
    #[cfg(feature = "client-wowforever")]
    return crate::common::forever_game_env();
}

#[test]
fn original_item_context_filters() {
    let env = item_consumer_env();
    env.exec(include_str!("fixtures/item_context_filters.lua"))
        .unwrap();
}

#[test]
fn original_merchant_limited_currency() {
    let env = item_consumer_env();
    env.exec(r#"
        assert(debug.getinfo(MerchantFrame_GetLimitedCurrencyItemInfo, 'S').source:find('MerchantFrame.lua', 1, true))
        A_Admin.SetLimitedCurrencyItemInfo(6948, 'First token', 134400, 7, 40, 17)
        A_Admin.SetLimitedCurrencyItemInfo(159, 'Second token', 134414, 3, 24, 11)
        for _, case in ipairs({{6948, 'First token', 134400, 7, 40, 17}, {159, 'Second token', 134414, 3, 24, 11}}) do
            local info = MerchantFrame_GetLimitedCurrencyItemInfo('item:'..case[1])
            assert(info.name == case[2] and info.iconFileID == case[3])
            assert(info.quantity == case[4] and info.maxQuantity == case[5] and info.totalEarned == case[6])
        end
        assert(not MerchantFrame_GetLimitedCurrencyItemInfo('item:117'))
    "#).unwrap();
}

fn supply_item_reward(env: &WowLuaEnv, item_id: u32) {
    use wow_ui_sim::lua_api::state::{QuestLogEntry, QuestRewardItem, QuestScenario};
    let mut row = QuestLogEntry::new_supplied(90001, "Reward classification".into(), false);
    row.is_world_quest = true;
    row.reward_items = vec![QuestRewardItem {
        name: "Supplied reward".into(),
        texture: "Interface\\Icons\\INV_Misc_QuestionMark".into(),
        count: 1,
        quality: 1,
        is_usable: true,
        item_id: Some(item_id),
    }];
    env.supply_quest_scenario(QuestScenario {
        entries: vec![row],
        ..Default::default()
    })
    .unwrap();
}

#[test]
fn original_world_quest_item_reward_classifications() {
    let env = item_consumer_env();
    env.exec(
        r#"
        A_Admin.SetItemRewardClassification(6948, true, false)
        A_Admin.SetItemRewardClassification(159, false, true)
        A_Admin.SetItemRewardClassification(117, false, false)
    "#,
    )
    .unwrap();
    for (id, flag) in [
        (6948, "WORLD_QUEST_REWARD_TYPE_FLAG_ANIMA"),
        (159, "WORLD_QUEST_REWARD_TYPE_FLAG_ARTIFACT_POWER"),
        (117, "0"),
    ] {
        supply_item_reward(&env, id);
        env.exec(&format!(r#"
            assert(debug.getinfo(WorldMap_GetWorldQuestRewardType,'S').source:find('WorldMapFrame.lua',1,true))
            local ok, flags = WorldMap_GetWorldQuestRewardType(90001)
            assert(ok and flags == {flag}, tostring(flags))
        "#)).unwrap();
    }
}

#[test]
fn original_item_confirmation_dialogs() {
    let env = item_consumer_env();
    env.exec(
        "A_Admin.ClearBags(); A_Admin.AddBagItem(0, 1, 6948, 1); A_Admin.AddBagItem(0, 2, 159, 1)",
    )
    .unwrap();
    use wow_ui_sim::c_api::item_spell::item_confirmations::ConfirmationKind::*;
    for (kind, api, dialog) in [
        (BindAction, "ActionBindsItem", "ACTION_WILL_BIND_ITEM"),
        (BindEnchant, "BindEnchant", "BIND_ENCHANT"),
        (ReplaceEnchant, "ReplaceEnchant", "REPLACE_ENCHANT"),
        (
            ReplaceTradeEnchant,
            "ReplaceTradeEnchant",
            "TRADE_REPLACE_ENCHANT",
        ),
        (
            ReplaceTradeskillEnchant,
            "ReplaceTradeskillEnchant",
            "REPLACE_TRADESKILL_ENCHANT",
        ),
    ] {
        assert_confirmation_dialog(&env, kind, api, dialog);
    }
}

fn assert_confirmation_dialog(
    env: &WowLuaEnv,
    kind: wow_ui_sim::c_api::item_spell::item_confirmations::ConfirmationKind,
    api: &str,
    dialog: &str,
) {
    use wow_ui_sim::c_api::item_spell::item_confirmations::{ConfirmationKind, ConfirmationTarget};
    for (slot, spell) in [(1, 1719), (2, 20154)] {
        let target = if kind == ConfirmationKind::ReplaceTradeEnchant {
            format!("'trade-target-{slot}'")
        } else {
            format!("ItemLocation:CreateFromBagAndSlot(0,{slot})")
        };
        env.exec(&format!(
            "A_Admin.SetPendingItemConfirmation('{api}', {target}, {spell})"
        ))
        .unwrap();
        let pending = env
            .state()
            .borrow()
            .item_confirmations
            .pending
            .clone()
            .unwrap();
        assert_eq!(pending.kind, kind);
        assert_eq!(pending.spell_id, Some(spell));
        assert_eq!(
            pending.target,
            if kind == ConfirmationKind::ReplaceTradeEnchant {
                ConfirmationTarget::Trade(format!("trade-target-{slot}"))
            } else {
                ConfirmationTarget::Owned(
                    env.state().borrow().bag_items[&(0, slot)]
                        .owned_identity
                        .unwrap(),
                )
            }
        );
        let previous = env.state().borrow().item_confirmations.submitted.len();
        env.exec(&format!(
            r#"
            local callback = StaticPopupDialogs['{dialog}'].OnAccept
            assert(debug.getinfo(callback, 'S').source:find('GameDialogDefs.lua', 1, true))
            callback(nil, nil); callback(nil, nil)
        "#
        ))
        .unwrap();
        let sim = env.state().borrow();
        assert!(sim.item_confirmations.pending.is_none());
        assert_eq!(sim.item_confirmations.submitted.len(), previous + 1);
        assert_eq!(sim.item_confirmations.submitted.last(), Some(&pending));
    }
}

#[test]
fn original_world_quest_currency_dependency() {
    use wow_ui_sim::lua_api::state::{QuestLogEntry, QuestRewardCurrency, QuestScenario};
    let env = item_consumer_env();
    for (id, flag) in [
        (2003, "WORLD_QUEST_REWARD_TYPE_FLAG_RESOURCES"),
        (1553, "WORLD_QUEST_REWARD_TYPE_FLAG_ARTIFACT_POWER"),
    ] {
        let mut row = QuestLogEntry::new_supplied(90001, "Currency reward".into(), false);
        row.is_world_quest = true;
        row.currency_rewards = vec![QuestRewardCurrency {
            currency_id: id,
            name: "Supplied currency".into(),
            texture: String::new(),
            total_reward_amount: 9,
            base_reward_amount: Some(9),
        }];
        env.supply_quest_scenario(QuestScenario {
            entries: vec![row],
            ..Default::default()
        })
        .unwrap();
        env.exec(&format!("local ok, flags = WorldMap_GetWorldQuestRewardType(90001); assert(ok and flags == {flag}, tostring(flags))")).unwrap();
    }
}

#[test]
fn profession_operation_estimates_reach_original_form() {
    let env = item_consumer_env();
    env.exec(include_str!("fixtures/profession_operation_estimates.lua"))
        .unwrap();
}

#[test]
fn profession_respec_dialog_tracks_request_and_npc() {
    let env = item_consumer_env();
    env.exec(include_str!("fixtures/profession_respec_dialog.lua"))
        .unwrap();
}

#[test]
fn profession_order_controls_follow_supplied_state() {
    let env = item_consumer_env();
    env.exec(include_str!("fixtures/profession_order_controls.lua"))
        .unwrap();
}

#[test]
fn profession_recraft_item_context_matches_eligible_items() {
    let env = item_consumer_env();
    env.exec(include_str!("fixtures/profession_recraft_context.lua"))
        .unwrap();
}

#[test]
fn profession_recraft_transition_opens_distinct_recipes() {
    let env = item_consumer_env();
    env.exec(include_str!("fixtures/profession_recipe_open.lua"))
        .unwrap();
}

#[test]
fn original_commentator_scoreboard_and_nameplate() {
    #[cfg(feature = "client-retail")]
    let env = retail_visible_ui_env(true);
    #[cfg(feature = "client-wowforever")]
    let env = crate::common::forever_game_env();
    env.exec(&format!(
        "local forever = {}\n{}",
        cfg!(feature = "client-wowforever"),
        include_str!("fixtures/commentator_scoreboard_and_nameplate.lua")
    ))
    .unwrap();
}

#[cfg(feature = "client-retail")]
const PROFESSION_SLOT_HOVER: &str = r#"
    local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if pop then pop:GetButton2():Click() end
    A_Admin.SetManualClock(100)
    A_Admin.EquipItem(20,238018)
    ToggleProfessionsBook(); PrimaryProfession1SpellButtonBottom:Click(); A_Admin.AdvanceTime(.4)
    local page = ProfessionsFrame.CraftingPage
    local function hover(f)
        assert(f:IsVisible())
        GameTooltip:Hide(); A_Admin.SetMouseOverFrame(f); f:GetScript('OnEnter')(f)
        assert(GameTooltip:IsVisible())
        return GameTooltip:GetLeftLine(1):GetText()
    end
    assert(hover(page.Prof0ToolSlot)=='Sun-Blessed Blacksmith\'s Hammer', 'hammer control')
    local f = page[ACCESSORY]
    assert(f:GetID()==SLOT)
    assert(hover(f)==PROF0GEAR0SLOT, 'empty profession accessory title')
    assert(GetInventoryItemID('player',SLOT)==nil and GetInventoryItemTexture('player',SLOT)==nil)
    local bag = _G['CharacterBag'..(SLOT-21)..'Slot']
    local bagSlot = C_Container.ContainerIDToInventoryID(SLOT-20)
    assert(bagSlot==bag:GetID() and bagSlot~=SLOT)
    assert(GetInventoryItemID('player',bagSlot)==21841)
    assert(C_Container.GetBagName(SLOT-20)=='Netherweave Bag')
    assert(hover(bag):find('Netherweave Bag',1,true), 'actual bag tooltip')
"#;

#[cfg(feature = "client-retail")]
fn check_profession_slot(slot: i32, accessory: &str) {
    with_shipped_retail_ui(|env| {
        env.exec(&format!(
            "local SLOT, ACCESSORY = {slot}, '{accessory}'\n{PROFESSION_SLOT_HOVER}"
        ))
        .unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn first_profession_accessory_does_not_show_backpack_bag() {
    check_profession_slot(21, "Prof0Gear0Slot");
}

#[cfg(feature = "client-retail")]
#[test]
fn second_profession_accessory_does_not_show_backpack_bag() {
    check_profession_slot(22, "Prof0Gear1Slot");
}

#[cfg(feature = "client-retail")]
const ACHIEVEMENT_CATEGORY_HOVER: &str = r#"
    local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if pop then pop:GetButton2():Click() end
    A_Admin.SetManualClock(100)
    A_Admin.SetAchievementEarned(ID,EARNED)
    ToggleAchievementFrame(); A_Admin.AdvanceTime(.4)
    local function hover(name)
        local f = EnumerateFrames()
        while f do
            if f:IsVisible() and f.name==name and f.showTooltipFunc and f:GetScript('OnEnter') then
                GameTooltip:Hide(); A_Admin.SetMouseOverFrame(f); f:GetScript('OnEnter')(f)
                assert(GameTooltip:IsVisible())
                assert(GameTooltip:GetLeftLine(1):GetText()==name)
                return f
            end
            f=EnumerateFrames(f)
        end
        error('category not visible: '..name)
    end
    local f = hover(CATEGORY)
    assert(f.numCompletedText==EXPECTED)
    local found = false
    for i=1,12 do
        local row = _G['AchievementFrameSummaryCategoriesCategory'..i]
        if row:IsShown() and row.Label:GetText()==CATEGORY then
            assert(row.Text:GetText()==EXPECTED, 'summary progress control'); found=true
        end
    end
    assert(found, 'summary row missing')
    local title = GameTooltip:GetLeftLine(1)
    local blank = GameTooltip:GetLeftLine(2)
    local count=0
    for bar in GameTooltip.statusBarPool:EnumerateActive() do
        count=count+1
        assert(bar:IsVisible() and bar.Text:GetText()==EXPECTED)
        assert(bar:GetTop()<=title:GetBottom(), 'category status bar overlaps title')
        assert(blank:GetTop()<=title:GetBottom(), 'blank row overlaps title')
    end
    assert(count==1)
    hover('Feats of Strength')
    local body = GameTooltip:GetLeftLine(2)
    assert(body:GetText()==FEAT_OF_STRENGTH_DESCRIPTION)
    assert(body:GetTop()<=GameTooltip:GetLeftLine(1):GetBottom(), 'wrapped body overlaps title')
"#;

#[cfg(feature = "client-retail")]
fn check_achievement_category(input: &str) {
    with_shipped_retail_ui(|env| {
        env.exec(&format!("{input}\n{ACHIEVEMENT_CATEGORY_HOVER}"))
            .unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn characters_hover_embeds_progress_below_title() {
    check_achievement_category("local ID,EARNED,CATEGORY,EXPECTED=7,true,'Characters','2/7'");
}

#[cfg(feature = "client-retail")]
#[test]
fn professions_hover_embeds_progress_below_title() {
    check_achievement_category("local ID,EARNED,CATEGORY,EXPECTED=116,false,'Professions','0/1'");
}

#[test]
fn backpack_hover_displays_selected_socket_rows() {
    let env = item_consumer_env();
    #[cfg(feature = "client-retail")]
    let items = "local items = {211993, 221125}; local retail = true";
    #[cfg(feature = "client-wowforever")]
    let items = "local items = {19168, 17193}; local retail = false";
    env.exec(&format!("{items}\n{BACKPACK_SOCKET_HOVER}"))
        .unwrap();
}

#[cfg(all(feature = "client-wowforever", feature = "gui"))]
#[test]
fn forever_backpack_hover_renders_socket_texture_rows() {
    let env = item_consumer_env();
    for (index, colors) in [(1, vec!["Blue", "Red"]), (2, vec!["Yellow"])] {
        for inventory in [true, false] {
            let initialize_clock = index == 1 && inventory;
            let input = format!(
                "local items={{19168,17193}}; local retail=false; local selected={index}; local inventoryOnly={inventory}; local keepClock={}",
                !initialize_clock
            );
            env.exec(&format!("{input}\n{BACKPACK_SOCKET_HOVER}"))
                .unwrap();
            assert_eq!(
                rendered_socket_colors(&env),
                colors,
                "item {index}, inventory {inventory}"
            );
            env.exec("GameTooltip:Hide()").unwrap();
            assert!(rendered_socket_colors(&env).is_empty());
        }
    }
}

#[cfg(all(feature = "client-wowforever", feature = "gui"))]
fn rendered_socket_colors(env: &WowLuaEnv) -> Vec<String> {
    use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
    let mut sim = env.state().borrow_mut();
    sim.ensure_layout_rects();
    let buckets = sim.get_strata_buckets().expect("render buckets").clone();
    let screen = (sim.screen_width, sim.screen_height);
    let batch = build_quad_batch_for_registry(
        RegistryQuadBatchParams::new(&sim.widgets, screen, &buckets).root_name(Some("GameTooltip")),
    );
    let mut colors: Vec<_> = batch
        .texture_requests
        .iter()
        .filter_map(|request| {
            request
                .path
                .strip_prefix("Interface\\ItemSocketingFrame\\UI-EmptySocket-")
                .map(str::to_owned)
        })
        .collect();
    colors.sort();
    colors
}

const BACKPACK_SOCKET_HOVER: &str = r#"
    local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if popup then popup:GetButton2():Click() end
    if not keepClock then A_Admin.SetManualClock(100) end
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0,5,items[1],1)
    A_Admin.AddBagItem(0,6,items[2],1)
    A_Admin.SetItemTooltipSocketProjection(0,5,{{socketType='Red'},{socketType='Blue'}})
    A_Admin.SetItemTooltipSocketProjection(0,6,{{socketType='Yellow'}})
    OpenAllBags(); A_Admin.AdvanceTime(.4)
    local function buttonFor(slot)
        local button = EnumerateFrames()
        while button do
            if button:IsVisible() and button.GetBagID and button.GetItemLocation
                and button:GetBagID()==0 and button:GetID()==slot then return button end
            button = EnumerateFrames(button)
        end
        error('missing visible backpack button '..slot)
    end
    local function checkTooltip(slot, id, colors)
        local data = assert(GameTooltip:GetPrimaryTooltipData())
        assert(data.id == id and data.guid == 'Item-0-'..slot..'-'..id)
        local rows = {}
        for _, line in ipairs(data.lines) do
            if line.type == Enum.TooltipDataLineType.GemSocket then
                rows[#rows+1] = line.socketType
            end
        end
        assert(table.concat(rows, ',') == table.concat(colors, ','), 'socket rows missing or wrong for slot '..slot)
    end
    local function checkSocketTextures(colors)
        local textures = {}
        local prefix = 'Interface\\ItemSocketingFrame\\UI-EmptySocket-'
        for _, region in ipairs({GameTooltip:GetRegions()}) do
            if region:IsObjectType('Texture') and region:IsShown() then
                local path = region:GetTextureFilePath()
                if path and path:sub(1,#prefix) == prefix then
                    assert(region:GetWidth()>0 and region:GetHeight()>0, 'empty texture geometry')
                    textures[path:sub(#prefix+1)] = true
                end
            end
        end
        for _, color in ipairs(colors) do
            assert(textures[color], 'missing '..color..' texture')
            textures[color] = nil
        end
        assert(next(textures) == nil, 'stale socket texture')
    end
    for index, colors in ipairs({{'Red','Blue'}, {'Yellow'}}) do
        if not selected or index == selected then
        local slot, id = index+4, items[index]
        local button = buttonFor(slot)
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        -- At the left edge both comparison tooltips fit beside it. Without that space stock
        -- TooltipComparisonManager calls SetAnchorType('ANCHOR_NONE'), which clears this point.
        GameTooltip:SetPoint('LEFT')
        GameTooltip:SetInventoryItemByID(id)
        assert(GameTooltip:IsVisible(), 'inventory socket tooltip hidden')
        assert(GameTooltip:GetPrimaryTooltipInfo().getterName == 'GetInventoryItemByID')
        checkTooltip(slot, id, colors)
        if retail then checkSocketTextures(colors) end
        if inventoryOnly then return end
        GameTooltip:Hide(); A_Admin.SetMouseOverFrame(button)
        button:GetScript('OnEnter')(button); A_Admin.AdvanceTime(.3)
        assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText() == C_Item.GetItemNameByID(id))
        assert(GameTooltip:GetPrimaryTooltipInfo().getterName == 'GetBagItem')
        checkTooltip(slot, id, colors)
        if retail then checkSocketTextures(colors) end
        if selected then return end
        GameTooltip:Hide()
        if retail then checkSocketTextures({}) end
        if retail then
            A_Admin.SetShiftKeyDown(true); assert(IsModifiedClick('EXPANDITEM'))
            button:Click('RightButton'); A_Admin.SetShiftKeyDown(false); A_Admin.AdvanceTime(.4)
            assert(ItemSocketingFrame:IsVisible() and C_ItemSocketInfo.GetNumSockets() == #colors)
            local shown = 0
            for _, socket in ipairs(ItemSocketingFrame.SocketingContainer.SocketFrames) do
                if socket:IsVisible() then shown = shown+1 end
            end
            assert(shown == #colors)
            for i, color in ipairs(colors) do assert(C_ItemSocketInfo.GetSocketTypes(i) == color) end
            HideUIPanel(ItemSocketingFrame); A_Admin.AdvanceTime(.3)
        end
        end
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn retail_housing_catalog_inserts_selected_decor_chat_link() {
    let env = retail_visible_ui_env(true);
    env.exec(SUPPLY_CHAT_LINK_ENTRIES)
        .expect("open supplied catalog entries");
    env.process_timers().expect("deliver house response");
    env.exec(CATALOG_CHAT_LINKS)
        .expect("original catalog chat link interaction");
}

#[cfg(feature = "client-retail")]
const SUPPLY_CHAT_LINK_ENTRIES: &str = r#"
    A_Admin.SetPlayerOwnedHouses({{plotID=101, houseName='North House', houseGUID='House-101'}})
    local function supply(id, name, icon, cost, count)
        A_Admin.SetHousingCatalogBaseEntry(string.format([[{
            "recordID":%d,"entryType":%d,"name":"%s","isUniqueTrophy":false,
            "totalNumStored":%d,"totalNumPlaced":0,"remainingRedeemable":0,
            "numStored":%d,"destroyableInstanceCount":%d,
            "iconTexture":%d,"placementCost":%d,"firstAcquisitionBonus":0,
            "sourceText":"Supplied fixture","canCustomize":false,"isAllowedIndoors":true
        }]], id, Enum.HousingCatalogEntryType.Decor, name, count, count, count, icon, cost))
    end
    supply(900001,'Fixture Lantern',134414,3,2)
    supply(1002,'Azure Reading Lamp',135873,7,5)
    supply(1001,'Sunspire Chair',135873,7,5)
    HousingFramesUtil.ToggleHousingDashboard()
    local tab = HousingDashboardFrame.CatalogTabButton
    tab:GetScript('OnMouseUp')(tab, 'LeftButton', true)
"#;

#[cfg(feature = "client-retail")]
const CATALOG_CHAT_LINKS: &str = r#"
    local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if popup then popup:GetButton2():Click() end
    A_Admin.SetManualClock(100); A_Admin.AdvanceTime(.3)
    local catalog = HousingDashboardFrame.CatalogContent
    assert(catalog:IsVisible())
    for _, fixture in ipairs({{1001,'Sunspire Chair'}, {1002,'Azure Reading Lamp'}, {900001,'Fixture Lantern'}}) do
        local id, name = unpack(fixture)
        local card
        catalog.OptionsContainer.ScrollBox:ForEachFrame(function(button)
            if button.entryInfo and button.entryInfo.name == name then card = button end
        end)
        assert(card and card:IsVisible() and card:IsEnabled())
        card:Click('LeftButton'); A_Admin.AdvanceTime(.3)
        assert(catalog.PreviewFrame:IsVisible() and catalog.PreviewFrame.NameContainer.Name:GetText() == name)
        local box = ChatFrame1.editBox or ChatFrame1EditBox
        ChatFrameUtil.ActivateChat(box)
        box:SetText('Audit link: '); box:SetCursorPosition(#box:GetText())
        assert(box:IsVisible() and box:HasFocus())
        A_Admin.SetShiftKeyDown(true); assert(IsModifiedClick('CHATLINK'))
        card:Click('LeftButton'); A_Admin.SetShiftKeyDown(false); A_Admin.AdvanceTime(.3)
        local link = assert(C_HousingDecor.GetDecorHyperlink(id), 'missing link '..id)
        assert(link:find('|Hhousingdecor:'..id..'|h['..name..']|h',1,true), 'wrong link '..link)
        assert(C_HousingDecor.GetDecorName(id) == name, 'wrong decor name')
        assert(box:GetText() == 'Audit link: '..link, 'chat draft does not contain selected decor link')
        assert(box:IsVisible() and box:HasFocus() and card:IsVisible())
        ChatFrameUtil.DeactivateChat(box)
    end
"#;

fn required_currency_hover(index: i32) {
    let env = item_consumer_env();
    #[cfg(feature = "client-wowforever")]
    crate::quest_scenario::supply(&env);
    env.exec(&format!(
        "auditIndex = {index}; auditForever = {}",
        cfg!(feature = "client-wowforever")
    ))
    .unwrap();
    env.exec(include_str!("fixtures/ui_fix_47_quest_currency.lua"))
        .unwrap();
}

#[test]
fn original_quest_required_currency_first_hover() {
    required_currency_hover(1);
}

#[test]
fn original_quest_required_currency_second_hover() {
    required_currency_hover(2);
}

fn equipment_action_hover(index: i32) {
    let env = item_consumer_env();
    env.exec(&format!(
        "auditIndex = {index}; auditForever = {}",
        cfg!(feature = "client-wowforever")
    ))
    .unwrap();
    env.exec(include_str!("fixtures/ui_fix_47_equipment_action.lua"))
        .unwrap();
    #[cfg(feature = "client-wowforever")]
    supply_forever_equipment_action(&env, index);
    env.exec("AuditEquipmentActionHover()").unwrap();
}

#[cfg(feature = "client-wowforever")]
fn supply_forever_equipment_action(env: &WowLuaEnv, index: i32) {
    use wow_ui_sim::lua_api::state::CollectionAction;
    // Forever does not model the equipment-set pickup cursor. Supply the placed
    // action using the saved set ID, then notify the original action bar.
    let name = ["Audit Gear", "Audit Travel"][(index - 1) as usize];
    let (slot, id): (i32, i32) = env
        .eval(&format!(
            "return ActionButton12.action, C_EquipmentSet.GetEquipmentSetID('{name}')"
        ))
        .unwrap();
    env.exec(&format!("A_Admin.ClearActionSlot({slot})"))
        .unwrap();
    env.state().borrow_mut().action_collections.insert(
        u32::try_from(slot).unwrap(),
        CollectionAction::EquipmentSet(id),
    );
    env.exec(&format!(
        "A_Admin.FireEvent('ACTIONBAR_SLOT_CHANGED', {slot}); A_Admin.AdvanceTime(.4)"
    ))
    .unwrap();
}

#[test]
fn original_equipment_action_first_hover() {
    equipment_action_hover(1);
}

#[test]
fn original_equipment_action_second_hover() {
    equipment_action_hover(2);
}

fn assert_required_item_hover(index: u32) {
    let env = item_consumer_env();
    // A required row has only a name, and the tooltip finds a name in the detailed item rows.
    let weapon = if cfg!(feature = "client-retail") {
        1728 // Teebu's Blazing Longsword
    } else {
        2848 // Bronze Mace
    };
    env.exec(&format!(
        "local INDEX, WEAPON = {index}, {weapon}\n{}",
        include_str!("fixtures/quest_required_item_hover.lua")
    ))
    .unwrap();
}

#[test]
fn original_required_copper_bar_hover() {
    assert_required_item_hover(1);
}

#[test]
fn original_required_sword_hover() {
    assert_required_item_hover(2);
}

/// Roar of Sacrifice and Kill Command; Forever does not have them: Mend Pet and Dismiss Pet.
const PET_ACTION_SPELLS: [u32; 2] = if cfg!(feature = "client-wowforever") {
    [136, 2641]
} else {
    [53480, 34026]
};

fn assert_pet_action_hover(index: u32) {
    let [first, second] = PET_ACTION_SPELLS;
    let env = item_consumer_env();
    env.state().borrow_mut().pet.icon = Some("Interface/Icons/Ability_Hunter_Pet_Wolf".into());
    env.exec(&format!(
        "local SLOT, FIRST_ID, SECOND_ID = {index}, {first}, {second}\n{}",
        include_str!("fixtures/pet_action_tooltip_hover.lua")
    ))
    .unwrap();
}

#[test]
fn original_first_pet_action_hover() {
    assert_pet_action_hover(1);
}

#[test]
fn original_second_pet_action_hover() {
    assert_pet_action_hover(2);
}

fn outfit_action_hover(index: i32) {
    let env = item_consumer_env();
    env.exec(&format!(
        "auditIndex = {index}; auditForever = {}",
        cfg!(feature = "client-wowforever")
    ))
    .unwrap();
    env.exec(include_str!("fixtures/ui_fix_48_outfit_action.lua"))
        .unwrap();
}

#[test]
fn original_outfit_action_first_hover() {
    outfit_action_hover(1);
}

#[test]
fn original_outfit_action_second_hover() {
    outfit_action_hover(2);
}

#[cfg(feature = "client-retail")]
fn slotted_keystone_hover(index: i32) {
    let env = item_consumer_env();
    env.exec(&format!("auditIndex = {index}")).unwrap();
    env.exec(include_str!("fixtures/ui_fix_48_keystone.lua"))
        .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_slotted_keystone_first_hover() {
    slotted_keystone_hover(1);
}

#[cfg(feature = "client-retail")]
#[test]
fn original_slotted_keystone_second_hover() {
    slotted_keystone_hover(2);
}

fn merchant_currency_cost_hover(id: i32, name: &str) {
    let env = item_consumer_env();
    env.exec(&format!(
        "auditCurrencyID = {id}; auditCurrencyName = {name:?}"
    ))
    .unwrap();
    env.exec(include_str!("fixtures/ui_fix_50_merchant_cost.lua"))
        .unwrap();
}

#[test]
fn original_merchant_cost_valorstones_hover() {
    merchant_currency_cost_hover(3008, "Valorstones");
}

#[test]
fn original_merchant_cost_darkmoon_hover() {
    merchant_currency_cost_hover(515, "Darkmoon Prize Ticket");
}

#[test]
fn original_merchant_cost_honor_hover() {
    let name = if cfg!(feature = "client-wowforever") {
        "Honor Points"
    } else {
        "Honor"
    };
    merchant_currency_cost_hover(1792, name);
}

fn targeting_chat_env() -> WowLuaEnv {
    let env = item_consumer_env();
    env.exec(
        r#"
        local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
        if popup then popup:GetButton2():Click() end
        A_Admin.SetPartySize(2)
        A_Admin.SetPartyMember(1, 'Audit Thrynn', 1, 42)
        A_Admin.SetPartyMember(2, 'Audit Kazzara', 8, 38)
        function AuditSendTargetCommand(text)
            local box = ChatFrame1EditBox
            ChatFrameUtil.OpenChat('', ChatFrame1)
            box:SetText(text)
            box:GetScript('OnEnterPressed')(box)
            assert(box:GetText() == '', 'original chat must clear draft')
        end
    "#,
    )
    .unwrap();
    env
}

#[test]
fn bare_focus_command_selects_current_target() {
    let env = targeting_chat_env();
    env.exec(
        r#"
        ClearFocus()
        for _, unit in ipairs({'party1', 'party2'}) do
            TargetUnit(unit)
            local guid = assert(UnitGUID(unit))
            AuditSendTargetCommand('/focus')
            assert(UnitGUID('focus') == guid, 'bare focus must select '..unit)
            assert(FocusFrame:IsVisible() and UnitGUID('target') == guid)
        end
    "#,
    )
    .unwrap();
}

#[test]
fn bare_assist_command_selects_supplied_unit_target() {
    let env = targeting_chat_env();
    for (unit, recipient) in [("party1", "party2"), ("party2", "player")] {
        let guid: String = env
            .eval(&format!("return UnitGUID('{recipient}')"))
            .unwrap();
        for command in ["/assist", "/assist target"] {
            env.exec(&format!("TargetUnit('{unit}')")).unwrap();
            env.state()
                .borrow_mut()
                .unit_target_guids
                .insert("target".into(), guid.clone());
            env.exec(&format!("AuditSendTargetCommand('{command}'); assert(UnitIsUnit('target', '{recipient}'), '{command} must select {recipient}')")).unwrap();
        }
    }
    env.state().borrow_mut().unit_target_guids.clear();
    env.exec("TargetUnit('party1'); AuditSendTargetCommand('/assist'); assert(UnitIsUnit('target', 'party1'))").unwrap();
}

#[test]
fn bare_follow_command_shows_selected_party_member() {
    let env = targeting_chat_env();
    env.exec(r#"
        local leaders = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('AUTOFOLLOW_BEGIN')
        listener:SetScript('OnEvent', function(_, _, name) leaders[#leaders+1] = name end)
        for i, unit in ipairs({'party1', 'party2'}) do
            TargetUnit(unit)
            AuditSendTargetCommand('/follow')
            local name = UnitName(unit)
            assert(leaders[i] == name and #leaders == i, 'bare follow must begin for '..unit)
            assert(AutoFollowStatus:IsShown() and AutoFollowStatusText:GetText() == AUTOFOLLOWSTART:format(name))
            A_Admin.EndAutoFollow()
        end
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_achievement_row_reads_reward_and_points_fields() {
    with_blizzard_addon_startup_shape(&["Blizzard_AchievementUI"], &[], |env, _| {
        for (id, points, text) in [(6, 15, ""), (776, 100, "Fixture reward")] {
            let mut sim = env.state().borrow_mut();
            let row = sim.achievements.get_mut(&id).unwrap();
            row.points = points;
            row.reward_text = text.into();
        }
        env.exec(ACHIEVEMENT_REWARD_FIELDS).unwrap();
    });
}

#[cfg(feature = "client-retail")]
const ACHIEVEMENT_REWARD_FIELDS: &str = r#"
    ToggleAchievementFrame(false)
    A_Admin.SetManualClock(100)
    for _, sample in ipairs({{6, 15, ''}, {776, 100, 'Fixture reward'}}) do
        local id, points, text = unpack(sample)
        AchievementFrame_SelectAchievement(id,true)
        A_Admin.AdvanceTime(.3)
        local row = assert(AchievementFrameAchievements.ScrollBox:FindFrameByPredicate(function(_, d) return d.id == id end))
        assert(row.Reward:IsShown() == (text ~= ''))
        assert(row.RewardBackground:IsShown() == (text ~= ''))
        if text ~= '' then assert(row.Reward:GetText() == text) end
        assert(select(3, GetAchievementInfo(id)) == points)
        assert(select(11, GetAchievementInfo(id)) == text)
        assert(GetAchievementNumRewards(id) == true)
        assert(GetAchievementReward(id, 1) == points)
    end
    assert(GetAchievementNumRewards(99999999) == false)
    assert(select('#', GetAchievementReward(99999999, 1)) == 1)
    assert(GetAchievementReward(99999999, 1) == nil)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn social_settings_discord_label_formats_the_table_text() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"assert(string.format(SOCIAL_ENABLE_DISCORD_FUNCTIONALITY, 'x')
                == 'Enable Discord x Functionality')"#,
        )
        .unwrap();
}
