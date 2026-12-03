#[cfg(feature = "client-retail")]
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn supplied_entries_reach_selected_queue_status_rows(env: &WowLuaEnv) {
    env.exec(
        r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_QueueStatusFrame'))
        A_Admin.SetLfgQueueData(
            {
                { categoryID = LE_LFG_CATEGORY_LAIR, entryID = 1203, hideName = true },
                { categoryID = LE_LFG_CATEGORY_LAIR, entryID = 1204, hideName = false },
                { categoryID = LE_LFG_CATEGORY_SCENARIO, entryID = 1204, hideName = false },
            },
            {}
        )

        local entries = C_LFGInfo.GetAllEntriesForCategory(LE_LFG_CATEGORY_LAIR)
        assert(#entries == 2 and entries[1] == 1203 and entries[2] == 1204,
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

        assertQueueStatusTitle(LE_LFG_CATEGORY_LAIR, 1204)
        assertQueueStatusTitle(LE_LFG_CATEGORY_SCENARIO, 1204)
        "#,
    )
    .expect("the selected QueueStatusFrame consumer must display supplied category entries");
}
}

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
                { lfgID = 1204, reason = 2, hideEntry = true },
            }
        )
        LFGEventFrame_OnEvent(LFGEventFrame, 'LFG_LOCK_INFO_RECEIVED')
        assert(LFGLockList[1203].reason == 1 and not LFGLockList[1203].hideEntry,
            'GroupFinder frame must consume the first supplied lock row')
        assert(LFGLockList[1204].reason == 2 and LFGLockList[1204].hideEntry,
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
    for (slot, category) in [(1203, 8), (1204, 4)] {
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
    env.exec(r#"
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
    "#).unwrap();
}
