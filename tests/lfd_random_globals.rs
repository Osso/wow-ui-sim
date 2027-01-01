use wow_ui_sim::client_profile::DEFAULT_MAX_PLAYER_LEVEL;
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().unwrap()
}

#[cfg(not(client_map_tables))]
#[test]
fn get_num_random_dungeons() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local n = GetNumRandomDungeons()
            if n < 1 then return "count=" .. n end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetNumRandomDungeons: {result}");
}

#[cfg(not(client_map_tables))]
#[test]
fn get_lfg_random_dungeon_info() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local id, name = GetLFGRandomDungeonInfo(1)
            if type(id) ~= "number" then return "id_type=" .. type(id) end
            if type(name) ~= "string" then return "name_type=" .. type(name) end
            if name == "" then return "empty_name" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetLFGRandomDungeonInfo(1): {result}");
}

#[cfg(not(any(client_map_tables, feature = "client-wrath")))]
#[test]
fn raid_finder_globals_give_the_wings_of_the_client() {
    env()
        .exec(
            r#"
            A_Admin.SetPlayerLevel(90)
            local first
            for index = 1, GetNumRFDungeons() do
                local id, name = GetRFDungeonInfo(index)
                assert(type(id) == 'number' and type(name) == 'string' and name ~= '')
                local _, open = IsLFGDungeonJoinable(id)
                first = first or open and id or nil
            end
            assert(first and GetBestRFChoice() == first, tostring(GetBestRFChoice()))
            "#,
        )
        .unwrap();
}

#[test]
fn scenario_finder_globals_are_inert_without_scenario_data() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local order = GetScenariosChoiceOrder()
            if type(order) ~= "table" then return "order_type=" .. type(order) end
            if #order ~= 0 then return "order_count=" .. #order end
            if GetNumRandomScenarios() ~= 0 then return "count" end
            if GetRandomScenarioInfo(1) ~= nil then return "info" end
            if GetRandomScenarioBestChoice() ~= nil then return "best_choice" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "Scenario Finder globals should be inert: {result}"
    );
}

#[cfg(not(client_map_tables))]
#[test]
fn get_random_dungeon_best_choice() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local id = GetRandomDungeonBestChoice()
            if type(id) ~= "number" then return "type=" .. type(id) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetRandomDungeonBestChoice: {result}");
}

#[cfg(not(client_map_tables))]
#[test]
fn dungeon_appears_in_random_lfd_reports_lfd_category_for_seeded_dungeons() {
    let env = env();
    // R88h254 verifies Retail normal Ara-Kara ID 2604.
    let ara_kara_id = if cfg!(feature = "retail-12-1-5") {
        2604
    } else if cfg!(feature = "client-mists") {
        468
    } else {
        202
    };
    env.exec(&format!("ARA_KARA_ID = {ara_kara_id}")).unwrap();
    let result: String = env
        .eval(
            r#"
            if type(DungeonAppearsInRandomLFD) ~= "function" then
                return "type=" .. type(DungeonAppearsInRandomLFD)
            end
            if DungeonAppearsInRandomLFD(ARA_KARA_ID) ~= LE_LFG_CATEGORY_LFD then
                return "known=" .. tostring(DungeonAppearsInRandomLFD(ARA_KARA_ID))
            end
            if DungeonAppearsInRandomLFD(-1) ~= nil then
                return "header=" .. tostring(DungeonAppearsInRandomLFD(-1))
            end
            if DungeonAppearsInRandomLFD(1271) ~= nil then
                return "journal_id=" .. tostring(DungeonAppearsInRandomLFD(1271))
            end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "DungeonAppearsInRandomLFD: {result}");
}

#[test]
fn unit_has_lfg_random_cooldown_is_registered_and_defaults_false() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if type(UnitHasLFGRandomCooldown) ~= "function" then
                return "type=" .. type(UnitHasLFGRandomCooldown)
            end
            if UnitHasLFGRandomCooldown("player") ~= false then
                return "player=" .. tostring(UnitHasLFGRandomCooldown("player"))
            end
            if UnitHasLFGRandomCooldown("party1") ~= false then
                return "party1=" .. tostring(UnitHasLFGRandomCooldown("party1"))
            end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "UnitHasLFGRandomCooldown: {result}");
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn c_lfg_info_is_follower_dungeon() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            -- City of Threads: the follower difficulty and the normal one
            if not C_LFGInfo.IsLFGFollowerDungeon(2652) then return "2652_not_follower" end
            if C_LFGInfo.IsLFGFollowerDungeon(2642) then return "2642_is_follower" end
            -- unknown id
            if C_LFGInfo.IsLFGFollowerDungeon(9999) then return "9999_is_follower" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "IsLFGFollowerDungeon: {result}");
}

