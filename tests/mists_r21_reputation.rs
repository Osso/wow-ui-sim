#![cfg(feature = "client-mists")]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use crate::common::watched_faction;
use wow_ui_sim::c_api::reputation_model::ReputationFaction;
use wow_ui_sim::lua_api::WowLuaEnv;

fn faction(faction_id: i32, name: &str) -> ReputationFaction {
    ReputationFaction {
        faction_id,
        name: Some(name.to_owned()),
        reaction: 4,
        ..Default::default()
    }
}

fn header(faction_id: i32, name: &str, header_sort_value: i32) -> ReputationFaction {
    ReputationFaction {
        is_header: true,
        header_sort_value,
        ..faction(faction_id, name)
    }
}

fn with_slot(slot: i32, row: ReputationFaction) -> ReputationFaction {
    ReputationFaction {
        reputation_index: Some(slot),
        ..row
    }
}

fn with_standing(
    (reaction, top, standing): (i32, i32, i32),
    row: ReputationFaction,
) -> ReputationFaction {
    ReputationFaction {
        reaction,
        top,
        standing,
        ..row
    }
}

fn supply(env: &WowLuaEnv, rows: Vec<ReputationFaction>) {
    env.state().borrow_mut().reputation.factions = rows;
}

fn supply_rows(env: &WowLuaEnv) {
    let rows = vec![
        header(0, "Pandaria", 5),
        with_slot(
            182,
            with_standing((6, 12_000, 3_300), faction(1270, "Shado-Pan")),
        ),
        with_slot(
            167,
            with_standing((5, 6_000, 1_250), faction(1269, "Golden Lotus")),
        ),
        header(0, "Alliance", 4),
        with_slot(
            19,
            with_standing((7, 21_000, 9_400), faction(72, "Stormwind")),
        ),
    ];
    supply(env, rows);
}

/// Watch the row, and let the server answer.
fn watch(env: &WowLuaEnv, index: &str) {
    env.exec(&format!("SetWatchedFactionIndex({index})"))
        .unwrap();
    env.process_timers().unwrap();
}

fn allow_war_with_stormwind(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    let mut rows = state.reputation.factions.iter_mut();
    let stormwind = rows.find(|row| row.faction_id == 72).unwrap();
    stormwind.can_toggle_at_war = true;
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
            assert(factionCount == 5, 'supplied full list: ' .. tostring(factionCount))
            assert(ReputationBar2FactionName:GetText() == 'Golden Lotus', 'first supplied faction')
            CollapseFactionHeader(1)
            ReputationFrame_Update()
            assert(GetNumFactions() == 3, 'collapsed visible count')
            assert(ReputationBar2FactionName:GetText() == 'Alliance', 'second visible header')
            assert(ReputationBar3FactionName:GetText() == 'Stormwind', 'remaining visible faction')
            assert(not ReputationBar4:IsShown(), 'hidden rows must not remain in the frame')
            local hidden = {[(GetFactionInfo(4))] = true, [(GetFactionInfo(5))] = true}
            assert(hidden['Golden Lotus'] and hidden['Shado-Pan'],
                'an index above the visible count gives a hidden row')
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

/// The header button only collapses the header; the rows follow the event.
#[test]
fn a_click_after_a_header_click_selects_the_faction_of_the_row() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, _| {
        supply_rows(env);
        env.exec(
            r#"
            ToggleCharacter('ReputationFrame')
            assert(ReputationFrame:IsVisible())
            local function select_row(row, name)
                assert(_G['ReputationBar' .. row .. 'FactionName']:GetText() == name, name)
                _G['ReputationBar' .. row]:Click()
                assert(GetFactionInfo(GetSelectedFaction()) == name, GetSelectedFaction())
                assert(ReputationDetailFactionName:GetText() == name)
            end
            ReputationBar1ExpandOrCollapseButton:Click()
            assert(GetNumFactions() == 3 and not ReputationBar4:IsShown())
            select_row(3, 'Stormwind')
            ReputationBar1ExpandOrCollapseButton:Click()
            assert(GetNumFactions() == 5 and ReputationBar5:IsShown())
            select_row(3, 'Shado-Pan')
            "#,
        )
        .unwrap();
    });
}

