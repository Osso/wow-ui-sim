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

#[cfg(not(client_map_tables))]
#[test]
fn raid_finder_dungeon_globals_return_seeded_lfr_rows() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if type(GetNumRFDungeons) ~= "function" then
                return "count_type=" .. type(GetNumRFDungeons)
            end
            if type(GetRFDungeonInfo) ~= "function" then
                return "info_type=" .. type(GetRFDungeonInfo)
            end
            local count = GetNumRFDungeons()
            if count < 1 then return "count=" .. tostring(count) end
            local id, name = GetRFDungeonInfo(1)
            if type(id) ~= "number" then return "id_type=" .. type(id) end
            if type(name) ~= "string" or name == "" then return "name=" .. tostring(name) end
            if GetBestRFChoice() ~= id then return "best=" .. tostring(GetBestRFChoice()) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(
        result, "ok",
        "Raid Finder dungeon globals should expose seeded LFR rows: {result}"
    );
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
        1201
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

#[cfg(not(any(client_map_tables, feature = "client-mists")))]
#[test]
fn c_lfg_info_is_follower_dungeon() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            -- 1202 = City of Threads (is_follower_dungeon=true)
            if not C_LFGInfo.IsLFGFollowerDungeon(1202) then return "1202_not_follower" end
            -- 1203 = Mists of Tirna Scithe (is_follower_dungeon=false)
            if C_LFGInfo.IsLFGFollowerDungeon(1203) then return "1203_is_follower" end
            -- unknown id
            if C_LFGInfo.IsLFGFollowerDungeon(9999) then return "9999_is_follower" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "IsLFGFollowerDungeon: {result}");
}

#[test]
fn get_lfd_lock_player_count_returns_zero() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local n = GetLFDLockPlayerCount()
            if type(n) ~= "number" then return "type=" .. type(n) end
            if n ~= 0 then return "count=" .. n end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetLFDLockPlayerCount: {result}");
}

#[test]
fn get_lfd_lock_info_returns_six_nils() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local a, b, c, d, e, f = GetLFDLockInfo(1203, 1)
            if a ~= nil or b ~= nil or c ~= nil or d ~= nil or e ~= nil or f ~= nil then
                return "non_nil"
            end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetLFDLockInfo: {result}");
}

#[test]
fn get_lfd_role_lock_info_returns_empty_table() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local t = GetLFDRoleLockInfo(1203, 1)
            if type(t) ~= "table" then return "type=" .. type(t) end
            if #t ~= 0 then return "count=" .. #t end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetLFDRoleLockInfo: {result}");
}

#[test]
fn lfg_construct_declined_message_does_not_error() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            -- Mirrors LFGConstructDeclinedMessage's loop; the call must not
            -- raise even when nothing is locked.
            local ok = pcall(function()
                for i = 1, GetLFDLockPlayerCount() do
                    GetLFDLockInfo(1203, i)
                end
            end)
            return ok and "ok" or "error"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[cfg(not(any(client_map_tables, feature = "client-mists")))]
#[test]
fn is_lfg_dungeon_joinable_in_range() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            -- 1205 = Grim Batol, min_level=15, max_level=80 or the level cap; player default level 60 or 70
            local all, player, hide, size = IsLFGDungeonJoinable(1205)
            if all ~= true then return "all=" .. tostring(all) end
            if player ~= true then return "player=" .. tostring(player) end
            if hide ~= false then return "hide=" .. tostring(hide) end
            if size ~= 5 then return "size=" .. tostring(size) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "IsLFGDungeonJoinable(1205): {result}");
}

#[cfg(not(any(client_map_tables, feature = "client-mists")))]
#[test]
fn is_lfg_dungeon_joinable_out_of_range() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            -- -1 = Random Heroic header, min/max=80, or 60 on Era and Anniversary
            A_Admin.SetPlayerLevel(20)
            local all, player, hide, size = IsLFGDungeonJoinable(-1)
            if all ~= true then return "all=" .. tostring(all) end
            if player ~= false then return "player=" .. tostring(player) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "IsLFGDungeonJoinable(-1): {result}");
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
} else {
    1203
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
    let activities = state.lfg_activities.iter().map(|row| row.min_level);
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