/// A dungeon that needs a level above 1, for a player of level 1 with one member of level 90.
fn closed_dungeon(env: &WowLuaEnv) -> i32 {
    let mut state = env.state().borrow_mut();
    state.populate_shipped_scenario();
    state.player.name = "Low".into();
    state.player.level = 1;
    state.party_members.truncate(1);
    state.party_members[0].name = "High".into();
    let dungeon = state
        .lfd_dungeons
        .iter()
        .find(|row| row.min_level > 1)
        .expect("a dungeon with a minimum level")
        .clone();
    state.party_members[0].level = dungeon.min_level;
    dungeon.dungeon_id
}

#[cfg(not(any(client_map_tables, feature = "client-wowforever")))]
#[test]
fn stock_message_names_the_level_and_the_supplied_lock() {
    let env = crate::common::panel_fixtures::started_panel_env();
    let dungeon = closed_dungeon(&env);
    env.exec(&format!(
        r#"
        local message = LFGConstructDeclinedMessage or LFDConstructDeclinedMessage
        local id = {dungeon}
        assert(GetLFDLockPlayerCount() == 2)
        local text = message(id)
        assert(text:find(INSTANCE_UNAVAILABLE_SELF_LEVEL_TOO_LOW, 1, true), text)
        assert(not text:find("High", 1, true), "the member has the level")
        A_Admin.SetLfgQueueData({{}}, {{{{lfgID = id, reason = 6, hideEntry = false}}}})
        text = message(id)
        assert(text:find(INSTANCE_UNAVAILABLE_SELF_RAID_LOCKED, 1, true), text)
        "#
    ))
    .unwrap();
}

#[test]
fn lock_queries_read_the_supplied_rows() {
    let env = env();
    let dungeon = closed_dungeon(&env);
    env.exec(&format!(
        r##"
        local id = {dungeon}
        A_Admin.SetLfgQueueData({{}}, {{
            {{lfgID = id, reason = 4, hideEntry = false, subReason1 = 400, subReason2 = 380,
              reasonText = "Too weak"}},
            {{lfgID = id, reason = 1025, hideEntry = false, subReason1 = 3, roleID = 2}},
        }})
        local name, reason, first, second, other, text = GetLFDLockInfo(id, 1)
        assert(name == "Low" and reason == 4 and first == 400 and second == 380)
        assert(other == nil and text == "Too weak")
        name, reason = GetLFDLockInfo(id, 2)
        assert(name == "High" and reason == 0)
        assert(GetLFDLockInfo(id, 3) == nil)
        local locks = GetLFDRoleLockInfo(id, 2)
        assert(#locks == 1 and locks[1].reason_id == 1025 and locks[1].sub_reason == 3)
        assert(locks[1].reason_string == nil and #GetLFDRoleLockInfo(id, 1) == 0)
        if C_LFGInfo and C_LFGInfo.GetLFDLockStates then
            assert(#C_LFGInfo.GetLFDLockStates() == 1, "a role lock does not close the dungeon")
        else
            assert(GetLFDChoiceLockedState()[id] == 4)
        end
        "##
    ))
    .unwrap();
}

/// Ruby Life Pools on Retail, Utgarde Keep on Wrath: open at the level of the example player.
#[cfg(not(any(client_map_tables, feature = "client-mists")))]
const OPEN_AT_70: &str = if cfg!(feature = "client-wrath") {
    "202"
} else {
    "2361"
};

#[cfg(not(any(client_map_tables, feature = "client-mists")))]
#[test]
fn is_lfg_dungeon_joinable_in_range() {
    let env = env();
    let result: String = env
        .eval(
            &r#"
            local all, player, hide, size = IsLFGDungeonJoinable(OPEN_AT_70)
            if all ~= true then return "all=" .. tostring(all) end
            if player ~= true then return "player=" .. tostring(player) end
            if hide ~= false then return "hide=" .. tostring(hide) end
            if size ~= 5 then return "size=" .. tostring(size) end
            return "ok"
            "#
            .replace("OPEN_AT_70", OPEN_AT_70),
        )
        .unwrap();
    assert_eq!(result, "ok", "IsLFGDungeonJoinable: {result}");
}

#[cfg(not(any(client_map_tables, feature = "client-mists")))]
#[test]
fn is_lfg_dungeon_joinable_out_of_range() {
    let env = env();
    let result: String = env
        .eval(
            &r#"
            A_Admin.SetPlayerLevel(5)
            local all, player, hide, size = IsLFGDungeonJoinable(OPEN_AT_70)
            if all ~= false then return "all=" .. tostring(all) end
            if player ~= false then return "player=" .. tostring(player) end
            if hide ~= true then return "hide=" .. tostring(hide) end
            return "ok"
            "#
            .replace("OPEN_AT_70", OPEN_AT_70),
        )
        .unwrap();
    assert_eq!(result, "ok", "IsLFGDungeonJoinable: {result}");
}

#[test]
fn is_lfg_dungeon_joinable_unknown_id() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local all, player, hide, size = IsLFGDungeonJoinable(9999)
            if all ~= false then return "all=" .. tostring(all) end
            if player ~= false then return "player=" .. tostring(player) end
            if hide ~= true then return "hide=" .. tostring(hide) end
            if size ~= 0 then return "size=" .. tostring(size) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "IsLFGDungeonJoinable(9999): {result}");
}

#[test]
fn get_lfg_dungeon_num_encounters() {
    let env = env();
    if cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    )) {
        use wow_ui_sim::lua_api::state::LfgProposalEncounter;
        env.state().borrow_mut().lfg_proposal_encounters.insert(
            ENCOUNTER_ID,
            vec![LfgProposalEncounter {
                name: "Supplied encounter".into(),
                killed: false,
            }],
        );
    }
    let result: String = env
        .eval(&LFG_ENCOUNTERS.replace("ENCOUNTER_ID", &ENCOUNTER_ID.to_string()))
        .unwrap();
    assert_eq!(result, "ok", "GetLFGDungeonNumEncounters: {result}");
}

