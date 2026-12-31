//! Supplied Forever queries and the selected TimerunningUtil consumer.
#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn pet_crit_chances_read_independent_percentages() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetPetCombatStats(8.5, 13.25, 4, 2, -1)
        local melee, spell = GetPetCritChance()
        assert(melee == 8.5 and spell == 13.25)
        A_Admin.SetPetCombatStats(21.75, 3.5, 6, -2, 9)
        melee, spell = GetPetCritChance()
        assert(melee == 21.75 and spell == 3.5)
        assert(select('#', GetPetCritChance()) == 2)
    "#,
    )
    .unwrap();
}

#[test]
fn pet_dodge_reads_supplied_percentage() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetPetCombatStats(8.5, 13.25, 4.5, 2, -1)
        assert(GetPetDodgeChance() == 4.5)
        A_Admin.SetPetCombatStats(21.75, 3.5, 6.25, -2, 9)
        assert(GetPetDodgeChance() == 6.25)
    "#,
    )
    .unwrap();
}

#[test]
fn pet_melee_hit_reads_supplied_modifier() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetPetCombatStats(8.5, 13.25, 4, 2.5, -1)
        assert(GetPetHitChanceModifier() == 2.5)
        A_Admin.SetPetCombatStats(21.75, 3.5, 6, -2.25, 9)
        assert(GetPetHitChanceModifier() == -2.25)
    "#,
    )
    .unwrap();
}

#[test]
fn pet_spell_hit_reads_supplied_modifier() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetPetCombatStats(8.5, 13.25, 4, 2, -1.5)
        assert(GetPetSpellHitChanceModifier() == -1.5)
        A_Admin.SetPetCombatStats(21.75, 3.5, 6, -2, 9.25)
        assert(GetPetSpellHitChanceModifier() == 9.25)
    "#,
    )
    .unwrap();
}

#[test]
fn earned_talent_point_reads_lifetime_history() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetHasEarnedTalentPoint(false)
        assert(C_SpecializationInfo.HasPlayerEarnedATalentPoint() == false)
        A_Admin.SetHasEarnedTalentPoint(true)
        assert(C_SpecializationInfo.HasPlayerEarnedATalentPoint() == true)
        A_Admin.SetHasEarnedTalentPoint(false)
        assert(C_SpecializationInfo.HasPlayerEarnedATalentPoint() == false)
    "#,
    )
    .unwrap();
}

#[test]
fn selected_talent_button_reads_award_history() {
    let env = load_selected_game_ui();
    env.exec(
        r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_MicroMenu'))
        assert(TalentMicroButton.talentsOnly)
        A_Admin.SetHasEarnedTalentPoint(false)
        UpdateMicroButtons()
        assert(not TalentMicroButton:IsEnabled() and TalentMicroButton.minLevel ~= nil)
        A_Admin.SetHasEarnedTalentPoint(true)
        UpdateMicroButtons()
        assert(TalentMicroButton:IsEnabled() and TalentMicroButton.minLevel == nil)
        A_Admin.SetHasEarnedTalentPoint(false)
        UpdateMicroButtons()
        assert(not TalentMicroButton:IsEnabled() and TalentMicroButton.minLevel ~= nil)
    "#,
    )
    .unwrap();
}

#[test]
fn encounter_completion_reads_supplied_map_records() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetEncounterJournalMapEncounters(84, {
            {encounterID=101,mapX=0.25,mapY=0.5,completed=true},
            {encounterID=202,mapX=0.75,mapY=0.5,completed=false},
        })
        assert(C_EncounterJournal.IsEncounterComplete(101) == true)
        assert(C_EncounterJournal.IsEncounterComplete(202) == false)
        assert(C_EncounterJournal.IsEncounterComplete(303) == false)
        local rows = C_EncounterJournal.GetEncountersOnMap(84)
        assert(#rows == 2 and rows[1].encounterID == 101 and rows[2].encounterID == 202)
        A_Admin.SetEncounterJournalMapEncounters(84, {
            {encounterID=202,mapX=0.75,mapY=0.5,completed=true},
        })
        assert(C_EncounterJournal.IsEncounterComplete(101) == false)
        assert(C_EncounterJournal.IsEncounterComplete(202) == true)
        assert(#C_EncounterJournal.GetEncountersOnMap(84) == 1)
    "#,
    )
    .unwrap();
}