/// `check(change, index, expected)` compares the events that fire before the call returns.
const EVENT_CHECK: &str = r#"
    local fired = {}
    local listener = CreateFrame('Frame')
    listener:RegisterEvent('UPDATE_FACTION')
    listener:RegisterEvent('UNIT_FACTION')
    listener:SetScript('OnEvent', function(_, event, unit)
        fired[#fired + 1] = event .. (unit and ':' .. unit or '')
    end)
    function check(change, index, expected)
        fired = {}
        _G[change](index)
        local events = table.concat(fired, ' ')
        assert(events == expected, change .. ' ' .. tostring(index) .. ': ' .. events)
    end
    function index_of(name)
        for index = 1, 20 do
            if GetFactionInfo(index) == name then return index end
        end
        error(name)
    end
"#;

fn event_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    supply_rows(&env);
    env.exec(EVENT_CHECK).unwrap();
    env
}

/// Clean room answer 124, table 2.
#[test]
fn a_header_change_fires_update_faction_and_another_index_means_all_headers() {
    let env = event_env();
    env.exec(
        r#"
        check('CollapseFactionHeader', 1, 'UPDATE_FACTION')
        assert(GetNumFactions() == 3, 'one header')
        check('CollapseFactionHeader', 1, 'UPDATE_FACTION')
        assert(GetNumFactions() == 3, 'no change')
        check('ExpandFactionHeader', 1, 'UPDATE_FACTION')
        assert(GetNumFactions() == 5)
        -- Index 2 is a faction row while the headers are open and a header while they are closed.
        for _, index in ipairs({0, -1, 6, 999, 2}) do
            check('CollapseFactionHeader', index, 'UPDATE_FACTION')
            assert(GetNumFactions() == 2, 'all headers: ' .. index)
            check('CollapseFactionHeader', 0, 'UPDATE_FACTION')
            -- Rows 3 to 5 are hidden.
            check('ExpandFactionHeader', index == 2 and 3 or index, 'UPDATE_FACTION')
            assert(GetNumFactions() == 5, 'all headers: ' .. index)
            check('ExpandFactionHeader', index, 'UPDATE_FACTION')
        end
        check('CollapseAllFactionHeaders', nil, 'UPDATE_FACTION')
        check('CollapseAllFactionHeaders', nil, 'UPDATE_FACTION')
        check('ExpandAllFactionHeaders', nil, 'UPDATE_FACTION')
        "#,
    )
    .unwrap();
}

/// Clean room answer 124, table 1.
#[test]
fn an_accepted_faction_moves_and_fires_update_faction() {
    let env = event_env();
    env.exec(
        r#"
        check('SetFactionActive', index_of('Stormwind'), 'UPDATE_FACTION')
        check('SetFactionInactive', index_of('Stormwind'), 'UPDATE_FACTION')
        assert(IsFactionInactive(index_of('Stormwind')))
        check('SetFactionInactive', index_of('Stormwind'), 'UPDATE_FACTION')
        check('SetFactionActive', index_of('Stormwind'), 'UPDATE_FACTION')
        assert(not IsFactionInactive(index_of('Stormwind')))

        CollapseAllFactionHeaders()
        local hidden = index_of('Stormwind')
        assert(hidden > GetNumFactions(), 'the row is hidden')
        check('SetFactionInactive', hidden, 'UPDATE_FACTION')
        assert(IsFactionInactive(index_of('Stormwind')))
        "#,
    )
    .unwrap();
}

/// Clean room answer 124, table 1. The result for 11, one row above all rows, is UNKNOWN.
#[test]
fn a_rejected_faction_fires_nothing() {
    let env = event_env();
    let rows = vec![
        with_slot(1, header(1, "First", 9)),
        with_slot(0, faction(2, "Lowest slot")),
        with_slot(999, faction(3, "Highest slot")),
        with_slot(1000, faction(4, "Slot too high")),
        with_slot(-1, faction(5, "Slot too low")),
        with_slot(6, faction(0, "No faction ID")),
        with_slot(7, header(7, "Second", 8)),
        header(8, "No slot", 7),
        header(0, "No record", 6),
        with_slot(10, faction(10, "Last")),
    ];
    supply(&env, rows);
    env.exec(
        r#"
        for _, name in ipairs({'Slot too high', 'Slot too low', 'No faction ID', 'Second',
            'No slot', 'No record'}) do
            check('SetFactionInactive', index_of(name), '')
            assert(not IsFactionInactive(index_of(name)), name)
            check('SetFactionActive', index_of(name), '')
        end
        for _, index in ipairs({0, -1, 11, 12, 999}) do
            check('SetFactionInactive', index, '')
            check('SetFactionActive', index, '')
        end
        for _, name in ipairs({'First', 'Lowest slot', 'Highest slot'}) do
            check('SetFactionInactive', index_of(name), 'UPDATE_FACTION')
            assert(IsFactionInactive(index_of(name)), name)
            check('SetFactionActive', index_of(name), 'UPDATE_FACTION')
        end
        "#,
    )
    .unwrap();
}

