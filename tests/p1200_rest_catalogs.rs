#![cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "retail-12-0-0")]
#[test]
fn p1200_rest_crafting_quality_missing() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_TradeSkillUI.GetRecipeItemQualityInfo(999999, 1) == nil)
        assert(not pcall(C_TradeSkillUI.GetRecipeQualityReagentLink, 999999, 1, 1))
    "#,
    )
    .unwrap();
    use wow_ui_sim::c_api::c_trade_skill_quality::CraftingQualityInfo;
    {
        let mut state = env.state().borrow_mut();
        state.recipe_quality_inputs.item_quality.insert(
            (164, 2),
            CraftingQualityInfo {
                quality: 2,
                icon: "Professions-Icon-Quality-Tier2".into(),
                icon_small: "Professions-Icon-Quality-Tier2-Small".into(),
                ..Default::default()
            },
        );
        state
            .recipe_quality_inputs
            .reagent_links
            .insert((164, 3, 2), "|Hitem:2840|h[Copper Bar]|h".into());
    }
    env.exec(r#"
        local q = C_TradeSkillUI.GetRecipeItemQualityInfo(164, 2)
        assert(q.quality == 2 and q.icon == 'Professions-Icon-Quality-Tier2')
        assert(q.iconSmall == 'Professions-Icon-Quality-Tier2-Small')
        assert(type(q.barBackgroundCap) == 'string' and type(q.iconQuestObjective) == 'string')
        q.icon = 'mutated'
        assert(C_TradeSkillUI.GetRecipeItemQualityInfo(164, 2).icon == 'Professions-Icon-Quality-Tier2')
        assert(C_TradeSkillUI.GetRecipeItemQualityInfo(165, 2) == nil)
        assert(C_TradeSkillUI.GetRecipeQualityReagentLink(164, 3, 2) == '|Hitem:2840|h[Copper Bar]|h')
        assert(not pcall(C_TradeSkillUI.GetRecipeQualityReagentLink, 164, 3, 3))
    "#).unwrap();
}

#[test]
fn p1200_rest_pvp_catalog_rows_and_training_defaults() {
    // The first listed row of the client's own `BattlemasterList` and its map.
    let (battleground_id, map_id) = if cfg!(feature = "client-wowforever") {
        (2, 489)
    } else {
        (1014, 2106)
    };
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!(
        r#"
        assert(C_PvP.AreTrainingGroundsEnabled() == false)
        local allowed, reason = C_PvP.CanPlayerUseTrainingGroundsUI()
        assert(allowed == false and type(reason) == 'string')
        assert(#C_PvP.GetTrainingGrounds() == 0)
        local first = C_PvP.GetBattlegroundInfo(1)
        assert(first.name == 'Warsong Gulch' and first.battlegroundID == {battleground_id} and first.mapID == {map_id})
        assert(first.maxPlayers == 10 and not first.isRandom and not first.isTrainingGround)
        assert(C_PvP.GetBattlegroundInfo(GetNumBattlegroundTypes()) ~= nil)
        assert(C_PvP.GetBattlegroundInfo(GetNumBattlegroundTypes() + 1) == nil)
        assert(C_PvP.HasRandomTrainingGroundWinToday == nil)
        assert(C_PvP.HasMatchStarted() == false)
        assert(not pcall(C_PvP.JoinTrainingGround, 999999))
    "#,
    ))
    .unwrap();
    {
        use wow_ui_sim::c_api::c_pvp::catalog::BattlegroundInfo;
        let mut state = env.state().borrow_mut();
        state.pvp_catalog.training_enabled = true;
        state.pvp_catalog.training_eligible = true;
        state.pvp_catalog.battlegrounds.clear();
        state.pvp_catalog.battlegrounds.push(BattlegroundInfo {
            name: "Training Arena".into(),
            lfg_dungeon_id: Some(1001),
            battleground_id: Some(22),
            max_players: 6,
            game_type: "Arena".into(),
            is_training_ground: true,
            can_enter: true,
            ..Default::default()
        });
        state.pvp_catalog.battlegrounds.push(BattlegroundInfo {
            name: "Non-training BG".into(),
            ..Default::default()
        });
    }
    env.exec(
        r#"
        assert(C_PvP.AreTrainingGroundsEnabled())
        local allowed,reason = C_PvP.CanPlayerUseTrainingGroundsUI()
        assert(allowed and reason == '')
        assert(GetNumBattlegroundTypes() == 2)
        assert(C_PvP.GetBattlegroundInfo(1).battlegroundID == 22)
        local list = C_PvP.GetTrainingGrounds()
        assert(#list == 1 and list[1].lfgDungeonID == 1001 and list[1].maxPlayers == 6)
        list[1].name = 'mutated'
        assert(C_PvP.GetBattlegroundInfo(1).name == 'Training Arena')
        C_PvP.JoinTrainingGround(1001)
        assert(not C_PvP.HasMatchStarted())
        AcceptBattlefieldPort(1, true)
        assert(C_PvP.HasMatchStarted())
        LeaveBattlefield()
        assert(not C_PvP.HasMatchStarted())
    "#,
    )
    .unwrap();
    assert_eq!(env.state().borrow().battlefield_queue.index, 0);
    env.state().borrow_mut().pvp_catalog.match_completed = true;
    env.exec("assert(C_PvP.HasMatchStarted())").unwrap();
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn p1200_rest_prey_missing() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(select('#', C_QuestLog.GetActivePreyQuest()) == 0)
        assert(C_UIWidgetManager.GetPreyHuntProgressWidgetVisualizationInfo(999999) == nil)
    "#,
    )
    .unwrap();
    let quest_id = {
        let mut state = env.state().borrow_mut();
        let id = state.quest_log_entries.entries[0].quest_id as u32;
        state.prey_inputs.active_quest = Some(id);
        state.ui_widget_inputs.prey_hunt_progress.insert(
            wow_ui_sim::c_api::ui_widget_manager::WidgetId::from_number(1001.0),
            wow_ui_sim::c_api::ui_widget_manager::PreyHuntProgressRecord {
                shown_state: 1,
                progress_state: 3,
                tooltip: "Ready to hunt".into(),
                texture_kit: "prey".into(),
                scripted_animation_effect_id: 42.0,
                ..Default::default()
            },
        );
        id
    };
    env.exec(&format!(r#"
        assert(C_QuestLog.GetActivePreyQuest() == {quest_id})
        local info = C_UIWidgetManager.GetPreyHuntProgressWidgetVisualizationInfo(1001)
        assert(info.progressState == 3 and info.shownState == 1 and info.tooltip == 'Ready to hunt')
        assert(info.scriptedAnimationEffectID == 42 and info.hasTimer == false)
        info.progressState = 0
        assert(C_UIWidgetManager.GetPreyHuntProgressWidgetVisualizationInfo(1001).progressState == 3)
    "#)).unwrap();
    env.state()
        .borrow_mut()
        .quest_log_entries
        .entries
        .retain(|q| q.quest_id as u32 != quest_id);
    env.exec("assert(select('#', C_QuestLog.GetActivePreyQuest()) == 0)")
        .unwrap();
}
