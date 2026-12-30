#[cfg(feature = "client-retail")]
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn raid_finder_button_queues_selected_wing(env: &WowLuaEnv) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(RAID_FINDER_QUEUE_CASE).unwrap();
}
}

#[cfg(feature = "client-retail")]
const RAID_FINDER_QUEUE_CASE: &str = r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_GroupFinder'))
        A_Admin.SetManualClock(100)
        -- Prefork uses default catalog seeds, not the CLI's shipped scenario.
        A_Admin.SetPlayerLevel(80)
        local id1,name1=GetRFDungeonInfo(1)
        local id2,name2=GetRFDungeonInfo(2)
        assert(id1==416 and name1=="Mogu'shan Vaults" and id2==417 and name2=="Heart of Fear", 'default Raid Finder fixture missing')
        local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
        if pop then pop:GetButton2():Click() end
        PVEFrame_ToggleFrame('GroupFinderFrame', RaidFinderFrame)
        local function selectWing(name)
            RaidFinderQueueFrame.SelectionDropdown:OpenMenu()
            A_Admin.AdvanceTime(.2)
            local f = EnumerateFrames()
            while f do
                if f:IsVisible() and f:IsObjectType('Button') then
                    if f:GetText()==name then f:Click(); A_Admin.AdvanceTime(.2); return end
                    for _, r in ipairs({f:GetRegions()}) do
                        if r:IsObjectType('FontString') and r:GetText() == name then
                            f:Click(); A_Admin.AdvanceTime(.2); return
                        end
                    end
                end
                f = EnumerateFrames(f)
            end
            error('missing wing menu row: '..name)
        end
        for _, wing in ipairs({{416, "Mogu'shan Vaults"}, {417, 'Heart of Fear'}}) do
            selectWing(wing[2])
            assert(RaidFinderQueueFrame.raid == wing[1])
            local button = RaidFinderFrameFindRaidButton
            assert(button:IsVisible() and button:IsEnabled())
            button:Click(); A_Admin.AdvanceTime(.3)
            assert(GetLFGMode(LE_LFG_CATEGORY_RF) == 'queued', 'wing did not enter existing queue model')
            assert(button:GetText()==LEAVE_QUEUE, 'original button did not reflect the queue')
            local ids = GetLFGQueuedList(LE_LFG_CATEGORY_RF)
            local count = 0; for _ in pairs(ids) do count=count+1 end
            assert(ids[wing[1]] and count==1, 'wrong selected wing')
            button:Click(); A_Admin.AdvanceTime(.2)
            assert(GetLFGMode(LE_LFG_CATEGORY_RF,wing[1]) ~= 'queued')
            assert(button:GetText() ~= LEAVE_QUEUE and not GetLFGQueuedList(LE_LFG_CATEGORY_RF)[wing[1]])
        end
    "#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn supplied_entries_reach_selected_queue_status_rows(env: &WowLuaEnv) {
    env.exec(SUPPLIED_QUEUE_ROWS).expect("the selected QueueStatusFrame consumer must display supplied category entries");
}
}

