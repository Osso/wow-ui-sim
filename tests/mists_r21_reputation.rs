#![cfg(feature = "client-mists")]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use wow_ui_sim::lua_api::WowLuaEnv;

fn supply_rows(env: &WowLuaEnv) {
    env.exec(r#"
        local state = __wow_reputation_state
        state.factions = {
            { name = 'Pandaria', factionID = 0, reaction = 4, isHeader = true, headerSortValue = 5 },
            { name = 'Shado-Pan', factionID = 1270, reaction = 6, bottom = 0, top = 12000, standing = 3300 },
            { name = 'Golden Lotus', factionID = 1269, reaction = 5, bottom = 0, top = 6000, standing = 1250 },
            { name = 'Alliance', factionID = 0, reaction = 4, isHeader = true, headerSortValue = 4 },
            { name = 'Stormwind', factionID = 72, reaction = 7, bottom = 0, top = 21000, standing = 9400 },
        }
    "#).unwrap();
}

#[test]
fn mists_r21_reputation_original_frame_tracks_header_visibility() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, _| {
        supply_rows(env);
        env.exec(r#"
            local source = debug.getinfo(ReputationFrame_Update, 'S').source:gsub('\\', '/')
            assert(source:find('Blizzard_UIPanels_Game/Classic/ReputationFrame.lua', 1, true), source)
            ReputationFrame_Update()
            local factionCount = GetNumFactions()
            assert(factionCount == 5,
                'supplied full list: legacy=' .. tostring(factionCount) ..
                ' model=' .. tostring(C_Reputation.GetNumFactions()) ..
                ' rows=' .. tostring(#__wow_reputation_state.factions) ..
                ' source=' .. debug.getinfo(GetNumFactions, 'S').source)
            assert(ReputationBar2FactionName:GetText() == 'Golden Lotus', 'first supplied faction')
            CollapseFactionHeader(1)
            ReputationFrame_Update()
            assert(GetNumFactions() == 3, 'collapsed visible count')
            assert(ReputationBar2FactionName:GetText() == 'Alliance', 'second visible header')
            assert(ReputationBar3FactionName:GetText() == 'Stormwind', 'remaining visible faction')
            assert(not ReputationBar4:IsShown(), 'hidden rows must not remain in the frame')
            local hiddenRows = {}
            for index = 4, 5 do
                hiddenRows[GetFactionInfo(index)] = true
            end
            assert(hiddenRows['Golden Lotus'] and hiddenRows['Shado-Pan'],
                'hidden rows remain reachable without an order guarantee')
            assert(C_Reputation.GetFactionDataByIndex(2).name == 'Alliance',
                'C_Reputation shares the visible prefix')
            ExpandFactionHeader(999)
            ReputationFrame_Update()
            assert(GetNumFactions() == 5 and ReputationBar5:IsShown(), 'invalid expand means all')
            CollapseFactionHeader(2)
            ReputationFrame_Update()
            assert(GetNumFactions() == 2, 'non-header collapse means all')
            assert(ReputationBar2FactionName:GetText() == 'Alliance')
            ExpandFactionHeader(0)
            ReputationFrame_Update()
            assert(GetNumFactions() == 5, 'zero expands all')
        "#).unwrap();
    });
}

#[test]
fn mists_r21_reputation_headers_follow_native_sort_keys() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        __wow_reputation_state.factions = {
            { name = 'Zulu', factionID = 0, isHeader = true, headerSortValue = 7 },
            { name = 'Zulu', factionID = 82, isHeader = true, headerSortValue = 7 },
            { name = 'Alpha', factionID = 0, isHeader = true, headerSortValue = 7 },
            { name = 'Previous Expansion', factionID = 0, isHeader = true, headerSortValue = 6 },
            { name = 'Special', factionID = 0, isHeader = true, headerSortValue = 0, isSpecialHeader = true },
        }
        assert(GetNumFactions() == 5)
        assert(GetFactionInfo(1) == 'Special', 'special header sorts first')
        assert(GetFactionInfo(2) == 'Alpha', 'numeric header field sorts descending')
        assert(GetFactionInfo(3) == 'Zulu' and select(14, GetFactionInfo(3)) == 82,
            'same-value headers sort by name, then record-backed first')
        assert(GetFactionInfo(4) == 'Zulu' and select(14, GetFactionInfo(4)) == 0)
        assert(GetFactionInfo(5) == 'Previous Expansion')
    "#).unwrap();
}