const ENCOUNTER_ID: i32 = if cfg!(client_map_tables) {
    39
} else if cfg!(feature = "client-mists") {
    468
} else if cfg!(feature = "client-wrath") {
    202
} else {
    2604
};
const LFG_ENCOUNTERS: &str = r#"
            local n, c = GetLFGDungeonNumEncounters(ENCOUNTER_ID)
            if type(n) ~= "number" then return "num_type=" .. type(n) end
            if n < 1 then return "count=" .. n end
            if c ~= 0 then return "completed=" .. c end
            local bossName, _, isKilled = GetLFGDungeonEncounterInfo(ENCOUNTER_ID, 1)
            if type(bossName) ~= "string" or bossName == "" then return "boss=" .. tostring(bossName) end
            if isKilled ~= false then return "killed=" .. tostring(isKilled) end
            if GetLFGDungeonEncounterInfo(ENCOUNTER_ID, 99) ~= nil then return "unexpected_boss" end
            local n2, c2 = GetLFGDungeonNumEncounters(9999)
            if n2 ~= 0 then return "unknown_count=" .. n2 end
            return "ok"
            "#;

/// The level of the client rows that no player reaches.
const NEVER_OPEN: i32 = 255;

#[test]
fn seeded_friends_and_group_finder_rows_stay_within_the_level_cap() {
    let env = env();
    let state = env.state().borrow();
    let friends = state.social_friends.iter().map(|row| row.level);
    let accounts = state
        .bnet_friends
        .iter()
        .flat_map(|friend| &friend.game_accounts)
        .map(|account| account.character_level);
    let dungeons = state.lfd_dungeons.iter().map(|row| row.max_level);
    let activities = state
        .lfg_activities
        .iter()
        .map(|row| row.min_level)
        .filter(|level| *level != NEVER_OPEN);
    for (rows, highest) in [
        ("friends", friends.max()),
        ("game accounts", accounts.max()),
        ("dungeons", dungeons.max()),
        ("activities", activities.max()),
    ] {
        let highest = highest.expect("seeded rows");
        assert!(highest <= DEFAULT_MAX_PLAYER_LEVEL, "{rows}: {highest}");
    }
}