/// Clean room answer 116.
#[test]
fn a_changed_war_flag_fires_unit_faction_only() {
    let env = event_env();
    allow_war_with_stormwind(&env);
    env.exec(
        r#"
        check('FactionToggleAtWar', index_of('Stormwind'), 'UNIT_FACTION:player')
        assert(select(7, GetFactionInfo(index_of('Stormwind'))) == true)
        check('FactionToggleAtWar', index_of('Shado-Pan'), '')
        assert(select(7, GetFactionInfo(index_of('Shado-Pan'))) == false, 'blocked')
        "#,
    )
    .unwrap();
}

#[test]
fn mists_r21_reputation_headers_follow_native_sort_keys() {
    let env = WowLuaEnv::new().unwrap();
    let special = ReputationFaction {
        is_special_header: true,
        ..header(0, "Special", 0)
    };
    let rows = vec![
        header(0, "Zulu", 7),
        header(82, "Zulu", 7),
        header(0, "Alpha", 7),
        header(0, "Previous Expansion", 6),
        special,
    ];
    supply(&env, rows);
    env.exec(
        r#"
        assert(GetNumFactions() == 5)
        assert(GetFactionInfo(1) == 'Special', 'special header sorts first')
        assert(GetFactionInfo(2) == 'Alpha', 'numeric header field sorts descending')
        assert(GetFactionInfo(3) == 'Zulu' and select(14, GetFactionInfo(3)) == 82,
            'same-value headers sort by name, then record-backed first')
        assert(GetFactionInfo(4) == 'Zulu' and select(14, GetFactionInfo(4)) == 0)
        assert(GetFactionInfo(5) == 'Previous Expansion')
    "#,
    )
    .unwrap();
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
        for _, api in ipairs({'GetFactionInfo', 'SetSelectedFaction'}) do
            for _, argument in ipairs({false, {}, 'text'}) do
                local ok, message = pcall(_G[api], argument or nil)
                assert(not ok and message:find('Usage: ' .. api .. '(index)', 1, true), message)
            end
        end
        for _, index in ipairs({0, -1, 7, 999}) do
            assert(select('#', GetFactionInfo(index)) == 13, 'fallback has 13 results')
            local row = {GetFactionInfo(index)}
            assert(row[1] == nil and row[2] == nil and row[3] == 1)
            assert(row[4] == 0 and row[5] == 0 and row[6] == 0)
            for i = 7, 13 do assert(row[i] == nil, 'fallback tail is nil') end
        end
        SetSelectedFaction(5)
        assert(GetSelectedFaction() == 5)
        CollapseFactionHeader(1)
        assert(GetSelectedFaction() == 3, 'selection follows faction identity')
        ExpandAllFactionHeaders()
        assert(GetSelectedFaction() == 5)
        CollapseAllFactionHeaders()
        assert(GetNumFactions() == 2)
        ExpandAllFactionHeaders()
        assert(GetNumFactions() == 5)
    "#,
    )
    .unwrap();
    supply(&env, Vec::new());
    env.exec("assert(GetNumFactions() == 0 and GetSelectedFaction() == 0)")
        .unwrap();
}