#[test]
fn a_map_encounter_has_its_place_and_its_journal_row() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local encounter = select(3, EJ_GetEncounterInfoByIndex(1, 63))
        local journal = { EJ_GetEncounterInfo(encounter) }
        A_Admin.SetEncounterJournalMapEncounters(291, {
            {encounterID=encounter,mapX=0.25,mapY=0.5,completed=false},
        })
        assert(select("#", EJ_GetMapEncounter(291, 1)) == 0, "another map answers only the journal")
        assert(select("#", EJ_GetMapEncounter(291, 2, true)) == 0)
        assert(select("#", EJ_GetMapEncounter(291, 1, true)) == 11)
        local x, y, instance, name, _, id = EJ_GetMapEncounter(291, 1, true)
        assert(x == 0.25 and y == 0.5 and instance == journal[6])
        assert(name == journal[1] and id == encounter)
        local ok, message = pcall(EJ_GetMapEncounter, 291)
        assert(not ok)
        assert(message:find("Usage: EJ_GetMapEncounter(mapID, index, fromJournal", 1, true))
        "##,
    )
    .unwrap();
}

#[test]
fn cursor_money_query_tracks_pickup_and_drop() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetMoney(1000)
        assert(CursorHasMoney() == false)
        PickupPlayerMoney(300)
        assert(CursorHasMoney() == true and GetCursorMoney() == 300)
        DropCursorMoney()
        assert(CursorHasMoney() == false and GetCursorMoney() == 0)
    "#,
    )
    .unwrap();
}

#[test]
fn cursor_spell_query_tracks_pickup_and_clear() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(CursorHasSpell() == false)
        C_Spell.PickupSpell(6603)
        assert(CursorHasSpell() == true)
        ClearCursor()
        assert(CursorHasSpell() == false)
    "#,
    )
    .unwrap();
}

#[test]
fn account_item_binding_reads_catalog_metadata() {
    let env = WowLuaEnv::new().unwrap();
    // The Forever client table has no account-bound item.
    let bandage = wow_ui_sim::items::ItemInfo {
        bonding: 9,
        ..wow_ui_sim::items::get_item(6451).unwrap().clone()
    };
    env.state()
        .borrow_mut()
        .item_overrides
        .insert(6451, bandage);
    env.exec(
        r#"
        assert(C_Item.IsItemBindToAccount(6451) == true)
        assert(C_Item.IsItemBindToAccount('item:6451') == true)
        assert(C_Item.IsItemBindToAccount(19019) == false)
        assert(C_Item.IsItemBindToAccount(99999999) == false)
    "#,
    )
    .unwrap();
}

#[test]
fn spell_maximum_applications_reads_supplied_spell_records() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetSpellMaxCumulativeAuraApplications(101, 7)
        A_Admin.SetSpellMaxCumulativeAuraApplications(202, 13)
        assert(C_Spell.GetSpellMaxCumulativeAuraApplications(101) == 7)
        assert(C_Spell.GetSpellMaxCumulativeAuraApplications(202) == 13)
        A_Admin.SetSpellMaxCumulativeAuraApplications(101, 9)
        assert(C_Spell.GetSpellMaxCumulativeAuraApplications(101) == 9)
    "#,
    )
    .unwrap();
}

#[test]
fn tiered_entrance_type_reads_distinct_supplied_types() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetTieredEntranceType(1)
        assert(C_DelvesUI.GetTieredEntranceType() == 1)
        A_Admin.SetTieredEntranceType(3)
        assert(C_DelvesUI.GetTieredEntranceType() == 3)
    "#,
    )
    .unwrap();
}

