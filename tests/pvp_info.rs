use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)))]
const SEEDED_BATTLEGROUNDS_SCRIPT: &str = r#"
    local worldOne = C_PvP.GetWorldPVPAreaInfo(1)
    if not worldOne or worldOne.name ~= "Wintergrasp" or worldOne.canEnter ~= true or worldOne.canQueue ~= true or worldOne.isActive ~= true or worldOne.minLevel ~= 80 or worldOne.startTime ~= 900 then
        return "wrong_world_area_one"
    end

    local worldTwo = C_PvP.GetWorldPVPAreaInfo(2)
    if not worldTwo or worldTwo.name ~= "Tol Barad" or worldTwo.canQueue ~= false or worldTwo.isActive ~= false then
        return "wrong_world_area_two"
    end

    if C_PvP.GetWorldPVPAreaInfo(99) ~= nil then
        return "unexpected_world_area"
    end

    if GetNumBattlegroundTypes() < 5 then
        return "missing_battleground_rows"
    end

    -- The legacy tuple is absent on modern retail; its existing assertions
    -- remain active on profiles retaining the global.
    if GetBattlegroundInfo ~= nil then
    local name, canEnter, isHoliday, isRandom, bgID, description, mapID, maxPlayers, gameType, iconTexture, _, _, hasControllingHoliday = GetBattlegroundInfo(1)
    if name ~= "Wintergrasp" or canEnter ~= true or isRandom ~= false or bgID ~= 571 or mapID ~= 571 or maxPlayers ~= 40 or hasControllingHoliday ~= 1 then
        return "wrong_world_battleground_row"
    end

    name, canEnter, isHoliday, isRandom, bgID, description, mapID, maxPlayers, gameType, iconTexture, _, _, hasControllingHoliday = GetBattlegroundInfo(3)
    if name ~= "Warsong Gulch" or canEnter ~= true or isRandom ~= false or bgID ~= 2 or mapID ~= 489 or maxPlayers ~= 10 or hasControllingHoliday ~= 0 then
        return "wrong_specific_battleground_row"
    end

    if GetBattlegroundInfo(99) ~= nil then
        return "unexpected_battleground_row"
    end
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
    assert_script_ok(SEEDED_BATTLEGROUNDS_SCRIPT);
}

/// `LFGDungeons` of 1.15.9 has these three battlegrounds; the Vanilla world has
/// no outdoor PvP zone with a queue and no random or holiday queue.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn vanilla_clients_have_only_the_three_vanilla_battlegrounds() {
    assert_script_ok(
        r#"
        local names = {}
        for index = 1, GetNumBattlegroundTypes() do
            names[index] = GetBattlegroundInfo(index)
        end
        local list = table.concat(names, ',')
        if list ~= 'Alterac Valley,Warsong Gulch,Arathi Basin' then return list end
        if GetBattlegroundInfo(4) ~= nil then return 'fourth battleground' end
        if C_PvP.GetWorldPVPAreaInfo(1) ~= nil then return 'world area' end
        if C_PvP.GetRandomBGInfo() ~= nil then return 'random battleground' end
        if C_PvP.GetHolidayBGInfo() ~= nil then return 'holiday battleground' end
        return 'ok'
        "#,
    );
}

/// `BattlemasterList` of 1.60.1.70707: rows with a map of this build, and the two random queues.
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
        if list ~= 'Alterac Valley:1:30:40,Warsong Gulch:2:489:10,Arathi Basin:3:529:15,Darkspear Islands:1157:2997:15' then return list end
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

/// `BattlemasterList` of 12.1.5.70783 and 12.1.7.70493. The player has level 70.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn retail_battlegrounds_follow_the_battlemaster_list() {
    let env = env();
    let rows = || -> String {
        env.eval(
            r#"
            local rows = {}
            for index = 1, GetNumBattlegroundTypes() do
                local info = C_PvP.GetBattlegroundInfo(index)
                rows[index] = info.battlegroundID..(info.canEnter and '' or '-')
            end
            return table.concat(rows, ' ')
            "#,
        )
        .unwrap()
    };
    assert_eq!(
        rows(),
        "1 7 30 108 120 699 708 894 1014 1017 1018 1020 1037 1110- 1141-"
    );
    env.state().borrow_mut().player.level = 90;
    assert_eq!(
        rows(),
        "1 7 30 108 120 699 708 894 1014 1017 1018 1020 1037 1110 1141"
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