#[test]
fn selection_stores_the_faction_id_of_hidden_and_missing_rows() {
    let env = WowLuaEnv::new().unwrap();
    let mut rows = vec![
        header(1245, "Mists of Pandaria", 5),
        faction(1269, "Golden Lotus"),
        header(1118, "Classic", 4),
        faction(72, "Stormwind"),
    ];
    supply(&env, rows.clone());
    env.exec(
        r#"
        assert(GetSelectedFaction() == 0, 'no row has ID 0')
        CollapseFactionHeader(3)
        assert(GetNumFactions() == 3 and GetFactionInfo(4) == 'Stormwind')
        SetSelectedFaction(4)
        assert(GetSelectedFaction() == 0, 'the selected row is hidden')
        ExpandFactionHeader(3)
        assert(GetSelectedFaction() == 4, 'the stored ID stays')
        for _, index in ipairs({0, -1, 99}) do
            SetSelectedFaction(4)
            SetSelectedFaction(index)
            assert(GetSelectedFaction() == 0, index)
        end
        "#,
    )
    .unwrap();

    rows.push(header(0, "Other", 0));
    supply(&env, rows);
    env.exec("assert(GetSelectedFaction() == 5, 'ID 0 is the Other header')")
        .unwrap();
}

#[test]
fn watched_flag_compares_the_reputation_index_with_the_player() {
    let env = WowLuaEnv::new().unwrap();
    let rows = vec![
        with_slot(-1, header(1118, "Classic", 4)),
        with_slot(20, faction(47, "Ironforge")),
        with_slot(19, faction(72, "Stormwind")),
        header(0, "Other", 0),
    ];
    supply(&env, rows);
    env.exec(
        r#"
        function check(classic, ironforge, stormwind)
            for index, expected in ipairs({classic, ironforge, stormwind}) do
                assert(select(12, GetFactionInfo(index)) == expected, index)
            end
            assert(select(12, GetFactionInfo(4)) == nil, 'the Other header has no flag')
        end
        check(true, false, false)
        "#,
    )
    .unwrap();
    watch(&env, "3");
    env.exec("check(false, false, true)").unwrap();
    watch(&env, "0");
    env.exec("check(true, false, false)").unwrap();
}

#[test]
fn mists_r21_watched_faction_setter_uses_backing_row_slots() {
    let env = WowLuaEnv::new().unwrap();
    let rows = vec![
        header(0, "Pandaria", 5),
        with_slot(413, faction(1270, "Shado-Pan")),
        with_slot(412, faction(1269, "Golden Lotus")),
        header(0, "Alliance", 4),
        with_slot(92, faction(72, "Stormwind")),
    ];
    supply(&env, rows);
    env.exec(
        r#"
        CollapseFactionHeader(1)
        assert(GetNumFactions() == 3)
        "#,
    )
    .unwrap();

    // Stormwind is visible; the other two are below the collapsed header.
    for (index, expected_slot) in [(3, 92), (4, 412), (5, 413)] {
        watch(&env, &index.to_string());
        assert_eq!(
            env.state().borrow().watched_reputation_slot,
            Some(expected_slot),
            "backing-list index {index} must request its row's reputation slot"
        );
    }

    for index in [0, 7] {
        watch(&env, &index.to_string());
        assert_eq!(
            env.state().borrow().watched_reputation_slot,
            Some(-1),
            "index {index} must clear the watched reputation"
        );
    }
}

#[test]
fn header_with_a_record_and_other_header_follow_the_native_values() {
    let env = WowLuaEnv::new().unwrap();
    let rows = vec![
        header(1245, "Mists of Pandaria", 5),
        with_standing((5, 6_000, 1_250), faction(1269, "Golden Lotus")),
        header(0, "Other", 0),
    ];
    supply(&env, rows);
    env.exec(
        r#"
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
        allow_war_with_stormwind(env);
        env.exec(
            r#"
            ToggleCharacter('ReputationFrame')
            ReputationFrame_Update()
            ReputationBar_OnClick(ReputationBar5)
            assert(ReputationDetailFactionName:GetText() == 'Stormwind')

            ReputationDetailAtWarCheckbox:Click()
            assert(select(7, GetFactionInfo(5)) == true, 'at war')

            assert(C_Reputation.GetWatchedFactionData() == nil)
            ReputationDetailMainScreenCheckbox:Click()
            "#,
        )
        .unwrap();
        env.process_timers().unwrap();
        env.exec(
            r#"
            assert(C_Reputation.GetWatchedFactionData().name == 'Stormwind')
            assert(C_Reputation.GetWatchedFactionData().isWatched == true)
            ReputationDetailMainScreenCheckbox:Click()
            "#,
        )
        .unwrap();
        env.process_timers().unwrap();
        env.exec(
            r#"
            assert(C_Reputation.GetWatchedFactionData() == nil)
            ReputationDetailInactiveCheckbox:Click()
            assert(GetNumFactions() == 6)
            assert(ReputationBar5FactionName:GetText() == FACTION_INACTIVE)
            assert(ReputationBar6FactionName:GetText() == 'Stormwind')
            assert(select('#', GetFactionInfo(5)) == 14)
            assert(IsFactionInactive(6) == true and IsFactionInactive(2) == false)
            assert(IsFactionInactive(99) == false and GetSelectedFaction() == 6)
            CollapseFactionHeader(5)
            assert(GetNumFactions() == 5)
            ExpandFactionHeader(5)

            ReputationFrame_Update()
            ReputationDetailInactiveCheckbox:Click()
            assert(GetNumFactions() == 5)
            assert(GetFactionInfo(5) == 'Stormwind' and IsFactionInactive(5) == false)
            "#,
        )
        .unwrap();
    });
}

