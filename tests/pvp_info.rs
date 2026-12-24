use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)))]
const SEEDED_BATTLEGROUNDS_SCRIPT: &str = r#"
    local worldOne = C_PvP.GetWorldPVPAreaInfo(WINTERGRASP_INDEX)
    if not worldOne or worldOne.name ~= "Wintergrasp" or worldOne.canEnter ~= true or worldOne.canQueue ~= true or worldOne.isActive ~= true or worldOne.minLevel ~= 80 or worldOne.startTime ~= 900 then
        return "wrong_world_area_one"
    end

    local worldTwo = C_PvP.GetWorldPVPAreaInfo(TOL_BARAD_INDEX)
    if not worldTwo or worldTwo.name ~= "Tol Barad" or worldTwo.canQueue ~= false or worldTwo.isActive ~= false then
        return "wrong_world_area_two"
    end

    if C_PvP.GetWorldPVPAreaInfo(99) ~= nil then
        return "unexpected_world_area"
    end

    local holiday = C_PvP.GetHolidayBGInfo()
    if not holiday or holiday.bgID ~= 108 or holiday.bgIndex ~= 2 or holiday.name ~= "Warsong Scramble" or holiday.canQueue ~= true or holiday.minLevel ~= 10 then
        return "wrong_holiday_bg"
    end

    return "ok"
"#;

const LOCKLIST_SCRIPT: &str = r#"
    if C_PvP.GetLocklistMap(1) ~= 0 or C_PvP.GetLocklistMapName(1) ~= nil then
        return "locklist_not_empty"
    end

    C_PvP.SetLocklistMap(566)
    if C_PvP.GetLocklistMap(1) ~= 566 or C_PvP.GetLocklistMapName(1) ~= "Eye of the Storm" then
        return "wrong_first_locklist_entry"
    end

    C_PvP.SetLocklistMap(727)
    if C_PvP.GetLocklistMap(2) ~= 727 or C_PvP.GetLocklistMapName(2) ~= "Silvershard Mines" then
        return "wrong_second_locklist_entry"
    end

    C_PvP.SetLocklistMap(566)
    if C_PvP.GetLocklistMap(1) ~= 566 or C_PvP.GetLocklistMap(2) ~= 727 then
        return "duplicate_locklist_inserted"
    end

    C_PvP.ClearLocklistMap(566)
    if C_PvP.GetLocklistMap(1) ~= 727 or C_PvP.GetLocklistMapName(1) ~= "Silvershard Mines" or C_PvP.GetLocklistMap(2) ~= 0 or C_PvP.GetLocklistMapName(2) ~= nil then
        return "wrong_locklist_after_clear"
    end

    C_PvP.ClearLocklistMap(727)
    if C_PvP.GetLocklistMap(1) ~= 0 or C_PvP.GetLocklistMap(2) ~= 0 then
        return "locklist_not_cleared"
    end

    return "ok"
"#;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

fn assert_script_ok(script: &str) {
    let result: String = env()
        .eval(script)
        .expect("C_PvP methods should be queryable");
    assert_eq!(result, "ok");
}

#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)))]
#[test]
fn pvp_info_methods_use_seeded_world() {
    // Mists: the index of the battleground list, as in the vendor panel.
    let (wintergrasp, tol_barad) = if cfg!(feature = "client-mists") {
        ("8", "11")
    } else {
        ("1", "2")
    };
    assert_script_ok(
        &SEEDED_BATTLEGROUNDS_SCRIPT
            .replace("WINTERGRASP_INDEX", wintergrasp)
            .replace("TOL_BARAD_INDEX", tol_barad),
    );
}