#[test]
fn perks_available_categories_read_supplied_catalog() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        assert(#C_PerksProgram.GetAvailableCategoryIDs() == 0)
        A_Admin.SetPerksProgramCategories('[{"ID":2,"displayName":"Mounts","defaultUIModelSceneID":17},{"ID":7,"displayName":"Pets","defaultUIModelSceneID":18}]')
        local ids = C_PerksProgram.GetAvailableCategoryIDs()
        assert(#ids == 2 and ids[1] == 2 and ids[2] == 7)
        A_Admin.SetPerksProgramCategories('[{"ID":11,"displayName":"Other","defaultUIModelSceneID":20}]')
        ids = C_PerksProgram.GetAvailableCategoryIDs()
        assert(#ids == 1 and ids[1] == 11)
    "#).unwrap();
}

#[test]
fn perks_category_info_reads_distinct_supplied_rows() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        A_Admin.SetPerksProgramCategories('[{"ID":2,"displayName":"Mounts","defaultUIModelSceneID":17},{"ID":7,"displayName":"Pets","defaultUIModelSceneID":18}]')
        local a = C_PerksProgram.GetCategoryInfo(2)
        local b = C_PerksProgram.GetCategoryInfo(7)
        assert(a.ID == 2 and a.displayName == 'Mounts' and a.defaultUIModelSceneID == 17)
        assert(b.ID == 7 and b.displayName == 'Pets' and b.defaultUIModelSceneID == 18)
        assert(C_PerksProgram.GetCategoryInfo(99) == nil)
    "#).unwrap();
}

#[test]
fn renown_info_reads_distinct_faction_levels() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetMajorFactionRenown(2507, 4, 20)
        A_Admin.SetMajorFactionRenown(2508, 9, 20)
        assert(C_MajorFactions.GetMajorFactionRenownInfo(2507).renownLevel == 4)
        assert(C_MajorFactions.GetMajorFactionRenownInfo(2508).renownLevel == 9)
        A_Admin.SetMajorFactionRenown(2507, 11, 20)
        assert(C_MajorFactions.GetMajorFactionRenownInfo(2507).renownLevel == 11)
    "#,
    )
    .unwrap();
}

#[test]
fn profiling_event_cpu_reads_supplied_snapshots() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetProfilingSnapshot(12.5, 7, 3.25, 2, 9.75)
        local time, count = GetEventCPUUsage()
        assert(time == 12.5 and count == 7)
        A_Admin.SetProfilingSnapshot(13.5, 10, 4.25, 3, 15.75)
        time, count = GetEventCPUUsage()
        assert(time == 13.5 and count == 10)
    "#,
    )
    .unwrap();
}

#[test]
fn profiling_function_cpu_reads_supplied_snapshots() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetProfilingSnapshot(12.5, 7, 3.25, 2, 9.75)
        local time, count = GetFunctionCPUUsage()
        assert(time == 3.25 and count == 2)
        A_Admin.SetProfilingSnapshot(13.5, 10, 4.25, 3, 15.75)
        time, count = GetFunctionCPUUsage()
        assert(time == 4.25 and count == 3)
    "#,
    )
    .unwrap();
}

#[test]
fn profiling_script_cpu_reads_supplied_snapshots() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetProfilingSnapshot(12.5, 7, 3.25, 2, 9.75)
        assert(GetScriptCPUUsage() == 9.75)
        A_Admin.SetProfilingSnapshot(13.5, 10, 4.25, 3, 15.75)
        assert(GetScriptCPUUsage() == 15.75)
    "#,
    )
    .unwrap();
}

#[test]
fn item_set_bonus_query_reads_distinct_supplied_relations() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetItemSetBonuses(70, 25, {111, 222})
        A_Admin.SetItemSetBonuses(70, 36, {333})
        local a = C_Item.GetSetBonusesForSpecializationByItemID(70, 25)
        local b = C_Item.GetSetBonusesForSpecializationByItemID(70, 36)
        assert(#a == 2 and a[1] == 111 and a[2] == 222)
        assert(#b == 1 and b[1] == 333)
        assert(C_Item.GetSetBonusesForSpecializationByItemID(71, 25) == nil)
    "#,
    )
    .unwrap();
}

#[test]
fn maw_power_link_reads_distinct_supplied_spell_ids() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetMawPowerLink(123, '|Hspell:123|h[One]|h')
        A_Admin.SetMawPowerLink(567, '|Hspell:567|h[Two]|h')
        assert(C_Spell.GetMawPowerLinkBySpellID(123) == '|Hspell:123|h[One]|h')
        assert(C_Spell.GetMawPowerLinkBySpellID(567) == '|Hspell:567|h[Two]|h')
        assert(C_Spell.GetMawPowerLinkBySpellID(890) == nil)
    "#,
    )
    .unwrap();
}