#[cfg(feature = "client-retail")]
const SUPPLIED_QUEUE_ROWS: &str = r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_QueueStatusFrame'))
        A_Admin.SetLfgQueueData(
            {
                { categoryID = LE_LFG_CATEGORY_LAIR, entryID = 1203, hideName = true },
                { categoryID = LE_LFG_CATEGORY_LAIR, entryID = 2693, hideName = false },
                { categoryID = LE_LFG_CATEGORY_SCENARIO, entryID = 2693, hideName = false },
            },
            {}
        )

        local entries = C_LFGInfo.GetAllEntriesForCategory(LE_LFG_CATEGORY_LAIR)
        assert(#entries == 2 and entries[1] == 1203 and entries[2] == 2693,
            'queue category must retain both supplied entry IDs')
        assert(not C_LFGInfo.HideNameFromUI(9999), 'unsupplied entries default to visible')

        local menuMixin = MenuVariants.GetDefaultContextMenuMixin()
        local function assertQueueStatusTitle(category, entryID)
            local description = MenuUtil.CreateRootMenuDescription(menuMixin)
            QueueStatusDropdown_AddLFGButtons(description, category)
            local count = 0
            for _, row in description:EnumerateElementDescriptions() do
                count = count + 1
                assert(MenuUtil.GetElementText(row) == GetLFGDungeonInfo(entryID),
                    'queue-status title must resolve the supplied entry ID')
            end
            assert(count == 1, 'each category must produce one queue-status title row')
        end

        assertQueueStatusTitle(LE_LFG_CATEGORY_LAIR, 2693)
        assertQueueStatusTitle(LE_LFG_CATEGORY_SCENARIO, 2693)
        "#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn supplied_locks_reach_selected_group_finder_frame(env: &WowLuaEnv) {
    env.exec(
        r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_GroupFinder'))
        A_Admin.SetLfgQueueData(
            {},
            {
                { lfgID = 1203, reason = 1, hideEntry = false },
                { lfgID = 2693, reason = 2, hideEntry = true },
            }
        )
        LFGEventFrame_OnEvent(LFGEventFrame, 'LFG_LOCK_INFO_RECEIVED')
        assert(LFGLockList[1203].reason == 1 and not LFGLockList[1203].hideEntry,
            'GroupFinder frame must consume the first supplied lock row')
        assert(LFGLockList[2693].reason == 2 and LFGLockList[2693].hideEntry,
            'GroupFinder frame must consume the second supplied lock row')
        "#,
    )
    .expect("the selected GroupFinder frame must consume both supplied lock rows");
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn supplied_party_slot_selects_original_queue_menu(env: &WowLuaEnv) {
    env.exec("A_Admin.SetPartySize(2)").unwrap();
    for (slot, category) in [(1203, 8), (2693, 4)] {
        {
            let mut sim = env.state().borrow_mut();
            sim.is_party_lfg = true;
            sim.party_lfg_slot = Some((slot, category));
        }
        env.exec(&format!(r#"
            assert(C_AddOns.IsAddOnLoaded('Blizzard_QueueStatusFrame'))
            assert(C_AddOns.IsAddOnLoaded('Blizzard_LFGUtil'))
            local description = MenuUtil.CreateRootMenuDescription(MenuVariants.GetDefaultContextMenuMixin())
            QueueStatusDropdown_AddLFGButtons(description, {category})
            local title
            for _, row in description:EnumerateElementDescriptions() do title = row; break end
            assert(title and MenuUtil.GetElementText(title):find('|cff19ff19', 1, true), 'active party title must be green')
            assert(IsLFGModeActive({category}) and GetPartyLFGID() == {slot})
        "#)).unwrap();
    }
    assert_party_menu_observations(env);
}
}

#[cfg(feature = "client-retail")]
fn assert_party_menu_observations(env: &WowLuaEnv) {
    env.exec(
        r#"
        A_Admin.SetLfgPartySlot(1203, LE_LFG_CATEGORY_LAIR, true, false, true)
        assert(IsLFGModeActive(LE_LFG_CATEGORY_LAIR))
        local mode, submode = GetLFGMode(LE_LFG_CATEGORY_LAIR)
        assert(mode == 'lfgparty' and submode == 'teleport')
        assert(IsServerControlledBackfill() and not IsInLFDBattlefield())
        A_Admin.SetLfgPartySlot(1203, LE_LFG_CATEGORY_LAIR, false, true, false)
        mode, submode = GetLFGMode(LE_LFG_CATEGORY_LAIR)
        assert(mode == 'lfgparty' and submode == 'complete')
        assert(not IsServerControlledBackfill())
        A_Admin.SetLfgPartySlot(nil)
        assert(not IsLFGModeActive(LE_LFG_CATEGORY_LAIR))
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_category_loops_include_a_lair_queue(env: &WowLuaEnv) {
    let category: i32 = env.eval("return LE_LFG_CATEGORY_LAIR").unwrap();
    assert!(env.eval::<bool>("return not WillAcceptInviteRemoveQueues()").unwrap());
    let dungeon_id = {
        let mut sim = env.state().borrow_mut();
        let dungeon_id = sim.lfd_dungeons[0].dungeon_id;
        sim.lfg_active_categories.insert(category);
        sim.lfg_queued_dungeons.insert(category, [dungeon_id].into());
        dungeon_id
    };
    env.exec(&format!(r#"
        assert(WillAcceptInviteRemoveQueues(), 'an accepted invite must remove the lair queue')
        LFG_UpdateQueuedList()
        assert(LFGQueuedForList[LE_LFG_CATEGORY_LAIR][{dungeon_id}], 'the queued list must have the lair queue')
        assert(LFGListUtil_GetActiveQueueMessage(false) == CANNOT_DO_THIS_IN_PVE_QUEUE)
        QueueStatusFrame:Update()
        assert(QueueStatusFrame.statusEntriesPool:GetNumActive() == 1, 'the queue status must show the lair queue')
    "#)).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_original_lfg_current_expansion_follows_level(env: &WowLuaEnv) {
    env.exec(r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_GroupFinder'))
        A_Admin.SetPlayerLevel(75)
        assert(LFGListUtil_GetCurrentExpansion() == LE_EXPANSION_WAR_WITHIN)
        A_Admin.SetPlayerLevel(89)
        assert(LFGListUtil_GetCurrentExpansion() == LE_EXPANSION_LEVEL_CURRENT)
        assert(select('#', GetExpansionForLevel(0)) == 0)
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_finder_controls_follow_supplied_denials(env: &WowLuaEnv) {
    env.exec(r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_GroupFinder'))
        A_Admin.SetFinderAccess(false, 'Group service unavailable', true, '')
        HideUIPanel(PVEFrame)
        PVEFrame_ToggleFrame('GroupFinderFrame', LFDParentFrame)
        assert(not PVEFrame:IsShown(), 'denied Group Finder opened')

        A_Admin.SetFinderAccess(true, '', false, 'Dungeon queue unavailable')
        PVEFrame_ToggleFrame('GroupFinderFrame', RaidFinderFrame)
        assert(PVEFrame:IsShown(), 'allowed Group Finder did not open')
        local button = GroupFinderFrame.groupButton1
        assert(not button:IsEnabled() and button.tooltip == 'Dungeon queue unavailable',
            'Dungeon Finder did not display its separate denial')

        A_Admin.SetFinderAccess(true, '', true, '')
        A_Admin.FireEvent('LFG_UPDATE_RANDOM_INFO')
        assert(button:IsEnabled() and button.tooltip == nil, 'Dungeon Finder did not recover')
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_plunderstorm_tutorial_obeys_mainline_queue_capability(env: &WowLuaEnv) {
    let queues: i32 = env.eval("return Enum.EventRealmQueues.PlunderstormSolo").unwrap();
    env.state().borrow_mut().game_rules.event_realm_queues = queues;
    env.exec(r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_GroupFinder'))
        PLUNDERSTORM_QUEUE_FROM_MAINLINE_TUTORIAL_STATE = 0
        A_Admin.SetPlayerNPERestricted(false)
        local tutorial = assert(PlunderstormQueueTutorialFrame)
        A_Admin.SetMainlineLobbyQueueEnabled(false)
        tutorial:Hide(); tutorial:Show(); tutorial:OnShow()
        assert(not tutorial:IsShown())
        A_Admin.SetMainlineLobbyQueueEnabled(true)
        tutorial:Show(); tutorial:OnShow()
        assert(tutorial:IsShown())
        A_Admin.SetMainlineLobbyQueueEnabled(false)
        tutorial:OnShow()
        assert(not tutorial:IsShown())
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_lobby_queue_button_displays_membership(env: &WowLuaEnv) {
    env.exec(r#"
        assert(C_AddOns.LoadAddOn('Blizzard_PVPUI'))
        local button = CreateFrame('Button', nil, UIParent)
        Mixin(button, StartPlunderstormQueueButtonMixin)
        A_Admin.SetMainlineLobbyQueued(false)
        button:UpdateState()
        assert(button:GetText() == WOW_LABS_JOIN_QUEUE)
        A_Admin.SetMainlineLobbyQueued(true)
        button:UpdateState()
        assert(button:GetText() == WOW_LABS_LEAVE_QUEUE)
        A_Admin.SetMainlineLobbyQueued(false)
        button:UpdateState()
        assert(button:GetText() == WOW_LABS_JOIN_QUEUE)
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
const STOCK_LFG_CATEGORY_LUA: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_GroupFinder'))
    assert(C_AddOns.IsAddOnLoaded('Blizzard_QueueStatusFrame'))
    local function contains(list, id)
        for _, v in ipairs(list) do if v == id then return true end end
        return false
    end
    local order = GetLFDChoiceOrder()
    assert(#order > 0, 'choice order empty')
    local lfd = C_LFGInfo.GetAllEntriesForCategory(LE_LFG_CATEGORY_LFD)
    assert(#lfd > 0, 'stock LFD entries empty')
    for _, id in ipairs(order) do
        local _, _, _, _, _, _, _, _, _, _, _, _, players = GetLFGDungeonInfo(id)
        if id > 0 and players and players <= 5 then
            assert(contains(lfd, id), 'LFD entry missing: ' .. id)
        end
    end
    local rf = C_LFGInfo.GetAllEntriesForCategory(LE_LFG_CATEGORY_RF)
    local raids = 0
    for _, id in ipairs(order) do
        local name = GetLFGDungeonInfo(id)
        local _, _, _, _, _, _, _, _, _, _, _, _, players = GetLFGDungeonInfo(id)
        if name and players and players > 5 then
            raids = raids + 1
            assert(contains(rf, id), 'RF entry missing: ' .. id)
        end
    end
    assert(raids > 0, 'no raid rows in choice order')
    assert(#C_LFGInfo.GetAllEntriesForCategory(LE_LFG_CATEGORY_SCENARIO) == 0,
        'scenario category must stay empty without supplied entries')
    local menu = MenuUtil.CreateRootMenuDescription(MenuVariants.GetDefaultContextMenuMixin())
    QueueStatusDropdown_AddLFGButtons(menu, LE_LFG_CATEGORY_LFD)
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn stock_lfg_categories_publish_seeded_dungeon_entries(env: &WowLuaEnv) {
    env.exec(STOCK_LFG_CATEGORY_LUA).unwrap();
}
}