/// INFERRED rows: none has the list flag in 1.15.9, but `BattlefieldFrame.lua` reads
/// the name, the ID and the long description. The Vanilla world has no outdoor PvP
/// zone with a queue and no random or holiday queue.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn vanilla_clients_list_the_three_battlegrounds() {
    assert_script_ok(
        r#"
        local rows = {}
        for index = 1, GetNumBattlegroundTypes() do
            local name, _, _, _, id, _, mapID, maxPlayers, _, _, _, long = GetBattlegroundInfo(index)
            rows[index] = table.concat({name, id, mapID, maxPlayers}, ':')
            if not long:find(name, 1, true) then return 'long description ' .. index end
        end
        local list = table.concat(rows, ',')
        if list ~= 'Warsong Gulch:2:489:10,Arathi Basin:3:529:15,Alterac Valley:1:30:40' then return list end
        if GetBattlegroundInfo(4) ~= nil then return 'fourth battleground' end
        if C_PvP.GetWorldPVPAreaInfo(1) ~= nil then return 'world area' end
        if C_PvP.GetRandomBGInfo() ~= nil then return 'random battleground' end
        if C_PvP.GetHolidayBGInfo() ~= nil then return 'holiday battleground' end
        return 'ok'
        "#,
    );
}

/// `BattlemasterList` of 1.60.1.70707: the listed rows, and the two random queues.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_battlegrounds_follow_its_battlemaster_list() {
    assert_script_ok(
        r#"
        local rows = {}
        for index = 1, GetNumBattlegroundTypes() do
            local info = C_PvP.GetBattlegroundInfo(index)
            rows[index] = table.concat({info.name, info.battlegroundID, info.mapID, info.maxPlayers}, ':')
        end
        if GetBattlegroundInfo ~= nil then return 'global of the older clients' end
        local list = table.concat(rows, ',')
        if list ~= 'Warsong Gulch:2:489:10,Arathi Basin:3:529:15,Darkspear Islands:1157:2997:15' then return list end
        local random, epic = C_PvP.GetRandomBGInfo(), C_PvP.GetRandomEpicBGInfo()
        if random.bgID ~= 32 or random.minLevel ~= 10 or random.maxLevel ~= 60 then return 'random queue' end
        if epic.bgID ~= 901 or epic.minLevel ~= 10 or epic.maxLevel ~= 60 then return 'epic queue' end
        if epic.canQueue then return 'epic queue without a map' end
        if C_PvP.GetWorldPVPAreaInfo(1) ~= nil then return 'world area' end
        if C_PvP.GetHolidayBGInfo() ~= nil then return 'holiday battleground' end
        return 'ok'
        "#,
    );
}

/// The list at two player levels. `-` marks a row that the player cannot enter.
/// Mists: Isle of Conquest (30) starts at level 71, but its first bracket at 75.
#[test]
fn battlegrounds_follow_the_listed_rows_and_level_brackets() {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    let env = env();
    let rows_at = |level| -> String {
        env.state().borrow_mut().player.level = level;
        env.eval(
            r#"
            local function read(index)
                if GetBattlegroundInfo then
                    local _, canEnter, _, _, id = GetBattlegroundInfo(index)
                    return id, canEnter
                end
                local info = C_PvP.GetBattlegroundInfo(index)
                return info.battlegroundID, info.canEnter
            end
            local rows = {}
            for index = 1, GetNumBattlegroundTypes() do
                local id, canEnter = read(index)
                rows[index] = id..(canEnter and '' or '-')
            end
            return table.concat(rows, ' ')
            "#,
        )
        .unwrap()
    };
    let expected = match ACTIVE {
        ClientProfile::Era | ClientProfile::Anniversary => [(50, "2 3 1-"), (51, "2 3 1")],
        ClientProfile::WowForever => [(29, "2 3 1157-"), (30, "2 3 1157")],
        ClientProfile::Wrath => [(70, "2 3 1 7 9- 30- 32"), (71, "2 3 1 7 9 30 32")],
        ClientProfile::Mists => [
            (74, "32 2 3 7 1 9 30- 1089 108- 120- 1116- 699- 708- 754-"),
            (90, "32 2 3 7 1 9 30 1089 108 120 1116 699 708 754"),
        ],
        _ => [
            (
                70,
                "1014 1018 1 7 30 120 1017 1020 108 708 699 894 1037 1110- 1141-",
            ),
            (
                90,
                "1014 1018 1 7 30 120 1017 1020 108 708 699 894 1037 1110 1141",
            ),
        ],
    };
    for (level, rows) in expected {
        assert_eq!(rows_at(level), rows, "level {level}");
    }
}