#[test]
fn active_timerunning_season_is_separate_from_player_season() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_TimerunningUI.GetActiveTimerunningSeasonID() == 0)
        A_Admin.SetActiveTimerunningSeasonID(3)
        A_Admin.SetTimerunningSeasonID(4)
        assert(C_TimerunningUI.GetActiveTimerunningSeasonID() == 3)
        A_Admin.SetActiveTimerunningSeasonID(8)
        assert(C_TimerunningUI.GetActiveTimerunningSeasonID() == 8)
    "#,
    )
    .unwrap();
}

#[test]
fn original_timerunning_util_selects_active_season_expansion() {
    let root = wow_ui_sim::client_profile::blizzard_ui_addons_dir();
    let toc = wow_ui_sim::toc::TocFile::from_file(
        &root.join("Blizzard_TimerunningUtil/Blizzard_TimerunningUtil.toc"),
    )
    .unwrap();
    assert!(
        toc.files
            .iter()
            .any(|path| path.to_string_lossy() == "Blizzard_TimerunningUtil.lua")
    );
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.exec(
        r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_TimerunningUtil'))
        assert(not C_Glue.IsOnGlueScreen())
        local seasons = Constants.TimerunningConsts
        A_Admin.SetTimerunningSeasonID(seasons.TIMERUNNING_SEASON_LEGION)
        A_Admin.SetActiveTimerunningSeasonID(seasons.TIMERUNNING_SEASON_NONE)
        assert(TimerunningUtil.GetTimerunningExpansion() == LE_EXPANSION_CLASSIC)
        A_Admin.SetActiveTimerunningSeasonID(seasons.TIMERUNNING_SEASON_PANDARIA)
        assert(TimerunningUtil.GetTimerunningExpansion() == LE_EXPANSION_MISTS_OF_PANDARIA)
        A_Admin.SetActiveTimerunningSeasonID(seasons.TIMERUNNING_SEASON_LEGION)
        assert(TimerunningUtil.GetTimerunningExpansion() == LE_EXPANSION_LEGION)
    "#,
    )
    .unwrap();
}

#[test]
fn item_stats_and_deltas_project_distinct_supplied_links() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_Item.GetItemStats('item:25') == nil)
        A_Admin.SetItemStats('item:25', {ITEM_MOD_STAMINA_SHORT = 7, ITEM_MOD_STRENGTH_SHORT = 13})
        A_Admin.SetItemStats('item:36', {ITEM_MOD_STAMINA_SHORT = 21, ITEM_MOD_AGILITY_SHORT = 6})
        local a, b = C_Item.GetItemStats('item:25'), C_Item.GetItemStats('item:36')
        assert(a.ITEM_MOD_STAMINA_SHORT == 7 and a.ITEM_MOD_STRENGTH_SHORT == 13)
        assert(b.ITEM_MOD_STAMINA_SHORT == 21 and b.ITEM_MOD_AGILITY_SHORT == 6)
        local delta = C_Item.GetItemStatDelta('item:25', 'item:36')
        assert(delta.ITEM_MOD_STAMINA_SHORT == -14 and delta.ITEM_MOD_STRENGTH_SHORT == 13)
        assert(delta.ITEM_MOD_AGILITY_SHORT == -6)
        local inverse = C_Item.GetItemStatDelta('item:36', 'item:25')
        assert(inverse.ITEM_MOD_STAMINA_SHORT == 14 and inverse.ITEM_MOD_AGILITY_SHORT == 6)
        assert(inverse.ITEM_MOD_STRENGTH_SHORT == -13)
        assert(C_Item.GetItemStatDelta('item:25', 'item:404') == nil)
    "#,
    )
    .unwrap();
}