/// Clean room answer 175, points 1 to 4.
#[test]
fn the_watch_and_its_event_change_after_the_setter_returned() {
    let env = WowLuaEnv::new().unwrap();
    supply_rows(&env);
    watched_faction::assert_the_watch_changes_after_the_setter(&env);
    watched_faction::assert_the_setter_checks_its_argument(&env);
}

/// Clean room answer 174, points 1, 3 and 4, and the client's Faction table.
#[test]
fn namespace_reads_the_watched_row_and_the_account_wide_flags_of_the_table() {
    let env = WowLuaEnv::new().unwrap();
    let marked = ReputationFaction {
        is_account_wide: true,
        ..with_slot(19, faction(72, "Stormwind"))
    };
    supply(&env, vec![marked]);
    env.exec(
        r#"
        assert(select('#', C_Reputation.GetWatchedFactionData()) == 1, 'one explicit nil')
        assert(C_Reputation.GetWatchedFactionData() == nil)
        "#,
    )
    .unwrap();
    watch(&env, "1");
    env.exec(
        r#"
        local watched = C_Reputation.GetWatchedFactionData()
        assert(watched.factionID == 72 and watched.isWatched == true)
        assert(watched.isAccountWide == false, 'the table decides, not the row')
        for _, id in ipairs({72, 1269, 1168, 999999, -1}) do
            assert(C_Reputation.IsAccountWideReputation(id) == false, id)
        end
        assert(not pcall(C_Reputation.IsAccountWideReputation), 'the ID is required')
        assert(select('#', C_Reputation.RequestFactionParagonPreloadRewardData(1269)) == 0)
        for _, name in ipairs({'GetNumFactions', 'GetFactionDataByIndex', 'GetFactionDataByID',
            'SetWatchedFactionByID', 'SetWatchedFactionByIndex'}) do
            assert(C_Reputation[name] == nil, name)
        end
        "#,
    )
    .unwrap();
}

/// Clean room answer 174, point 5: one native state.
#[test]
fn every_getter_shows_one_watch_change() {
    let env = event_env();
    env.exec(
        r#"
        function assert_watched(expected)
            for _, id in ipairs({72, 1269, 1270}) do
                local name = GetFactionInfoByID(id)
                local by_index = {GetFactionInfo(index_of(name))}
                local by_id = {GetFactionInfoByID(id)}
                assert(select('#', GetFactionInfoByID(id)) == 16, name)
                for result = 1, 16 do
                    assert(by_id[result] == by_index[result], name .. ' result ' .. result)
                end
                assert(by_id[12] == (id == expected), name .. ' watched')
            end
            local data = C_Reputation.GetWatchedFactionData()
            assert((data and data.factionID) == expected, 'C_Reputation')
        end
        assert_watched(nil)
        assert(select('#', GetFactionInfoByID(999999)) == 0, 'not in the list')
        assert(select('#', GetFactionInfoByID(0)) == 0, 'a header without a record')
        "#,
    )
    .unwrap();
    for (index, watched_id) in [
        ("index_of('Golden Lotus')", "1269"),
        ("index_of('Stormwind')", "72"),
        ("0", "nil"),
    ] {
        watch(&env, index);
        env.exec(&format!("assert_watched({watched_id})")).unwrap();
    }
}