/// The first index is 1. An index outside the list returns one `nil`.
#[cfg(modern_retail_api)]
#[test]
fn battleground_info_takes_a_one_based_index() {
    assert_script_ok(
        r#"
        local count = GetNumBattlegroundTypes()
        for index = 1, count do
            if type(C_PvP.GetBattlegroundInfo(index)) ~= 'table' then return 'row ' .. index end
        end
        for _, index in ipairs({0, count + 1}) do
            if select('#', C_PvP.GetBattlegroundInfo(index)) ~= 1 then return 'result count' end
            if C_PvP.GetBattlegroundInfo(index) ~= nil then return 'row outside the list' end
        end
        local ok, message = pcall(C_PvP.GetBattlegroundInfo)
        local usage = 'Usage: local battlegroundInfo = C_PvP.GetBattlegroundInfo(battlegroundIndex)'
        if ok or not message:find(usage, 1, true) then return 'usage error' end
        return 'ok'
        "#,
    );
}

/// Fields of the older tuple: a battleground, the random row and an outdoor zone.
#[cfg(feature = "client-mists")]
#[test]
fn mists_battleground_tuple_marks_random_and_outdoor_rows() {
    assert_script_ok(
        r#"
        local name, _, _, isRandom, id, _, mapID, maxPlayers, gameType, icon, _, _, outdoor = GetBattlegroundInfo(2)
        if name ~= 'Warsong Gulch' or isRandom or id ~= 2 or mapID ~= 489 or maxPlayers ~= 10 then return 'row' end
        if gameType ~= 'Capture the Flag' or icon ~= 136365 or outdoor ~= 0 then return 'row details' end
        if not select(4, GetBattlegroundInfo(1)) then return 'random row' end
        name, _, _, _, id, _, _, _, _, icon, _, _, outdoor = GetBattlegroundInfo(8)
        if name ~= 'Wintergrasp' or id ~= 1089 or icon ~= nil or outdoor ~= 1 then return 'outdoor row' end
        if C_PvP.GetWorldPVPAreaInfo(2) ~= nil then return 'zone of a battleground' end
        if GetBattlegroundInfo(0) ~= nil or GetBattlegroundInfo(15) ~= nil then return 'outside the list' end
        return 'ok'
        "#,
    );
}

#[test]
fn locklist_keeps_the_order_of_its_maps() {
    assert_script_ok(LOCKLIST_SCRIPT);
}

#[test]
fn get_personal_rated_info_returns_retail_shaped_inert_tuple() {
    let env = env();

    let (count, rating, season_best, weekly_best, has_won, pvp_tier_is_nil): (
        i32,
        i32,
        i32,
        i32,
        bool,
        bool,
    ) = env
        .eval(
            r##"
            local rating, seasonBest, weeklyBest, seasonPlayed, seasonWon,
                  weeklyPlayed, weeklyWon, lastWeeksBest, hasWon, pvpTier,
                  ranking, roundsSeasonPlayed, roundsSeasonWon,
                  roundsWeeklyPlayed, roundsWeeklyWon = GetPersonalRatedInfo(1)
            return select("#", GetPersonalRatedInfo(1)),
                   rating,
                   seasonBest,
                   weeklyBest,
                   hasWon,
                   pvpTier == nil
            "##,
        )
        .unwrap();

    assert_eq!(count, 15);
    assert_eq!((rating, season_best, weekly_best), (0, 0, 0));
    assert!(!has_won);
    assert!(pvp_tier_is_nil);
}
