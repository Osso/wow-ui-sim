//! Generated-documentation contracts and existing-state projections for M4.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn selected_map_utility_filters_supplied_calling_membership() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXMLUtil"]);
    let (quest_id, same_map, other_map) = if cfg!(feature = "client-wowforever") {
        (12, 1436, 1429)
    } else {
        (80000, 62, 14)
    };
    env.exec(&format!(
        "TEST_QUEST={quest_id}; TEST_MAP={same_map}; TEST_OTHER_MAP={other_map}"
    ))
    .unwrap();
    env.exec(
        r#"
        local task = {questID = TEST_QUEST, mapID = TEST_MAP}
        assert(HaveQuestData(task.questID) and MapUtil.IsMapTypeZone(TEST_OTHER_MAP))
        assert(not MapUtil.ShouldShowTask(TEST_OTHER_MAP, task))
        A_Admin.SetQuestCalling(task.questID, true)
        assert(MapUtil.ShouldShowTask(TEST_OTHER_MAP, task))
        A_Admin.SetQuestCalling(task.questID, false)
        assert(not MapUtil.ShouldShowTask(TEST_OTHER_MAP, task))
        assert(MapUtil.ShouldShowTask(TEST_MAP, task))
        assert(not pcall(A_Admin.SetQuestCalling, 0, true))
        assert(not pcall(A_Admin.SetQuestCalling, task.questID, 1))
    "#,
    )
    .unwrap();
}

macro_rules! contract {
    ($name:ident, $lua:literal) => {
        #[test]
        fn $name() {
            WowLuaEnv::new().unwrap().exec($lua).unwrap();
        }
    };
    (on_login $name:ident, $lua:literal) => {
        #[test]
        fn $name() {
            let env = WowLuaEnv::new().unwrap();
            env.set_screen_mode(wow_ui_sim::screen::ScreenKind::Login);
            env.exec($lua).unwrap();
        }
    };
}

contract!(
    combat_audio_enablement_is_explicitly_inactive,
    "assert(C_CombatAudioAlert.IsEnabled() == false)"
);

#[test]
fn combat_audio_throttles_reuse_the_setting_store() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("assert(C_CombatAudioAlert.GetThrottle(0) == 0); assert(C_CombatAudioAlert.GetThrottle(1) == 0)").unwrap();
    // Forever 70707 declares SetThrottle (CombatAudioAlertDocumentation.lua:217);
    // 5016e06e87 publishes it there.
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    {
        env.exec("assert(C_CombatAudioAlert.SetThrottle(0, 1.25)); assert(C_CombatAudioAlert.GetThrottle(0) == 1.25); assert(C_CombatAudioAlert.GetThrottle(1) == 0)").unwrap();
    }
}

#[cfg(not(any(feature = "retail-12-0-0", feature = "client-wowforever")))]
contract!(
    throttle_read_does_not_publish_an_unrouted_setter,
    "assert(C_CombatAudioAlert.SetThrottle == nil)"
);

macro_rules! private_contract {
    ($name:ident, $lua:literal) => {
        #[test]
        fn $name() {
            let env = WowLuaEnv::new().unwrap();
            crate::common::install_private_aura_api_alias(&env);
            env.exec($lua).unwrap();
        }
    };
}