#[test]
fn lfg_lock_queries_project_two_supplied_rows() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(#C_LFGInfo.GetLFDLockStates() == 0)
        A_Admin.SetLfgQueueData({}, {
            {lfgID = 1203, reason = 1, hideEntry = false},
            {lfgID = 1204, reason = 2, hideEntry = true},
        })
        local rows = C_LFGInfo.GetLFDLockStates()
        assert(#rows == 2 and rows[1].lfgID == 1203 and rows[2].lfgID == 1204)
        assert(rows[1].reason == 1 and rows[1].hideEntry == false)
        assert(rows[2].reason == 2 and rows[2].hideEntry == true)
        A_Admin.SetLfgQueueData({}, {})
        assert(#C_LFGInfo.GetLFDLockStates() == 0)
    "#,
    )
    .unwrap();
}

#[test]
fn social_squelch_reads_supplied_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_SocialRestrictions.IsSquelched() == false)
        A_Admin.SetSocialSquelched(true)
        assert(C_SocialRestrictions.IsSquelched() == true)
        A_Admin.SetSocialSquelched(false)
        assert(C_SocialRestrictions.IsSquelched() == false)
    "#,
    )
    .unwrap();
}

fn load_selected_game_ui() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env
}

#[test]
fn selected_map_util_reads_distinct_bounty_set_maps() {
    let env = load_selected_game_ui();
    env.exec(
        r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_FrameXMLUtil'))
        A_Admin.SetBountySetMaps(91001, {1414, 1415})
        A_Admin.SetBountySetMaps(91002, {1434})
        local a = MapUtil.GetBountySetMaps(91001)
        local b = MapUtil.GetBountySetMaps(91002)
        assert(#a == 2 and a[1] == 1414 and a[2] == 1415)
        assert(#b == 1 and b[1] == 1434)
        assert(#MapUtil.GetBountySetMaps(91003) == 0)
    "#,
    )
    .unwrap();
}

#[test]
fn selected_queue_status_uses_active_lfg_dungeon_name() {
    let env = load_selected_game_ui();
    env.exec(r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_QueueStatusFrame'))
        A_Admin.SetLfgQueueData({}, {})
        local function title()
            local description = MenuUtil.CreateRootMenuDescription(MenuVariants.GetDefaultContextMenuMixin())
            QueueStatusDropdown_AddLFGButtons(description, LE_LFG_CATEGORY_BATTLEFIELD)
            for _, row in description:EnumerateElementDescriptions() do
                return MenuUtil.GetElementText(row)
            end
        end
        A_Admin.SetActiveLfgDungeon(37)
        local a = GetLFGDungeonInfo(37)
        assert(a and a ~= '' and title() == a)
        A_Admin.SetActiveLfgDungeon(39)
        local b = GetLFGDungeonInfo(39)
        assert(b and b ~= '' and b ~= a and title() == b)
    "#).unwrap();
}

#[test]
fn loot_style_reads_current_game_rule() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        assert(Enum.LootMethodStyles.Mainline == 0 and Enum.LootMethodStyles.Vanilla == 1)
        assert(Enum.LootMethodStylesMeta.NumValues == 2 and Enum.LootMethodStyles.PersonalOnly == nil)
        A_Admin.SetGameRule('LootMethodStyle', Enum.LootMethodStyles.Mainline)
        assert(C_PartyInfo.GetLootMethodStyle() == Enum.LootMethodStyles.Mainline)
        A_Admin.SetGameRule('LootMethodStyle', Enum.LootMethodStyles.Vanilla)
        assert(C_PartyInfo.GetLootMethodStyle() == Enum.LootMethodStyles.Vanilla)
    "#).unwrap();
}

/// Clean room 403: each loot style allows its own methods.
#[test]
fn loot_methods_follow_the_loot_style() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local function check(style, expected)
            A_Admin.SetGameRule('LootMethodStyle', style)
            local available = C_PartyInfo.GetAvailableLootMethods()
            assert(#available == #expected, 'number of methods')
            local allowed = {}
            for index, method in ipairs(expected) do
                assert(available[index] == method, 'method ' .. index)
                allowed[method] = true
            end
            for method = 0, 5 do
                local wanted = allowed[method] == true
                assert(C_PartyInfo.IsLootMethodAvailable(method) == wanted, 'available ' .. method)
                -- The master looter needs a group.
                if method ~= Enum.LootMethod.Masterlooter then
                    local before = C_PartyInfo.GetLootMethod()
                    assert(C_PartyInfo.SetLootMethod(method) == wanted, 'set ' .. method)
                    local after = C_PartyInfo.GetLootMethod()
                    assert(after == (wanted and method or before), 'result ' .. method)
                end
            end
        end
        assert(C_PartyInfo.GetLootMethodStyle() == 1, 'the start value of Forever')
        check(1, {0, 1, 2, 3, 4})
        check(0, {5})
        check(nil, {5})
        check(2, {})
        "#,
    )
    .unwrap();
}

#[test]
fn expansion_landing_unlock_reads_supplied_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_PlayerInfo.IsExpansionLandingPageUnlockedForPlayer(11) == false)
        A_Admin.SetExpansionLandingPageUnlocked(true)
        assert(C_PlayerInfo.IsExpansionLandingPageUnlockedForPlayer(11) == true)
        assert(C_PlayerInfo.IsExpansionLandingPageUnlockedForPlayer(10) == false)
        A_Admin.SetExpansionLandingPageUnlocked(false)
        assert(C_PlayerInfo.IsExpansionLandingPageUnlockedForPlayer(11) == false)
    "#,
    )
    .unwrap();
}