#[test]
fn mists_r21_reputation_tuple_counts_fallback_and_selection() {
    let env = WowLuaEnv::new().unwrap();
    supply_rows(&env);
    env.exec(
        r#"
        assert(select('#', GetFactionInfo(2)) == 16, 'normal row has 16 results')
        local faction = {GetFactionInfo(2)}
        assert(faction[15] == false and faction[16] == false, 'two booleans end the row')
        assert(select('#', GetFactionInfo(1)) == 14, 'header without a record has 14 results')
        local header = {GetFactionInfo(1)}
        assert(header[1] == 'Pandaria' and header[2] == '' and header[3] == 1)
        assert(header[4] == 0 and header[5] == 0 and header[6] == 0)
        assert(header[9] == true and header[10] == false and header[14] == 0)
        for _, i in ipairs({7, 8, 11, 12, 13}) do assert(header[i] == nil, i) end
        assert(not pcall(GetFactionInfo, {}))
        for _, index in ipairs({0, -1, 6, 999}) do
            assert(select('#', GetFactionInfo(index)) == 13, 'fallback has 13 results')
            local row = {GetFactionInfo(index)}
            assert(row[1] == nil and row[2] == nil and row[3] == 1)
            assert(row[4] == 0 and row[5] == 0 and row[6] == 0)
            for i = 7, 13 do assert(row[i] == nil, 'fallback tail is nil') end
        end
        SetSelectedFaction(5)
        assert(GetSelectedFaction() == 5)
        SetSelectedFaction(99)
        assert(GetSelectedFaction() == 0, 'an index outside the list clears')
        SetSelectedFaction(5)
        CollapseFactionHeader(1)
        assert(GetSelectedFaction() == 3, 'selection follows faction identity')
        ExpandAllFactionHeaders()
        assert(GetSelectedFaction() == 5)
        CollapseAllFactionHeaders()
        assert(GetNumFactions() == 2)
        ExpandAllFactionHeaders()
        assert(GetNumFactions() == 5)
        __wow_reputation_state.factions = {}
        assert(GetNumFactions() == 0 and GetSelectedFaction() == 0)
    "#,
    )
    .unwrap();
}

#[test]
fn mists_r21_watched_faction_setter_uses_backing_row_slots() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        __wow_reputation_state.factions = {
            { name = 'Pandaria', factionID = 0, isHeader = true, headerSortValue = 5 },
            { name = 'Shado-Pan', factionID = 1270, reputationIndex = 413, isChild = true },
            { name = 'Golden Lotus', factionID = 1269, reputationIndex = 412, isChild = true },
            { name = 'Alliance', factionID = 0, isHeader = true, headerSortValue = 4 },
            { name = 'Stormwind', factionID = 72, reputationIndex = 92, isChild = true },
        }
        CollapseFactionHeader(1)
        assert(GetNumFactions() == 3)
        "#,
    )
    .unwrap();

    for index in [3, 4, 5] {
        let expected_slot: i32 = env
            .eval(&format!(
                "return __wow_reputation_state.factions[{index}].reputationIndex"
            ))
            .unwrap();
        env.exec(&format!("SetWatchedFactionIndex({index})"))
            .unwrap();
        assert_eq!(
            env.state().borrow().last_watched_reputation_slot_request,
            Some(expected_slot as i16),
            "backing-list index {index} must request its row's reputation slot"
        );
    }

    for index in [0, 7] {
        env.exec(&format!("SetWatchedFactionIndex({index})"))
            .unwrap();
        assert_eq!(
            env.state().borrow().last_watched_reputation_slot_request,
            Some(-1),
            "index {index} must clear the watched reputation"
        );
    }
}

#[test]
fn header_with_a_record_and_other_header_follow_the_native_values() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        __wow_reputation_state.factions = {
            { name = 'Mists of Pandaria', factionID = 1245, isHeader = true, headerSortValue = 5 },
            { name = 'Golden Lotus', factionID = 1269, reaction = 5, bottom = 0, top = 6000, standing = 1250 },
            { name = FACTION_OTHER, factionID = 0, isHeader = true, headerSortValue = 0 },
        }
        local expected = {'Mists of Pandaria', '', 4, 0, 3000, 0, false, true, true, false,
            false, false, false, 1245, false, false}
        local header = {GetFactionInfo(1)}
        assert(select('#', GetFactionInfo(1)) == 16)
        for i = 1, 16 do assert(header[i] == expected[i], i) end
        for _, index in ipairs({0, -1, 999}) do
            assert(select('#', GetFactionInfo(index)) == 14, index)
            assert(GetFactionInfo(index) == FACTION_OTHER, index)
        end
        "#,
    )
    .unwrap();
}

#[test]
fn original_detail_checkboxes_move_a_faction_to_the_inactive_header() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, _| {
        supply_rows(env);
        env.exec(
            r#"
            __wow_reputation_state.factions[5].canToggleAtWar = true
            ToggleCharacter('ReputationFrame')
            ReputationFrame_Update()
            ReputationBar_OnClick(ReputationBar5)
            assert(ReputationDetailFactionName:GetText() == 'Stormwind')

            ReputationDetailAtWarCheckbox:Click()
            assert(select(7, GetFactionInfo(5)) == true, 'at war')

            ReputationDetailInactiveCheckbox:Click()
            assert(GetNumFactions() == 6 and C_Reputation.GetNumFactions() == 6)
            assert(ReputationBar5FactionName:GetText() == FACTION_INACTIVE)
            assert(ReputationBar6FactionName:GetText() == 'Stormwind')
            assert(select('#', GetFactionInfo(5)) == 14)
            assert(IsFactionInactive(6) == true and IsFactionInactive(2) == false)
            assert(IsFactionInactive(99) == false and GetSelectedFaction() == 6)
            CollapseFactionHeader(5)
            assert(GetNumFactions() == 5 and C_Reputation.GetNumFactions() == 5)
            ExpandFactionHeader(5)

            ReputationFrame_Update()
            ReputationDetailInactiveCheckbox:Click()
            assert(GetNumFactions() == 5 and #__wow_reputation_state.factions == 5)
            assert(GetFactionInfo(5) == 'Stormwind' and IsFactionInactive(5) == false)
            "#,
        )
        .unwrap();
    });
}
