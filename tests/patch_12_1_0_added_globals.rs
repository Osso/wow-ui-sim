//! Retail 12.1.0 added Global API functions: state-backed behavior.
//! Tests without a `client-retail` cfg also run on Forever, whose generated
//! documentation declares the same function blocks byte-identically.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn eval_ok(env: &WowLuaEnv, code: &str) {
    let result: String = env.eval(code).unwrap();
    assert_eq!(result, "ok");
}

#[cfg(feature = "client-retail")]
#[test]
fn discord_user_name_reads_known_users() {
    let env = WowLuaEnv::new().unwrap();
    env.state()
        .borrow_mut()
        .discord
        .user_names
        .insert("123456789".to_string(), "Moira".to_string());
    eval_ok(
        &env,
        r#"
        if C_Discord.GetDiscordUserName(123456789) ~= "Moira" then return "numeric" end
        if C_Discord.GetDiscordUserName("123456789") ~= "Moira" then return "string" end
        if C_Discord.GetDiscordUserName(42) ~= "" then return "unknown" end
        return "ok"
        "#,
    );
}

#[test]
fn battle_net_search_friends_filters_seeded_friends() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().bnet_friends[1].friend_tags = vec!["raid".to_string()];
    let search = |fields: &str| -> String {
        env.eval(&format!(
            r#"
            local info = {{ searchText = "", isOnline = false, isOffline = false, isDND = false,
                isAFK = false, isInQueue = false, isAvailableForQueue = false, tags = {{}} }}
            for key, value in pairs({{ {fields} }}) do info[key] = value end
            return table.concat(C_BattleNet.SearchFriends(info), ",")
            "#
        ))
        .unwrap()
    };
    let uther = crate::common::bnet_friend_index(&env, "Uther").to_string();
    let thrall = crate::common::bnet_friend_index(&env, "Thrall").to_string();
    assert_eq!(search(""), "1,2");
    assert_eq!(search(r#"searchText = "THR""#), thrall);
    assert_eq!(search(r#"searchText = "lightbringer""#), uther);
    assert_eq!(search("isOnline = true"), uther);
    assert_eq!(search("isOffline = true"), thrall);
    assert_eq!(search("isOnline = true, isOffline = true"), "1,2");
    assert_eq!(search(r#"tags = { "raid" }"#), thrall);
    assert_eq!(search("isInQueue = true"), "");
}

#[test]
fn title_friend_requests_record_by_name_and_club_member() {
    use wow_ui_sim::lua_api::state::GuildMember;
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().world.guild_members = vec![
        GuildMember {
            name: "Uther".to_string(),
            guid: None,
            rank_index: 1,
            online: true,
            offline_hours: 0,
        },
        GuildMember {
            name: "Jaina".to_string(),
            guid: None,
            rank_index: 2,
            online: false,
            offline_hours: 0,
        },
    ];
    env.exec(
        r#"
        C_BattleNet.SendTitleFriendInviteByName("  Varian ")
        C_BattleNet.SendTitleFriendInviteByName("varian")
        C_BattleNet.SendTitleFriendInviteByName("")
        local ids = C_Club.GetClubMembers('guild-0')
        C_Club.SendTitleFriendRequest("guild-0", ids[2])
        C_Club.SendTitleFriendRequest("guild-0", ids[1])
        C_Club.SendTitleFriendRequest("guild-0", 'missing-member')
        C_Club.SendTitleFriendRequest("other-club", ids[2])
        "#,
    )
    .unwrap();
    assert_eq!(
        env.state().borrow().title_friend_requests,
        vec!["Varian".to_string(), "Jaina".to_string()]
    );
}

#[test]
fn battle_net_high_res_toggle_follows_installed_textures() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"SetCVar("useHighResTextures", "0")"#).unwrap();
    let before: bool = env
        .eval("return C_BattleNet.CanToggleHighResTexturesWithoutClientReload()")
        .unwrap();
    env.exec(r#"SetCVar("useHighResTextures", "1")"#).unwrap();
    let after: bool = env
        .eval("return C_BattleNet.CanToggleHighResTexturesWithoutClientReload()")
        .unwrap();
    assert!(!before);
    assert!(after);
}

#[cfg(feature = "lair-state-queries")]
#[test]
fn delves_lair_state_drives_lair_and_matchmade_raid_queries() {
    let env = WowLuaEnv::new().unwrap();
    let probe = r#"
        return string.format("%s %s %s %s", tostring(C_DelvesUI.HasActiveLair()),
            tostring(C_DelvesUI.HasActiveLFGLair()), tostring(C_DelvesUI.IsInLair()),
            tostring(C_LFGInfo.IsInMatchmadeRaidWithoutRoleRequirements()))
    "#;
    let idle: String = env.eval(probe).unwrap();
    assert_eq!(idle, "false false false false");
    env.state().borrow_mut().has_active_lair = true;
    let premade: String = env.eval(probe).unwrap();
    assert_eq!(premade, "true false false false");
    {
        let mut state = env.state().borrow_mut();
        state.active_lair_is_lfg = true;
        state.has_active_delve = true;
    }
    let inside: String = env.eval(probe).unwrap();
    assert_eq!(inside, "true true true false");
    {
        let mut state = env.state().borrow_mut();
        let template = state.party_members[0].clone();
        state.party_members = vec![template; 6];
        state.party_group_active = true;
    }
    let raid: String = env.eval(probe).unwrap();
    assert_eq!(raid, "true true true true");
}

#[cfg(feature = "client-retail")]
#[test]
fn spell_last_category_cooldown_source_tracks_latest_start() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut state = env.state().borrow_mut();
        state.spell_cooldown_categories.insert(19750, 77);
        state.spell_cooldown_categories.insert(642, 77);
        state.spell_cooldown_item_sources.insert(642, 5512);
    }
    eval_ok(
        &env,
        r#"
        if select('#', C_Spell.GetLastCategoryCooldownSource(77)) ~= 0 then return "idle" end
        A_Admin.SetSpellCooldown(19750, 30)
        local spellID, itemID = C_Spell.GetLastCategoryCooldownSource(77)
        if spellID ~= 19750 or itemID ~= nil then return "first" end
        return "ok"
        "#,
    );
    std::thread::sleep(std::time::Duration::from_millis(5));
    eval_ok(
        &env,
        r#"
        A_Admin.SetSpellCooldown(642, 30)
        local spellID, itemID = C_Spell.GetLastCategoryCooldownSource(77)
        if spellID ~= 642 or itemID ~= 5512 then return "latest" end
        if select('#', C_Spell.GetLastCategoryCooldownSource(78)) ~= 0 then return "other" end
        return "ok"
        "#,
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn spell_description_for_item_location_uses_spell_text() {
    let env = WowLuaEnv::new().unwrap();
    eval_ok(
        &env,
        r#"
        local location = { equipmentSlotIndex = 16 }
        local plain = C_Spell.GetSpellDescription(19750)
        if plain == "" then return "fixture" end
        if C_Spell.GetSpellDescriptionForItemLocation(19750, location) ~= plain then
            return "description"
        end
        if C_Spell.GetSpellDescriptionForItemLocation(3, location) ~= "" then
            return "no simulator record"
        end
        if select('#', C_Spell.GetSpellDescriptionForItemLocation(999999999, location)) ~= 0 then
            return "unknown"
        end
        return "ok"
        "#,
    );
}

/// Recipe 1236057 makes the scrolls 243952 (enchant 7962) and 243953 (enchant 7963).
#[cfg(feature = "retail-12-1-0")]
#[test]
fn the_item_selects_the_enchant_of_a_recipe_text() {
    let env = WowLuaEnv::new().unwrap();
    eval_ok(
        &env,
        r#"
        A_Admin.ClearBags()
        local function text(item)
            A_Admin.AddBagItem(0, 1, item, 1)
            return C_Spell.GetSpellDescriptionForItemLocation(1236057, { bagID = 0, slotIndex = 1 })
        end
        local default = C_Spell.GetSpellDescription(1236057)
        local low, high, other = text(243952), text(243953), text(6948)
        if low ~= default or other ~= default then return "default: " .. low .. " / " .. other end
        if not low:find("15", 1, true) or low:find("19", 1, true) then return "low: " .. low end
        if not high:find("19", 1, true) or high:find("15", 1, true) then return "high: " .. high end
        return "ok"
        "#,
    );
}

#[test]
fn cancel_aura_by_instance_id_removes_player_buff_and_fires_unit_aura() {
    let env = WowLuaEnv::new().unwrap();
    eval_ok(
        &env,
        r#"
        A_Admin.ClearBuffs()
        A_Admin.AddBuff(21562, "Power Word: Fortitude", 135987, 0, 0)
        A_Admin.AddDebuff(589, "Shadow Word: Pain", 136207, 18, 0, "Magic")
        local buff = C_UnitAuras.GetAuraDataBySpellName("player", "Power Word: Fortitude")
        local debuff = C_UnitAuras.GetAuraDataBySpellName("player", "Shadow Word: Pain")
        local removed
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UNIT_AURA")
        frame:SetScript("OnEvent", function(_, _, unit, info)
            removed = unit == "player" and info.removedAuraInstanceIDs and info.removedAuraInstanceIDs[1]
        end)
        C_UnitAuras.CancelAuraByInstanceID("player", debuff.auraInstanceID)
        if removed ~= nil then return "debuff-event" end
        if not C_UnitAuras.GetAuraDataByAuraInstanceID("player", debuff.auraInstanceID) then
            return "debuff-removed"
        end
        C_UnitAuras.CancelAuraByInstanceID("player", buff.auraInstanceID)
        if removed ~= buff.auraInstanceID then return "event" end
        if C_UnitAuras.GetAuraDataByAuraInstanceID("player", buff.auraInstanceID) then
            return "buff-kept"
        end
        return "ok"
        "#,
    );
}

#[cfg(feature = "temporary-enchant-cancel")]
#[test]
fn cancel_temporary_enchantment_clears_only_temporary_weapon_enchants() {
    use wow_ui_sim::c_api::weapon_enchants::{TEMPORARY_ENCHANT_TYPE, WeaponEnchant};
    let env = WowLuaEnv::new().unwrap();
    let enchant = |enchant_type, enchant_id| WeaponEnchant {
        enchant_type,
        time_left: 60_000.0,
        charges: 0,
        enchant_id,
        icon_id: 0,
    };
    {
        let mut state = env.state().borrow_mut();
        state.weapon_enchants[0] = vec![enchant(TEMPORARY_ENCHANT_TYPE, 7001), enchant(1, 3368)];
        state.weapon_enchants[1] = vec![enchant(TEMPORARY_ENCHANT_TYPE, 7002)];
    }
    env.exec("C_PaperDollInfo.CancelTemporaryEnchantment(16); C_PaperDollInfo.CancelTemporaryEnchantment(5)")
        .unwrap();
    let state = env.state().borrow();
    let main_hand: Vec<u32> = state.weapon_enchants[0]
        .iter()
        .map(|e| e.enchant_id)
        .collect();
    let off_hand: Vec<u32> = state.weapon_enchants[1]
        .iter()
        .map(|e| e.enchant_id)
        .collect();
    assert_eq!(main_hand, vec![3368]);
    assert_eq!(off_hand, vec![7002]);
}

#[cfg(feature = "client-retail")]
#[test]
fn transmog_slot_availability_follows_player_class() {
    let env = WowLuaEnv::new().unwrap();
    let probe = r#"
        local S = Enum.TransmogOutfitSlot
        return string.format("%s %s %s %s", tostring(C_TransmogOutfitInfo.CanPlayerTransmogSlot(S.Head)),
            tostring(C_TransmogOutfitInfo.CanPlayerTransmogSlot(S.WeaponMainHand)),
            tostring(C_TransmogOutfitInfo.CanPlayerTransmogSlot(S.WeaponRanged)),
            tostring(C_TransmogOutfitInfo.CanPlayerTransmogSlot(99)))
    "#;
    env.state().borrow_mut().player.class_index = 2;
    let paladin: String = env.eval(probe).unwrap();
    assert_eq!(paladin, "true true false false");
    env.state().borrow_mut().player.class_index = 3;
    let hunter: String = env.eval(probe).unwrap();
    assert_eq!(hunter, "true true true false");
}

#[cfg(feature = "client-retail")]
#[test]
fn transmog_enabled_reads_supplied_availability() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().transmog_availability.enabled = Some(true);
    let enabled: bool = env
        .eval("return C_TransmogOutfitInfo.IsTransmogEnabled()")
        .unwrap();
    env.state().borrow_mut().transmog_availability.enabled = Some(false);
    let disabled: bool = env
        .eval("return C_TransmogOutfitInfo.IsTransmogEnabled()")
        .unwrap();
    assert!(enabled);
    assert!(!disabled);
}

#[cfg(feature = "client-retail")]
#[test]
fn roleset_filters_round_trip_through_active_lists() {
    let env = WowLuaEnv::new().unwrap();
    eval_ok(
        &env,
        r#"
        if #C_Roleset.GetActiveBlockedRolesets() ~= 0 then return "initial-blocked" end
        if #C_Roleset.GetActiveAllowedRolesets() ~= 0 then return "initial-allowed" end
        C_Roleset.ApplyRolesetFilters({ "minimap", "microMenu" }, { "encounterUI" })
        local blocked = C_Roleset.GetActiveBlockedRolesets()
        local allowed = C_Roleset.GetActiveAllowedRolesets()
        if table.concat(blocked, ",") ~= "minimap,microMenu" then return "blocked" end
        if table.concat(allowed, ",") ~= "encounterUI" then return "allowed" end
        blocked[1] = "mutated"
        if C_Roleset.GetActiveBlockedRolesets()[1] ~= "minimap" then return "copy" end
        C_Roleset.ApplyRolesetFilters({}, { "unitFrames" })
        if #C_Roleset.GetActiveBlockedRolesets() ~= 0 then return "cleared" end
        if C_Roleset.GetActiveAllowedRolesets()[1] ~= "unitFrames" then return "replaced" end
        return "ok"
        "#,
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn recent_allies_search_filters_text_status_and_interests() {
    use wow_ui_sim::c_api::c_recent_allies::{
        RecentAllyCharacterData, RecentAllyData, RecentAllyInteractionData, RecentAllyStateData,
    };
    let ally = |name: &str, online: bool, dnd: bool, note: Option<&str>| RecentAllyData {
        state_data: RecentAllyStateData {
            is_online: online,
            is_dnd: dnd,
            is_afk: false,
            is_converted_legacy_friend: false,
            pin_expiration_date: None,
            friend_request_sent_this_session: false,
            current_location: None,
        },
        character_data: RecentAllyCharacterData {
            guid: format!("Player-1-{name}"),
            name: name.to_string(),
            full_name: format!("{name}-Realm"),
            realm_name: "Realm".to_string(),
            level: 80,
            class_id: 2,
            race_id: 1,
            sex: 2,
        },
        interaction_data: RecentAllyInteractionData {
            interactions: Vec::new(),
            note: note.map(str::to_string),
        },
    };
    let env = WowLuaEnv::new().unwrap();
    {
        let mut state = env.state().borrow_mut();
        state.recent_allies.enabled = true;
        state.recent_allies.entries = vec![
            ally("Aster", true, false, Some("tank for keys")),
            ally("Birch", false, false, None),
            ally("Cedar", true, true, None),
        ];
    }
    let search = |fields: &str| -> String {
        env.eval(&format!(
            r#"
            local info = {{ searchText = "", isOnline = false, isDND = false, isAFK = false,
                isOffline = false, interests = {{}} }}
            for key, value in pairs({{ {fields} }}) do info[key] = value end
            local names = {{}}
            for _, ally in ipairs(C_RecentAllies.SearchRecentAllies(info)) do
                names[#names + 1] = ally.characterData.name
            end
            return table.concat(names, ",")
            "#
        ))
        .unwrap()
    };
    assert_eq!(search(""), "Aster,Birch,Cedar");
    assert_eq!(search(r#"searchText = "TANK""#), "Aster");
    assert_eq!(search(r#"searchText = "birch-realm""#), "Birch");
    assert_eq!(search("isOffline = true"), "Birch");
    assert_eq!(search("isDND = true, isOffline = true"), "Birch,Cedar");
    assert_eq!(search("interests = { 1 }"), "");
    env.state().borrow_mut().recent_allies.enabled = false;
    assert_eq!(search(""), "");
}

#[cfg(feature = "quest-hub-relations")]
#[test]
fn quest_hub_relation_reads_hub_quests() {
    let env = WowLuaEnv::new().unwrap();
    env.state()
        .borrow_mut()
        .quest_hub_related_quests
        .insert(7001, [84001, 84002].into_iter().collect());
    eval_ok(
        &env,
        r#"
        if C_QuestHub.IsQuestCurrentlyRelatedToHub(84001, 7001) ~= true then return "related" end
        if C_QuestHub.IsQuestCurrentlyRelatedToHub(84003, 7001) ~= false then return "other-quest" end
        if C_QuestHub.IsQuestCurrentlyRelatedToHub(84001, 7002) ~= false then return "other-hub" end
        return "ok"
        "#,
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn initiative_task_reward_scaling_applies_task_scale() {
    let env = WowLuaEnv::new().unwrap();
    env.state()
        .borrow_mut()
        .neighborhood_task_reward_scales
        .insert(55, 1.5);
    eval_ok(
        &env,
        r#"
        if C_NeighborhoodInitiative.GetInitiativeTaskRewardScaling(55, 10) ~= 15 then return "scaled" end
        if C_NeighborhoodInitiative.GetInitiativeTaskRewardScaling(55, 3) ~= 4 then return "floor" end
        if C_NeighborhoodInitiative.GetInitiativeTaskRewardScaling(56, 10) ~= 10 then return "unscaled" end
        return "ok"
        "#,
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn random_training_ground_joins_queue_battlefield() {
    let env = WowLuaEnv::new().unwrap();
    eval_ok(
        &env,
        r#"
        QueueUpdates=0
        local listener=CreateFrame('Frame')
        listener:RegisterEvent('UPDATE_BATTLEFIELD_STATUS')
        listener:SetScript('OnEvent',function() QueueUpdates=QueueUpdates+1 end)
        C_PvP.JoinRandomTrainingGroundBG()
        local status, name = GetBattlefieldStatus(1)
        if status ~= "queued" or name ~= "Random Training Ground" then return "bg:" .. tostring(name) end
        C_PvP.JoinRandomTrainingGroundArena()
        status, name = GetBattlefieldStatus(1)
        if status ~= "queued" or name ~= "Random Training Ground Arena" then return "arena" end
        return "ok"
        "#,
    );
    assert_eq!(env.eval::<i32>("return QueueUpdates").unwrap(), 2);
}

#[cfg(feature = "fullscreen-browser-close")]
#[test]
fn close_fullscreen_browser_is_callable_without_browser() {
    let env = WowLuaEnv::new().unwrap();
    let returned: i32 = env
        .eval("return select('#', C_Browser.CloseFullscreenBrowser())")
        .unwrap();
    assert_eq!(returned, 0);
}
