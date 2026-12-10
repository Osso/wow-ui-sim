#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;
#[path = "common/prefork_full_ui_preload.rs"]
mod stock_preload;

use wow_ui_sim::lua_api::WowLuaEnv;

fn battlefield() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &[]);
    env.set_screen_size(1600.0, 1200.0);
    env.exec(include_str!("fixtures/visible_ui_pvp_setup.lua"))
        .unwrap();
    env
}

#[test]
fn original_damage_header_reorders_the_populated_scoreboard() {
    let stage = if cfg!(feature = "client-wowforever") {
        3
    } else {
        5
    };
    let input = format!(
        "local stage = {stage}\n{}",
        include_str!("fixtures/visible_ui_pvp_sort.lua")
    );
    battlefield().exec(&input).unwrap();
}

#[test]
fn original_match_results_show_both_winners_after_the_live_board() {
    battlefield()
        .exec(include_str!("fixtures/visible_ui_pvp_results.lua"))
        .unwrap();
}

use wow_ui_sim::c_api::c_pvp::battlefield_vehicles::BattlefieldVehicle;
use wow_ui_sim::c_api::c_pvp::match_observations::{
    BattlefieldFlag, PostMatchCurrency, PostMatchItem, RatedMatchDeserterPenalty,
};

fn observed_battlefield() -> WowLuaEnv {
    let env = stock_preload::load_full_game_ui().unwrap();
    env.set_screen_size(1600.0, 1200.0);
    env.exec(include_str!("fixtures/visible_ui_pvp_setup.lua"))
        .unwrap();
    env
}

fn seed_match_rewards(env: &WowLuaEnv, honor: i64, item: i32, quantity: i64) {
    let honor_id: i32 = env
        .eval("return Constants.CurrencyConsts.HONOR_CURRENCY_ID")
        .unwrap();
    let mut sim = env.state().borrow_mut();
    sim.pvp_match_observations.currencies = vec![PostMatchCurrency {
        currency_type: honor_id,
        quantity_changed: honor,
    }];
    sim.pvp_match_observations.items = vec![PostMatchItem {
        kind: "item".into(),
        link: format!("|Hitem:{item}|h[Fixture]|h"),
        quantity,
        spec_id: 70,
        sex: 2,
        is_upgraded: false,
    }];
}