#[test]
fn pet_table_species_queries_use_distinct_catalog_rows() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local a = C_PetJournal.GetPetInfoTableBySpeciesID(39)
        local b = C_PetJournal.GetPetInfoTableBySpeciesID(87)
        -- PetJournalPetInfo.petType is a luaIndex, not the zero-based DB2 enum.
        assert(a.speciesID == 39 and a.name == 'Mechanical Squirrel' and a.petType == 5)
        assert(b.speciesID == 87 and b.name == 'Sprite Darter Hatchling' and b.petType == 5)
        assert(C_PetJournal.GetPetInfoTableBySpeciesID(999999) == nil)
    "#,
    )
    .unwrap();
}

#[test]
fn pet_table_guid_queries_use_distinct_owned_records() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local guidA = C_PetJournal.GetPetInfoByIndex(1)
        local guidB = C_PetJournal.GetPetInfoByIndex(3)
        local a = C_PetJournal.GetPetInfoTableByPetID(guidA)
        local b = C_PetJournal.GetPetInfoTableByPetID(guidB)
        assert(a.speciesID == 39 and a.name == 'Mechanical Squirrel' and a.petLevel == 25)
        assert(b.speciesID == 68 and b.name == 'Great Horned Owl' and b.petLevel == 1)
        assert(C_PetJournal.GetPetInfoTableByPetID('BattlePet-0-FFFFFFFF') == nil)
    "#,
    )
    .unwrap();
}

const RAW_DEVICE_INPUT: &str = r#"
    A_Admin.SetGamePadRawDevices('[{"deviceID":7,"name":"Pad A","vendorID":1356,"productID":1476,"rawButtons":[true,false],"rawAxes":[0.25,-0.5]},{"deviceID":12,"name":"Pad B","vendorID":1118,"productID":654,"rawButtons":[false,true,true],"rawAxes":[0.75]}]')
"#;

#[test]
fn gamepad_device_ids_follow_supplied_device_order() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("assert(#C_GamePad.GetAllDeviceIDs() == 0)")
        .unwrap();
    env.exec(RAW_DEVICE_INPUT).unwrap();
    env.exec(
        r#"
        local ids = C_GamePad.GetAllDeviceIDs()
        assert(#ids == 2 and ids[1] == 7 and ids[2] == 12)
        A_Admin.SetGamePadRawDevices('[]')
        assert(#C_GamePad.GetAllDeviceIDs() == 0)
    "#,
    )
    .unwrap();
}

#[test]
fn gamepad_raw_state_reads_two_distinct_device_snapshots() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(RAW_DEVICE_INPUT).unwrap();
    env.exec(
        r#"
        local a = C_GamePad.GetDeviceRawState(7)
        local b = C_GamePad.GetDeviceRawState(12)
        assert(a.name == 'Pad A' and a.vendorID == 1356 and a.productID == 1476)
        assert(a.rawButtonCount == 2 and a.rawButtons[1] == true and a.rawButtons[2] == false)
        assert(a.rawAxisCount == 2 and a.rawAxes[1] == 0.25 and a.rawAxes[2] == -0.5)
        assert(b.name == 'Pad B' and b.vendorID == 1118 and b.productID == 654)
        assert(b.rawButtonCount == 3 and b.rawButtons[1] == false and b.rawButtons[3] == true)
        assert(b.rawAxisCount == 1 and b.rawAxes[1] == 0.75)
        assert(C_GamePad.GetDeviceRawState(99) == nil)
    "#,
    )
    .unwrap();
}