/// 5.5.4.70268 `LFGDungeons`: the subtype counts heroic dungeons apart.
#[cfg(feature = "client-mists")]
#[test]
fn mists_finder_rows_come_from_the_client_table() {
    env()
        .exec(
            r#"
            local function check(id, ...)
                local row = { GetLFGDungeonInfo(id) }
                for slot, want in ipairs({ ... }) do
                    assert(row[slot] == want, id .. '/' .. slot .. ' ' .. tostring(row[slot]))
                end
            end
            -- name, type, subtype, levels, recommended levels, expansion, header
            check(464, 'Temple of the Jade Serpent', 1, 1, 85, 90, 86, 85, 90, 4, -37)
            check(468, 'Temple of the Jade Serpent', 1, 2, 90, 90, 90, 90, 90, 4, -36)
            check(527, "Guardians of Mogu'shan", 1, 3, 90, 90, 90, 90, 90, 4, 0)
            assert(GetLFGDungeonInfo(-36) == 'Mists of Pandaria Heroic')
            assert(GetLFGDungeonInfo(1203) == nil)
            "#,
        )
        .unwrap();
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_lists_each_row_in_the_finder_of_its_kind() {
    env()
        .exec(
            r#"
            local header, places = nil, {}
            for _, id in ipairs(GetLFDChoiceOrder()) do
                if id < 0 then header = id end
                assert(select(10, GetLFGDungeonInfo(id)) == header, id)
                places[id] = true
            end
            assert(places[468] and places[-36])
            -- A raid finder wing, a scenario, a raid and a random queue are not in the dungeon list.
            assert(not places[527] and not places[492] and not places[531] and not places[462])
            local random = {}
            for index = 1, GetNumRandomDungeons() do random[GetLFGRandomDungeonInfo(index)] = true end
            assert(random[462] and random[463] and not random[493] and not random[260])
            local wings = {}
            for index = 1, GetNumRFDungeons() do wings[GetRFDungeonInfo(index)] = true end
            assert(wings[527] and not wings[531] and not wings[726])
            A_Admin.SetPlayerLevel(86)
            assert(GetRandomDungeonBestChoice() == 463, GetRandomDungeonBestChoice())
            local function joinable(id) return { IsLFGDungeonJoinable(id) } end
            local normal, heroic = joinable(463), joinable(462)
            assert(normal[1] and normal[2] and not normal[3])
            assert(not heroic[1] and not heroic[2] and heroic[3])
            "#,
        )
        .unwrap();
}

/// Rows of the client table `LFGDungeons`; the Forever types differ from Era.
#[cfg(client_map_tables)]
#[test]
fn vanilla_dungeon_rows_come_from_the_client_table() {
    let forever = cfg!(feature = "client-wowforever");
    let rows = [
        (1, "Wailing Caverns", 1, 15, 28),
        (39, "Stratholme", 1, 56, 60),
        (47, "Molten Core", 2, 60, 60),
        (53, "Warsong Gulch", 5, 10, 60),
    ];
    let env = env();
    for (id, name, era_type, min_level, max_level) in rows {
        let dungeon_type = if forever && era_type < 5 { 0 } else { era_type };
        let actual: (String, i32, i32, i32) = env
            .eval(&format!(
                "local name, kind, _, low, high = GetLFGDungeonInfo({id}); return name, kind, low, high"
            ))
            .unwrap();
        assert_eq!(actual, (name.into(), dungeon_type, min_level, max_level));
    }
    let count = env.state().borrow().lfd_dungeons.len();
    assert_eq!(count, if forever { 71 } else { 67 });
    let dalaran: Option<String> = env.eval("return (GetLFGDungeonInfo(3271))").unwrap();
    assert_eq!(dalaran.as_deref(), forever.then_some("City of Dalaran"));
}

/// The table has no random queue, raid finder, follower or later dungeon.
#[cfg(client_map_tables)]
#[test]
fn vanilla_dungeon_rows_have_no_later_queue() {
    env()
        .exec(
            r#"
            assert(GetLFGDungeonInfo(1203) == nil and GetLFGDungeonInfo(999) == nil)
            assert(GetNumRandomDungeons() == 0 and GetRandomDungeonBestChoice() == nil)
            assert(GetNumRFDungeons() == 0)
            assert(DungeonAppearsInRandomLFD(39) == nil)
            assert(not C_LFGInfo.IsLFGFollowerDungeon(39))
            A_Admin.SetPlayerLevel(20)
            assert(select(2, IsLFGDungeonJoinable(1)) == true)
            assert(select(2, IsLFGDungeonJoinable(39)) == false)
            "#,
        )
        .unwrap();
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wrath"))]
const FINDER_ROWS: &str = r#"
    local function open(id) return (select(2, IsLFGDungeonJoinable(id))) end
    -- The number of open dungeons below each header; each row names the header above it.
    local function counts()
        local header, result = nil, {}
        for _, id in ipairs(GetLFDChoiceOrder()) do
            if id < 0 then
                header = id
            else
                local slot = GROUP_SLOT
                assert(select(slot, GetLFGDungeonInfo(id)) == header, id)
                if open(id) then result[header] = (result[header] or 0) + 1 end
            end
        end
        return result
    end
    local function check(want)
        local got = counts()
        for header, count in pairs(want) do assert(got[header] == count, header .. ' ' .. tostring(got[header])) end
        for header in pairs(got) do assert(want[header], 'unexpected header ' .. header) end
    end
"#;

/// The queues and dungeons of the 12.1.5.70783 table in display season 37.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn retail_finder_rows_come_from_the_client_table() {
    let env = env();
    env.state().borrow_mut().mythic_plus.display_season_id = 37;
    env.exec(&format!(
        "{}{}",
        FINDER_ROWS.replace("GROUP_SLOT", "10"),
        r#"
        A_Admin.SetPlayerLevel(90)
        -- Midnight Normal, Follower Dungeons and the season of the heroic queue
        check({ [-188] = 9, [-197] = 9, [-202] = 8 })
        assert(GetLFGDungeonInfo(3226) == 'Random Heroic (Midnight: Season 2)')
        assert(GetRandomDungeonBestChoice() == 3226 and open(3226))
        assert(not open(2747) and not open(2748), 'the plain and the old season queue')
        assert(GetBestRFChoice() == 3373 and GetLFGDungeonInfo(3373) == "The Unbinding of Kith'ix")
        assert(GetLFGDungeonInfo(999) == nil and GetLFGDungeonInfo(-300) == nil)
        assert(select(12, GetLFGDungeonInfo(2604)) == 1 and select(19, GetLFGDungeonInfo(2604)) == 'Ara-Kara, City of Echoes')
        assert(select(11, GetLFGDungeonInfo(2604)) == 5912519)
        A_Admin.SetPlayerLevel(80)
        assert(GetRandomDungeonBestChoice() == 2746)
        assert(open(2604) and not open(2361))
        "#
    ))
    .unwrap();
    env.state().borrow_mut().mythic_plus.display_season_id = 0;
    env.exec("A_Admin.SetPlayerLevel(90); assert(GetRandomDungeonBestChoice() == 2747)")
        .unwrap();
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_remix_queue_is_open_only_in_a_remix_season() {
    let env = env();
    let row = {
        let mut state = env.state().borrow_mut();
        let row = state
            .lfd_dungeons
            .iter()
            .find(|row| row.remix && row.is_random_dungeon() && !row.is_closed)
            .expect("a Timerunning queue");
        let (id, level) = (row.dungeon_id, row.min_level);
        state.player.level = level;
        id
    };
    let open = |env: &WowLuaEnv| -> bool {
        env.eval(&format!("return (select(2, IsLFGDungeonJoinable({row})))"))
            .unwrap()
    };
    assert!(!open(&env));
    env.state().borrow_mut().active_timerunning_season_id = 1;
    assert!(open(&env));
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn an_event_queue_is_closed() {
    let env = env();
    let state = env.state().borrow();
    let events: Vec<_> = state
        .lfd_dungeons
        .iter()
        .filter(|row| row.is_holiday || row.is_timewalker)
        .collect();
    assert!(!events.is_empty());
    assert!(events.iter().all(|row| row.is_closed));
}

/// The rows of the 3.4.3.54261 table; the raids are in the Raid Browser.
#[cfg(feature = "client-wrath")]
#[test]
fn wrath_finder_rows_come_from_the_client_table() {
    env()
        .exec(&format!(
            "{}{}",
            FINDER_ROWS.replace("GROUP_SLOT", "9"),
            r#"
            A_Admin.SetPlayerLevel(80)
            check({ [-4] = 14, [-5] = 16, [-174] = 16, [-175] = 13, [-176] = 12 })
            assert(GetRandomDungeonBestChoice() == 262)
            assert(GetLFGDungeonInfo(262) == 'Random Lich King Heroic')
            assert(select(2, GetLFGDungeonInfo(242)) == 5 and select(2, GetLFGDungeonInfo(202)) == 1)
            assert(GetLFGDungeonInfo(999) == nil and GetLFGDungeonInfo(-300) == nil)
            local raids = {}
            for _, id in ipairs(GetLFRChoiceOrder()) do
                raids[id] = true
                assert(select(2, GetLFGDungeonInfo(id)) == 2, id)
            end
            assert(raids[279] and raids[-8] and not raids[242])
            "#
        ))
        .unwrap();
}