#[cfg(feature = "client-retail")]
#[test]
fn original_match_results_display_supplied_rewards() {
    let env = observed_battlefield();
    for (honor, id, quantity) in [(95, 6948, 2), (47, 117, 4)] {
        seed_match_rewards(&env, honor, id, quantity);
        env.exec(&format!(r#"
            local results = PVPMatchResults
            assert(debug.getinfo(results.DisplayRewards, 'S').source:find('PVPMatchResults.lua', 1, true))
            results.hasDisplayedRewards = false
            results.hasRewardTimerElapsed = true
            results.haveConquestData = true
            results:DisplayRewards()
            assert(results.honorFrame:IsShown())
            assert(results.honorText:GetText() == PVP_HONOR_CHANGE:format(FormatValueWithSign({honor})))
            local frame = results.itemPool:EnumerateActive()()
            assert(frame and frame:IsShown() and frame.link:find('item:{id}', 1, true))
            assert(frame.Count:GetText() == tostring({quantity}))
            local row = C_PvP.GetPostMatchItemRewards()[1]
            assert(row.specID == 70 and row.sex == 2 and not row.isUpgraded)
        "#)).unwrap();
    }
}

fn seed_map_observations(env: &WowLuaEnv, x: f64, flag_texture: i64, name: &str) {
    let mut sim = env.state().borrow_mut();
    sim.is_active_battlefield = true;
    sim.battlefield_vehicles.insert(
        84,
        vec![BattlefieldVehicle {
            x,
            y: 0.75,
            name: name.into(),
            is_occupied: true,
            atlas: "Vehicle-SiegeEngine".into(),
            texture_width: 37.0,
            texture_height: 29.0,
            facing: 0.375,
            is_player: false,
            is_alive: true,
            should_draw_below_player_blips: false,
        }],
    );
    sim.pvp_match_observations.flags = vec![BattlefieldFlag {
        texture: flag_texture,
        positions: [(84, (x, 0.25))].into(),
    }];
}

#[test]
fn original_world_map_projects_supplied_battlefield_vehicles_and_flags() {
    let env = stock_preload::load_full_game_ui().unwrap();
    for (x, tex, name) in [
        (0.25, 134400, "First siege"),
        (0.625, 134401, "Second siege"),
    ] {
        seed_map_observations(&env, x, tex, name);
        env.exec(&format!(r#"
            local map = WorldMapFrame
            assert(debug.getinfo(VehicleDataProviderMixin.RefreshAllData, 'S').source:find('VehicleDataProvider.lua', 1, true))
            map.mapID = 84
            for provider in pairs(map.dataProviders) do
                if provider.RefreshAllData == VehicleDataProviderMixin.RefreshAllData or provider.RefreshAllData == BattlefieldFlagDataProviderMixin.RefreshAllData then provider:RefreshAllData() end
            end
            local vehicle = map:EnumeratePinsByTemplate('VehiclePinTemplate')()
            assert(vehicle and vehicle.name == '{name}' and vehicle:GetVehicleIndex() == 1)
            local vx, vy = vehicle:GetPosition()
            assert(vx == {x} and vy == 0.75 and vehicle:GetWidth() == 37)
            local flag = map:EnumeratePinsByTemplate('BattlefieldFlagPinTemplate')()
            assert(flag and flag:GetAlpha() == 1 and flag.Texture:GetTexture() == {tex})
            local fx, fy = flag:GetPosition()
            assert(fx == {x} and fy == 0.25)
            map.mapID = 85
            flag:Refresh()
            assert(flag:GetAlpha() == 0)
        "#)).unwrap();
    }
}

#[test]
fn original_queue_entry_projects_assigned_specialization() {
    let env = stock_preload::load_full_game_ui().unwrap();
    env.exec("A_Admin.SetManualClock(100); SpecEntry = CreateFrame('Frame', nil, UIParent, 'QueueStatusEntryTemplate')")
        .unwrap();
    let specs = if cfg!(feature = "client-wowforever") {
        [1486, 1487]
    } else {
        [70, 65]
    };
    for (idx, spec) in (1..=2).zip(specs) {
        env.exec(&format!("A_Admin.SetBattlefieldQueue({idx}, true)"))
            .unwrap();
        {
            let mut sim = env.state().borrow_mut();
            sim.battlefield_queue.assigned_spec = Some(spec);
            sim.battlefield_queue.estimated_wait_ms = 15_000 * idx as u32;
        }
        env.exec(&format!(r#"
            A_Admin.AdvanceTime({idx} * 5)
            QueueStatusEntry_SetUpBattlefield(SpecEntry, {idx})
            assert(SpecEntry.AssignedSpec:IsShown())
            assert(C_PvP.GetAssignedSpecForBattlefieldQueue({idx}) == {spec})
            assert(GetBattlefieldTimeWaited({idx}) == {idx} * 5000)
            assert(SpecEntry.queuedTime == GetTime() - {idx} * 5)
            assert(SpecEntry.AssignedSpec.Icon:GetTexture() == select(4, GetSpecializationInfoByID({spec})))
            assert(C_PvP.GetAssignedSpecForBattlefieldQueue(3) == nil)
            assert(SpecEntry.AverageWait:GetText() == LFG_STATISTIC_AVERAGE_WAIT:format(SecondsToTime({idx} * 15, false, false, 1)))
        "#)).unwrap();
    }
    env.exec("A_Admin.SetBattlefieldQueue(2, true); QueueStatusEntry_SetUpBattlefield(SpecEntry, 2); assert(not SpecEntry.AssignedSpec:IsShown())").unwrap();
}

#[test]
fn original_leave_dialog_displays_supplied_deserter_penalty() {
    let env = observed_battlefield();
    for (rating, duration) in [(-47, 600), (-85, 1200)] {
        env.state()
            .borrow_mut()
            .pvp_match_observations
            .deserter_penalty = Some(RatedMatchDeserterPenalty {
            personal_rating_change: rating,
            queue_penalty_spell_id: 100,
            queue_penalty_duration: duration,
        });
        env.exec(&format!(r#"
            local dialog = StaticPopup_Show('CONFIRM_LEAVE_BATTLEFIELD')
            assert(dialog and dialog:GetText() == CONFIRM_LEAVE_RATED_MATCH_WITH_PENALTY:format({rating_abs}, SecondsToTime({duration}), C_Spell.GetSpellLink(100)))
            StaticPopup_Hide('CONFIRM_LEAVE_BATTLEFIELD')
        "#, rating_abs=rating.abs())).unwrap();
    }
}

#[cfg(feature = "client-retail")]
fn load_pvp_ui() -> WowLuaEnv {
    let env = stock_preload::load_full_game_ui().unwrap();
    let ui = wow_ui_sim::paths::default_blizzard_ui_addons_path().unwrap();
    let selected = wow_ui_sim::loader::discover_blizzard_addon_closure_for_screen_with_overrides(
        &ui,
        wow_ui_sim::screen::ScreenKind::Game,
        &["Blizzard_PVPUI"],
        &[],
    );
    let (_, toc) = selected
        .iter()
        .find(|(name, _)| name == "Blizzard_PVPUI")
        .expect("selected PvP UI");
    assert_eq!(toc.file_name().unwrap(), "Blizzard_PVPUI_Mainline.toc");
    wow_ui_sim::loader::load_addon(&env.loader_env(), toc).unwrap();
    env
}

#[cfg(feature = "client-retail")]
#[test]
fn original_rated_arena_rewards_use_team_size() {
    let env = load_pvp_ui();
    env.exec(r#"
        A_Admin.SetRatedPvpRewards([[{"arena":{"2":{"reward":{"honor":19,"items":[{"id":6948,"name":"First reward","texture":134400,"quantity":1}]}},"3":{"reward":{"honor":38,"items":[{"id":117,"name":"Second reward","texture":134401,"quantity":2}]}}}}]])
        ConquestFrame.seasonState = 3
        ConquestFrame.arenasEnabled = true
        ConquestFrame.ratedSoloShuffleEnabled = false
        ConquestFrame.ratedBGBlitzEnabled = false
        ConquestFrame.bgsEnabled = false
        ConquestFrame.selectedButton = ConquestFrame.Arena2v2
        ConquestFrame_Update(ConquestFrame)
        assert(ConquestFrame.Arena2v2.Reward.itemID == 6948 and ConquestFrame.Arena2v2.Reward.honor == 19)
        assert(ConquestFrame.Arena3v3.Reward.itemID == 117 and ConquestFrame.Arena3v3.Reward.honor == 38)
        assert(select('#', C_PvP.GetArenaRewards(5)) == 0)
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_training_ground_rewards_use_independent_offers() {
    let env = load_pvp_ui();
    for (bg, arena) in [(18, 27), (43, 52)] {
        env.exec(&format!(r#"
            A_Admin.SetRatedPvpRewards([[{{"trainingGroundBg":{{"reward":{{"honor":{bg}}}}},"trainingGroundArena":{{"reward":{{"honor":{arena}}}}}}}]])
            local list = TrainingGroundsFrame.BonusTrainingGroundList
            local bg, arena = list.RandomTrainingGroundBGButton, list.RandomTrainingGroundArenaButton
            bg:RefreshRewardDisplay(); arena:RefreshRewardDisplay()
            assert(bg.Reward:IsShown() and bg.Reward.honor == {bg})
            assert(arena.Reward:IsShown() and arena.Reward.honor == {arena})
        "#)).unwrap();
    }
}

// Camelot excludes the Mainline PvP UI and uses a results mixin without reward display.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_reward_snapshots_preserve_shared_api_contracts() {
    let env = observed_battlefield();
    env.exec(r#"
        assert(debug.getinfo(PVPMatchResults.DisplayRewards, 'S').source:find('Camelot', 1, true))
        assert(not ConquestFrame and not TrainingGroundsFrame)
        for _, v in ipairs({14, 38}) do
            A_Admin.SetRatedPvpRewards(([[{"arena":{"2":{"reward":{"honor":%d}},"3":{"reward":{"honor":%d}}},"trainingGroundBg":{"reward":{"honor":%d}},"trainingGroundArena":{"reward":{"honor":%d}}}]]):format(v, v+1, v+2, v+3))
            assert(C_PvP.GetArenaRewards(2) == v and C_PvP.GetArenaRewards(3) == v+1)
            assert(C_PvP.GetRandomTrainingGroundBGRewards() == v+2)
            assert(C_PvP.GetRandomTrainingGroundArenaRewards() == v+3)
        end
    "#).unwrap();
    for (honor, id, quantity) in [(95, 6948, 2), (47, 117, 4)] {
        seed_match_rewards(&env, honor, id, quantity);
        env.exec(&format!(r#"
            local item, currency = C_PvP.GetPostMatchItemRewards()[1], C_PvP.GetPostMatchCurrencyRewards()[1]
            assert(item.link:find('item:{id}', 1, true) and item.type == 'item' and item.quantity == {quantity})
            assert(item.specID == 70 and item.sex == 2 and not item.isUpgraded)
            assert(currency.currencyType == Constants.CurrencyConsts.HONOR_CURRENCY_ID and currency.quantityChanged == {honor})
        "#)).unwrap();
    }
}

#[cfg(feature = "client-wowforever")]
fn assert_queue_notification(index: i32) {
    let env = stock_preload::load_full_game_ui().unwrap();
    env.set_screen_size(1600.0, 1200.0);
    env.exec(&format!(
        r#"
        A_Admin.SetManualClock(100)
        local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
        if popup then popup:GetButton2():Click() end
        local q, f = QueueStatusButton, QueueStatusFrame
        assert(debug.getinfo(q.OnEnter, 'S').source:find('Mainline/QueueStatusFrame.lua', 1, true))
        assert(debug.getinfo(f.OnEvent, 'S').source:find('Mainline/QueueStatusFrame.lua', 1, true))
        assert(f:IsEventRegistered('UPDATE_BATTLEFIELD_STATUS'))
        A_Admin.SetMaxBattlefieldID(3)
        assert(not q:IsVisible())
        A_Admin.SetBattlefieldQueue({index}, true)
        A_Admin.AdvanceTime(0.6)
        assert(GetBattlefieldStatus({index}) == 'queued')
        assert(q:IsVisible(), 'supplied queue must expose the original indicator')
        A_Admin.SetMouseOverFrame(q)
        q:GetScript('OnEnter')(q)
        A_Admin.AdvanceTime(0.6)
        assert(f:IsVisible())
        local texts = {{}}
        for _, child in ipairs({{f:GetChildren()}}) do
            if child:IsVisible() then
                for _, region in ipairs({{child:GetRegions()}}) do
                    if region:GetObjectType() == 'FontString' and region:IsVisible() then
                        texts[region:GetText()] = true
                    end
                end
            end
        end
        assert(texts['Battleground {index}'] and texts['Time In Queue: < 1 minute'])
        A_Admin.SetBattlefieldQueue({index}, false)
        A_Admin.AdvanceTime(0.6)
        assert(not q:IsVisible())
    "#
    ))
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_queue_notification_index_one() {
    assert_queue_notification(1);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_queue_notification_index_two() {
    assert_queue_notification(2);
}