#[test]
fn selected_merchant_footer_reads_supplied_currency_rows() {
    let env = load_selected_game_ui();
    env.exec(
        r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_UIPanels_Game'))
        A_Admin.SetMerchantCurrencies('[1792,1602]')
        MerchantFrame_UpdateCurrencies()
        assert(MerchantExtraCurrencyInset:IsShown())
        assert(MerchantToken1.currencyID == 1792 and MerchantToken1:IsShown())
        assert(MerchantToken2.currencyID == 1602 and MerchantToken2:IsShown())
        A_Admin.SetMerchantCurrencies('[1602]')
        MerchantFrame_UpdateCurrencies()
        assert(MerchantToken1.currencyID == 1602 and MerchantToken1:IsShown())
        assert(not MerchantToken2:IsShown())
        A_Admin.SetMerchantCurrencies('[]')
        MerchantFrame_UpdateCurrencies()
        assert(not MerchantExtraCurrencyInset:IsShown() and not MerchantToken1:IsShown())
    "#,
    )
    .unwrap();
}

#[test]
fn stable_pet_spec_info_projects_supplied_catalog() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        assert(#C_StableInfo.GetAvailablePetSpecInfos() == 0)
        A_Admin.SetAvailablePetSpecInfos({
            {specID=17, specIndex=1, specializationName='Supplied One'},
            {specID=44, specIndex=2, specializationName='Supplied Two'},
        })
        local rows = C_StableInfo.GetAvailablePetSpecInfos()
        assert(#rows == 2 and rows[1].specID == 17 and rows[1].specIndex == 1)
        assert(rows[1].specializationName == 'Supplied One')
        assert(rows[2].specID == 44 and rows[2].specIndex == 2 and rows[2].specializationName == 'Supplied Two')
        A_Admin.SetAvailablePetSpecInfos(nil)
        assert(#C_StableInfo.GetAvailablePetSpecInfos() == 0)
    "#).unwrap();
}

#[test]
fn handheld_platform_reads_supplied_device_class() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetGlobalObservations('{"platformHandheld":true}')
        assert(PlatformIsHandheld() == true)
        A_Admin.SetGlobalObservations('{"platformHandheld":false}')
        assert(PlatformIsHandheld() == false)
    "#,
    )
    .unwrap();
}

#[test]
fn raid_role_display_reads_supplied_social_policy() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetGlobalObservations('{"displayRaidRolesInSocialFrame":true}')
        assert(ShouldDisplayRaidRolesInSocialFrame() == true)
        A_Admin.SetGlobalObservations('{"displayRaidRolesInSocialFrame":false}')
        assert(ShouldDisplayRaidRolesInSocialFrame() == false)
    "#,
    )
    .unwrap();
}

#[test]
fn raid_lock_support_is_distinct_from_enabled_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        A_Admin.SetWorldContentAvailability('{"raidLockExtensionSupported":true,"raidLockExtensionEnabled":false}')
        assert(C_RaidLocks.IsRaidLockExtendFeatureSupported() == true)
        assert(C_RaidLocks.IsRaidLockExtendFeatureEnabled() == false)
        A_Admin.SetWorldContentAvailability('{"raidLockExtensionSupported":false,"raidLockExtensionEnabled":false}')
        assert(C_RaidLocks.IsRaidLockExtendFeatureSupported() == false)
        assert(C_RaidLocks.IsRaidLockExtendFeatureEnabled() == false)
    "#).unwrap();
}

#[test]
fn report_player_query_reads_supplied_eligibility() {
    let env = load_selected_game_ui();
    env.exec(
        r#"
        local location = PlayerLocation:CreateFromGUID(UnitGUID('player'))
        assert(location and location:IsValid())
        A_Admin.SetReportPlayerEligibility(true)
        assert(C_ReportSystem.CanReportPlayer(location) == true)
        A_Admin.SetReportPlayerEligibility(false)
        assert(C_ReportSystem.CanReportPlayer(location) == false)
        assert(not pcall(C_ReportSystem.CanReportPlayer, nil))
    "#,
    )
    .unwrap();
}