#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
mod classic {
    use super::*;
    contract!(
        map_highlight_has_no_polygon_snapshot,
        "assert(select('#', C_Map.GetMapHighlightInfoAtPosition(1, 0.5, 0.5)) == 0)"
    );
    // The Vanilla world has no outdoor zone with a queue.
    #[cfg(vanilla_client_api)]
    contract!(
        world_pvp_has_no_zone_and_no_wait,
        "assert(C_PvP.GetWorldPVPAreaInfo(1) == nil and C_PvP.GetWorldPvPWaitTime(1) == 0)"
    );
    #[cfg(not(vanilla_client_api))]
    contract!(
        world_pvp_wait_is_the_start_time_of_the_zone,
        "local zone;
         for row = 1, 40 do zone = zone or C_PvP.GetWorldPVPAreaInfo(row) end;
         assert(C_PvP.GetWorldPvPWaitTime(zone.bgID) == zone.startTime and zone.startTime > 0);
         assert(C_PvP.GetWorldPvPWaitTime(1) == 0, 'a battleground without a zone')"
    );
    // CharacterSelect.lua:585, 770 and 1003 of these clients: product, state, errors.
    contract!(
        on_login store_glue_reads_the_purchase_and_the_logout_flags,
        "A_Admin.SetStoreGluePurchaseState('Player-1-a1', 2003, 3, {7, 8});
         local product, state, errors = C_StoreGlue.GetVASPurchaseStateInfo('Player-1-a1');
         assert(product == 2003 and state == 3 and #errors == 2 and errors[2] == 8);
         assert(not C_StoreGlue.GetDisconnectOnLogout() and not C_StoreGlue.GetVASProductReady());
         C_StoreSecure.SetDisconnectOnLogout(true);
         C_StoreSecure.SetVASProductReady(true);
         assert(C_StoreGlue.GetDisconnectOnLogout() and C_StoreGlue.GetVASProductReady());
         C_StoreGlue.ClearVASProductReady();
         assert(not C_StoreGlue.GetVASProductReady())"
    );
    // CharacterSelect.lua:591 and 601, GlueParent.lua:767 of these clients.
    contract!(
        on_login a_configuration_warning_is_listed_until_it_is_seen,
        "local api = C_ConfigurationWarnings;
         assert(#api.GetConfigurationWarnings(true) == 0 and not HasCheckedSystemRequirements());
         A_Admin.SetConfigurationWarnings({{warning = 3, text = 'Blocked'}, {warning = 4, text = 'Old'}});
         api.SetConfigurationWarningSeen(3);
         assert(api.GetConfigurationWarningSeen(3) and not api.GetConfigurationWarningSeen(4));
         assert(#api.GetConfigurationWarnings(false) == 1 and #api.GetConfigurationWarnings(true) == 2);
         assert(api.GetConfigurationWarningString(4) == 'Old');
         SetCheckedSystemRequirements(true);
         assert(HasCheckedSystemRequirements())"
    );
    contract!(
        a_notification_receipt_is_recorded,
        "assert(select('#', C_BehavioralMessaging.SendNotificationReceipt(7, 1.5, 2.5)) == 0);
         local receipts = A_Admin.GetBehavioralNotificationReceipts();
         assert(#receipts == 1 and receipts[1].dbId == 7);
         assert(receipts[1].openTimeSeconds == 1.5 and receipts[1].readTimeSeconds == 2.5)"
    );
    contract!(
        quest_reward_spell_ids_are_not_inferred_from_legacy_names,
        "assert(select('#', C_QuestInfoSystem.GetQuestRewardSpells()) == 0)"
    );
}

#[cfg(any(
    feature = "profile-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
mod modern {
    use super::*;
    contract!(
        super_tracking_has_no_vignette_snapshot,
        "assert(C_SuperTrack.GetSuperTrackedVignette() == nil); assert(C_SuperTrack.IsSuperTrackingAnything() == false)"
    );
    contract!(
        hybrid_minimap_is_explicitly_disabled,
        "assert(C_Minimap.ShouldUseHybridMinimap() == false)"
    );
    #[cfg(feature = "client-retail")]
    contract!(
        honor_reward_catalog_is_explicitly_unavailable,
        "assert(C_PvP.GetHonorRewardInfo(1) == nil)"
    );
    #[cfg(feature = "client-retail")]
    contract!(
        landing_page_unlock_state_is_explicitly_unavailable,
        "assert(C_PlayerInfo.IsExpansionLandingPageUnlockedForPlayer(10) == false)"
    );
    contract!(
        quest_calling_membership_is_explicitly_unavailable,
        "assert(C_QuestLog.IsQuestCalling(990001) == false)"
    );

    #[test]
    fn pvp_match_query_tracks_existing_state() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("assert(C_PvP.IsMatchActive() == false)").unwrap();
        env.state().borrow_mut().pvp_match_active = true;
        env.exec("assert(C_PvP.IsMatchActive() == true)").unwrap();
    }

    #[test]
    fn original_aura_container_handle_can_register_and_unregister() {
        let cache = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
        let (env, loaded) = crate::common::blizzard_addon_harness::build_blizzard_addon_closure_env(
            &cache,
            &["Blizzard_AuraContainer"],
            &[],
        );
        assert!(loaded.iter().any(|name| name == "Blizzard_AuraContainer"));
        env.exec(
            r#"
            local source = assert(__secureenv.AuraContainerPrivateMixin)
            assert(type(source.OnLoad_Intrinsic) == 'function', 'secure AuraContainer OnLoad unavailable')
            local frame = Mixin(CreateFrame('Frame'), source)
            frame.unitToken = 'player'
            local received
            frame.OnUnitPrivateAuraUpdate = function(_, unit, info)
                assert(unit == 'player', 'original callback unit mismatch'); received = info
            end
            frame:OnLoad_Intrinsic()
            frame.privateAurasUpdateCallback:Register('player')
            A_Admin.TriggerPrivateAuraUpdate('player', 'Private', {isFullUpdate=true})
            assert(received.isFullUpdate == true, 'original callback did not receive updateInfo')
            frame.privateAurasUpdateCallback:Unregister()
            frame.privateAurasUpdateCallback:Unregister()
            assert(A_Admin.TriggerPrivateAuraUpdate('player', 'Private', {}) == 0)
        "#,
        )
        .unwrap();
    }

    #[test]
    fn private_aura_callback_removal_preserves_other_units_and_containers() {
        let env = WowLuaEnv::new().unwrap();
        crate::common::install_private_aura_api_alias(&env);
        env.exec(
            r#"
            local first, second = 0, 0
            local callback = C_FunctionContainers.CreateCallback(function(info)
                first = first + info.amount
            end)
            local other = C_FunctionContainers.CreateCallback(function(info)
                second = second + info.amount
            end)
            SecurePrivateAuras.AddPrivateAuraUpdateCallback('player', callback)
            SecurePrivateAuras.AddPrivateAuraUpdateCallback('player', other)
            SecurePrivateAuras.AddPrivateAuraUpdateCallback('target', callback)
            SecurePrivateAuras.RemovePrivateAuraUpdateCallback('player', callback)
            collectgarbage('collect')
            assert(A_Admin.TriggerPrivateAuraUpdate('player', {}, {amount=2}) == 1)
            assert(first == 0 and second == 2)
            assert(A_Admin.TriggerPrivateAuraUpdate('target', {}, {amount=3}) == 1)
            assert(first == 3 and second == 2)
            SecurePrivateAuras.RemovePrivateAuraUpdateCallback('player', callback)
            SecurePrivateAuras.RemovePrivateAuraUpdateCallback('target', callback)
            assert(A_Admin.TriggerPrivateAuraUpdate('target', {}, {amount=5}) == 0)
        "#,
        )
        .unwrap();
    }
}

private_contract!(
    private_raid_boss_callbacks_do_not_dispatch_plain_functions,
    r#"
    local called = false
    SecurePrivateAuras.SetPrivateRaidBossMessageCallback(function() called = true end)
    local ok = pcall(A_Admin.TriggerPrivateRaidBossMessage, 'Warning', 'RAID_BOSS_EMOTE')
    assert(not ok, 'plain-function callbacks must not be dispatched')
    assert(not called, 'unsupported callback was invoked')
    "#
);

private_contract!(
    private_raid_boss_message_callback_replaces_and_clears,
    r#"
    local old, current = 0, 0
    SecurePrivateAuras.SetPrivateRaidBossMessageCallback(C_FunctionContainers.CreateCallback(function() old = old + 1 end))
    SecurePrivateAuras.SetPrivateRaidBossMessageCallback(C_FunctionContainers.CreateCallback(function(message, kind)
        assert(message == 'Warning' and kind == 'RAID_BOSS_EMOTE'); current = current + 1
    end))
    collectgarbage('collect')
    A_Admin.TriggerPrivateRaidBossMessage('Warning', 'RAID_BOSS_EMOTE')
    assert(old == 0 and current == 1)
    SecurePrivateAuras.SetPrivateRaidBossMessageCallback(nil)
    A_Admin.TriggerPrivateRaidBossMessage('Warning', 'RAID_BOSS_EMOTE')
    assert(current == 1)
    "#
);

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_objectives_project_existing_supplied_progress() {
    use wow_ui_sim::c_api::quest_objectives::{QuestObjective, QuestObjectiveProgress};
    let env = WowLuaEnv::new().unwrap();
    env.state()
        .borrow_mut()
        .quest_log_entries
        .objective_progress
        .insert(
            990001,
            QuestObjectiveProgress {
                objectives: vec![QuestObjective {
                    text: "Wolves: 1/3".into(),
                    objective_type: "monster".into(),
                    finished: false,
                    num_fulfilled: 1,
                    num_required: 3,
                    criteria_id: None,
                    optional: false,
                }],
                ..Default::default()
            },
        );
    env.exec("local rows = C_QuestLog.GetQuestObjectives(990001); assert(#rows == 1 and rows[1].numFulfilled == 1 and rows[1].numRequired == 3); assert(C_QuestLog.GetQuestObjectives(990002) == nil)").unwrap();
}

#[cfg(feature = "client-wowforever")]
mod forever {
    use super::*;
    contract!(
        cvars_are_loaded_before_the_lua_environment_is_published,
        "assert(C_CVar.AreCVarsLoaded() == true)"
    );
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    contract!(
        hidden_group_buffs_project_supplied_snapshot,
        "debug.getregistry().__wow_C_UnitAuras_hiddenGroupBuffs = {456}; local ids = C_UnitAuras.GetHiddenGroupBuffs(); assert(#ids == 1 and ids[1] == 456)"
    );
    // The old nil expectation became stale when lt-0a60 registered the Rust-backed APIs.
    contract!(
        forever_group_buff_settings_round_trip_two_alerts_and_hidden_ids,
        "C_UnitAuras.SetGroupBuffVisualAlerts({{spellID=123,visualValue=2},{spellID=789,visualValue=1}}); C_UnitAuras.SetHiddenGroupBuffs({456,654}); local rows=C_UnitAuras.GetGroupBuffVisualAlerts(); local hidden=C_UnitAuras.GetHiddenGroupBuffs(); assert(#rows==2 and rows[1].spellID==123 and rows[1].visualValue==2 and rows[2].spellID==789 and rows[2].visualValue==1 and #hidden==2 and hidden[1]==456 and hidden[2]==654)"
    );
    contract!(
        identity_secrecy_accepts_party_token_without_party,
        "assert(type(C_Secrets.ShouldUnitIdentityBeSecret) == 'function'); C_Secrets.ShouldUnitIdentityBeSecret('party1')"
    );
    contract!(
        invitation_candidates_validates_required_club_id,
        r#"
        local getCandidates = C_Club.GetInvitationCandidates
        assert(type(getCandidates) == 'function')
        local ok, message = pcall(getCandidates)
        local usage = 'Usage: local candidates = C_Club.GetInvitationCandidates([filter, maxResults, cursorPosition, allowFullMatch], clubId)'
        assert(not ok and string.find(message, usage, 1, true), tostring(message))
        ok, message = pcall(getCandidates, nil, nil, nil, nil, {})
        assert(not ok and string.find(message, usage, 1, true), tostring(message))
        "#
    );
    #[cfg(feature = "optional-tests")]
    #[test]
    fn invitation_candidates_return_inferred_empty_table() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            "local rows = C_Club.GetInvitationCandidates(nil, nil, nil, nil, 'unknown-club'); assert(type(rows) == 'table' and next(rows) == nil)",
        )
        .unwrap();
    }
    contract!(
        can_trade_skill_show_crafting_ui_is_registered,
        "assert(type(C_TradeSkillUI.CanTradeSkillShowCraftingUI) == 'function')"
    );
    contract!(
        hardcore_active_returns_false_when_rule_10_is_unset,
        "assert(type(C_GameRules.IsHardcoreActive) == 'function'); assert(C_GameRules.IsHardcoreActive() == false)"
    );
    #[cfg(feature = "optional-tests")]
    #[test]
    fn hardcore_active_reads_nonzero_native_rule_10() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("A_Admin.SetGameRule(Enum.GameRule.HardcoreRuleset, 1); assert(C_GameRules.IsHardcoreActive() == true)")
            .unwrap();
    }
    contract!(
        experience_preset_is_not_guessed,
        "assert(C_GameRules.GetForeverExperiencePreset() == nil)"
    );
    contract!(
        quest_timer_service_has_no_timers,
        "local timers = C_QuestLog.GetQuestTimers(); assert(type(timers) == 'table' and next(timers) == nil)"
    );
}