/// VERIFIED (clean room answer 175; wowless `wow_classic`, 5.5.4.71317): the client has neither
/// global.
#[test]
fn globals_that_the_client_lacks_do_not_exist() {
    WowLuaEnv::new()
        .unwrap()
        .exec("assert(GetWatchedFactionInfo == nil and SetWatchedFaction == nil)")
        .unwrap();
}

/// `Blizzard_QuestChoice.lua:144`. The supplied choice gives reputation; the sample choice of
/// the simulator gives none.
#[test]
fn original_quest_choice_names_the_faction_of_the_reputation_reward() {
    with_blizzard_addon_startup_shape(&["Blizzard_QuestChoice"], &[], |env, _| {
        supply_rows(env);
        env.exec(
            r#"
            C_QuestChoice.GetQuestChoiceRewardInfo = function()
                return 'Reward', 0, 0, 0, 0, 0, 0, 0, 1
            end
            C_QuestChoice.GetQuestChoiceRewardFaction = function() return 1269, 250 end
            QuestChoiceFrame:Update()
            local rewards = QuestChoiceFrame.Option1.Rewards.ReputationsFrame
            assert(rewards:IsShown())
            local text = rewards.Reputation1.Faction:GetText()
            assert(text == format(REWARD_REPUTATION, 'Golden Lotus'), text)
            assert(rewards.Reputation1.Amount:GetText() == '250')
            "#,
        )
        .unwrap();
    });
}

/// Clean room answer 174, point 2: the record of faction 1168 qualifies.
#[test]
fn guild_faction_data_exists_without_a_guild() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().world.guild_name = None;
    env.exec(
        r#"
        local guild = C_Reputation.GetGuildFactionData()
        assert(guild.factionID == 1168 and guild.name == 'Guild', guild.name)
        assert(guild.description:find('^Guild reputation is your personal standing'))
        assert(guild.reaction == 4 and guild.currentStanding == 0)
        assert(guild.currentReactionThreshold == 0 and guild.nextReactionThreshold == 3000)
        "#,
    )
    .unwrap();
    env.state().borrow_mut().world.guild_name = Some("Night Watch".to_owned());
    env.exec("assert(C_Reputation.GetGuildFactionData().name == 'Night Watch')")
        .unwrap();
}

/// Names, IDs, headers and order: the Faction table of build 5.5.4.70268. The standings are
/// samples of the simulator.
fn assert_shipped_list(race_index: usize, side: &str) {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, _| {
        {
            let mut state = env.state().borrow_mut();
            state.player.race_index = race_index;
            state.populate_shipped_scenario();
        }
        env.exec(&format!("SIDE_ROWS = {{{side}}}")).unwrap();
        env.exec(
            r#"
            local expected = {
                'Mists of Pandaria', 'Golden Lotus', 'Order of the Cloud Serpent', 'Shado-Pan',
                'The August Celestials', 'The Klaxxi', 'The Lorewalkers',
                'Cataclysm', 'Guardians of Hyjal', 'Ramkahen', 'The Earthen Ring', 'Therazane',
            }
            for _, name in ipairs(SIDE_ROWS) do expected[#expected + 1] = name end
            assert(GetNumFactions() == #expected, GetNumFactions())

            ToggleCharacter('ReputationFrame')
            assert(ReputationFrame:IsVisible())
            for index, name in ipairs(expected) do
                assert(GetFactionInfo(index) == name, index .. ' ' .. tostring(GetFactionInfo(index)))
                if index <= NUM_FACTIONS_DISPLAYED then
                    assert(_G['ReputationBar' .. index .. 'FactionName']:GetText() == name, name)
                end
            end
            assert(select(14, GetFactionInfo(1)) == 1245 and select(14, GetFactionInfo(2)) == 1269)
            assert(C_Reputation.GetWatchedFactionData().factionID == 1269)
            "#,
        )
        .unwrap();
    });
}

#[test]
fn shipped_list_has_the_mists_factions_of_the_side_of_the_player() {
    let alliance = "'Alliance', 'Darnassus', 'Exodar', 'Gilneas', 'Gnomeregan', 'Ironforge', \
        'Stormwind', 'Tushui Pandaren'";
    let horde = "'Horde', 'Bilgewater Cartel', 'Darkspear Trolls', 'Huojin Pandaren', \
        'Orgrimmar', 'Silvermoon City', 'Thunder Bluff', 'Undercity'";
    assert_shipped_list(0, alliance);
    assert_shipped_list(1, horde);
}
