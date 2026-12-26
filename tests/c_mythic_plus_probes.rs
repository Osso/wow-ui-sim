//! Tests for `C_MythicPlus` probes backed by `SimState.mythic_plus`.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{
    MythicPlusAffix, MythicPlusLastWeeklyChest, MythicPlusRun, MythicPlusWeeklyBest, OwnedKeystone,
};

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

const MAP_INFO_OBSERVER_SETUP: &str = r#"
    A_Admin.SetManualClock(0)
    A_Admin.SetChallengeModeMapInfo(2, {name='Supplied map', id=2,
        timeLimit=1530, texture=321, backgroundTexture=654, mapID=429})
    MapInfoEventCount = 0
    MapInfoHandlerActive = false
    MapInfoHandlerReturned = false
    MapInfoObservedName = nil
    MapInfoObservedId = nil
    MapInfoObservedMapId = nil
    local frame = CreateFrame("Frame")
    frame:RegisterEvent("PLAYER_LOGIN")
    frame:RegisterEvent("CHALLENGE_MODE_MAPS_UPDATE")
    frame:SetScript("OnEvent", function(_, event)
        if event == "PLAYER_LOGIN" then
            MapInfoHandlerActive = true
            C_MythicPlus.RequestMapInfo()
            C_MythicPlus.RequestMapInfo()
            assert(MapInfoEventCount == 0)
            MapInfoHandlerActive = false
            MapInfoHandlerReturned = true
            return
        end
        assert(event == "CHALLENGE_MODE_MAPS_UPDATE")
        assert(not MapInfoHandlerActive and MapInfoHandlerReturned)
        MapInfoEventCount = MapInfoEventCount + 1
        -- efb372390a: GetMapTable lists the display season's tracked maps;
        -- the supplied record is read by its challenge map ID.
        local name, id, _, _, _, mapId = C_ChallengeMode.GetMapUIInfo(2)
        MapInfoObservedName = name
        MapInfoObservedId = id
        MapInfoObservedMapId = mapId
    end)
    "#;

// ── GetCurrentAffixes ────────────────────────────────────────────────────────

#[test]
fn get_current_affixes_returns_seeded_tyrannical() {
    let env = env();
    let (count, id, season_id): (i32, i32, i32) = env
        .eval(
            r#"
            local a = C_MythicPlus.GetCurrentAffixes()
            return #a, a[1].id, a[1].seasonID
            "#,
        )
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(id, 9, "default affix is Tyrannical (id=9)");
    assert_eq!(season_id, 14);
}

#[test]
fn get_current_affixes_reflects_mutation() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.mythic_plus.current_affixes = vec![
            MythicPlusAffix {
                id: 9,
                season_id: 14,
            },
            MythicPlusAffix {
                id: 10,
                season_id: 14,
            },
        ];
    }
    let count: i32 = env
        .eval("return #C_MythicPlus.GetCurrentAffixes()")
        .unwrap();
    assert_eq!(count, 2);
}

// ── C_ChallengeMode legacy map surface ───────────────────────────────────────

#[cfg(feature = "client-mists")]
#[test]
fn challenge_mode_map_table_seeds_mists_challenge_map() {
    let env = env();
    // Explicit fixture metadata, not a native/default challenge catalogue.
    env.exec(
        r#"
        assert(next(C_ChallengeMode.GetMapTable()) == nil)
        A_Admin.SetChallengeModeMapInfo(2, {name='Temple of the Jade Serpent', id=2,
            timeLimit=1530, texture=321, backgroundTexture=654, mapID=429})
    "#,
    )
    .unwrap();
    let (count, challenge_id, name, map_id): (i32, i32, String, i32) = env
        .eval(
            r#"
            local maps = C_ChallengeMode.GetMapTable()
            local name, _, _, _, _, mapID = C_ChallengeMode.GetMapUIInfo(maps[1])
            return #maps, maps[1], name, mapID
            "#,
        )
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(challenge_id, 2);
    assert_eq!(name, "Temple of the Jade Serpent");
    assert_eq!(map_id, 429);
    let (id, limit, texture, background): (i32, f64, f64, f64) = env
        .eval(
            r#"
        local _, id, limit, texture, background = C_ChallengeMode.GetMapUIInfo(2)
        return id, limit, texture, background
    "#,
        )
        .unwrap();
    assert_eq!(id, 2);
    assert_eq!(limit, 1530.0);
    assert_eq!(texture, 321.0);
    assert_eq!(background, 654.0);
}

#[cfg(feature = "client-mists")]
#[test]
fn the_mists_scenario_supplies_the_nine_challenge_maps() {
    let env = env();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        local maps = C_ChallengeMode.GetMapTable()
        assert(#maps == 9, "maps: " .. #maps)
        for _, id in ipairs(maps) do
            local name, infoID, seconds, texture, _, mapID = C_ChallengeMode.GetMapUIInfo(id)
            assert(name ~= "" and infoID == id and seconds >= 2700, "row " .. id)
            assert(texture > 0 and mapID > 0, "icon and map of row " .. id)
        end
        local name, _, seconds, _, _, mapID = C_ChallengeMode.GetMapUIInfo(58)
        assert(name == "Shado-Pan Monastery" and seconds == 3600 and mapID == 959)
        "#,
    )
    .unwrap();
}

/// Rows of `MapChallengeMode`, build 5.5.4.70268. The instance map selects them, not the
/// challenge ID (clean-room answer 284).
#[cfg(feature = "client-mists")]
#[test]
fn each_mists_challenge_map_has_five_medal_limits_of_its_own() {
    let env = env();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        local function check(mapID, medals, limits)
            local count = C_ChallengeMode.GetNumMedals(mapID)
            local times = table.concat(C_ChallengeMode.GetChallengeModeMapTimes(mapID), " ")
            assert(count == medals and times == limits, mapID .. ": " .. count .. ", " .. times)
        end
        check(960, 5, "2700 1500 900 615 480")
        check(959, 5, "3600 2100 1260 840 600")
        check("961", 5, "2700 1260 720 495 375")
        check(961.9, 5, "2700 1260 720 495 375")
        check(2, 0, "")
        check(56, 0, "")
        assert(select('#', C_ChallengeMode.GetChallengeBestTime(960)) == 2)
        assert(select('#', C_ChallengeMode.GetChallengeBestTime(2)) == 0)
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-mists")]
#[test]
fn the_medal_limits_of_each_map_go_from_the_slowest_to_the_fastest() {
    let env = env();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        for _, id in ipairs(C_ChallengeMode.GetMapTable()) do
            local _, _, timeLimit, _, _, mapID = C_ChallengeMode.GetMapUIInfo(id)
            local times = C_ChallengeMode.GetChallengeModeMapTimes(mapID)
            assert(#times == C_ChallengeMode.GetNumMedals(mapID), "count of " .. id)
            assert(times[1] == timeLimit, "slowest limit of " .. id)
            for medal = 2, #times do
                assert(times[medal] < times[medal - 1], "order of " .. id)
            end
        end
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-mists")]
#[test]
fn medal_getters_reject_a_missing_or_wrong_map() {
    let env = env();
    env.exec(
        r##"
        local usages = {
            GetNumMedals = "Usage: local numMedals = C_ChallengeMode.GetNumMedals(mapID)",
            GetChallengeModeMapTimes =
                "Usage: local mapTimes = C_ChallengeMode.GetChallengeModeMapTimes(mapID)",
        }
        local range = "outside of expected range -2147483648 to 2147483647 - "
        for name, usage in pairs(usages) do
            local function check(expected, ...)
                local ok, message = pcall(C_ChallengeMode[name], ...)
                assert(not ok and message:find(expected, 1, true), name .. ": " .. tostring(message))
            end
            check(usage)
            check(usage, nil)
            check(range .. usage, "map")
            check(range .. usage, {})
            check(range .. usage, 2147483648)
        end
        "##,
    )
    .unwrap();
}

/// A limit includes its own second, and the highest limit that holds gives the medal. Challenge 2
/// has the limits 2700, 1500, 900, 615 and 480.
#[cfg(feature = "client-mists")]
#[test]
fn a_run_without_a_supplied_medal_gets_the_highest_limit_that_holds() {
    let env = env();
    env.state().borrow_mut().populate_shipped_scenario();
    let cases = [
        (480, 5),
        (481, 4),
        (615, 4),
        (616, 3),
        (1_500, 2),
        (2_700, 1),
        (2_701, 0),
    ];
    for (seconds, medal) in cases {
        supply_season_runs(&env, &[(seconds, None)]);
        assert_eq!(season_times(&env).2, medal, "{seconds} s");
    }
}

#[cfg(feature = "client-mists")]
#[test]
fn the_supplied_medal_of_the_fastest_run_wins_over_the_limits() {
    let env = env();
    env.state().borrow_mut().populate_shipped_scenario();
    supply_season_runs(&env, &[(1_900, Some(4)), (700, Some(1)), (2_000, Some(5))]);
    assert_eq!(season_times(&env), (700_000, 2_000_000, 1));
}

/// Runs of challenge 2 in the order of their dates: seconds and supplied medal.
#[cfg(feature = "client-mists")]
fn supply_season_runs(env: &WowLuaEnv, runs: &[(i32, Option<i32>)]) {
    let mut sim = env.state().borrow_mut();
    let season = sim.mythic_plus.current_season;
    let run = |&(seconds, medal): &(i32, Option<i32>)| MythicPlusRun {
        medal,
        ..season_run(2, season, seconds)
    };
    sim.mythic_plus.run_history = runs.iter().map(run).collect();
}

/// Best time, last time and medal of challenge 2.
#[cfg(classic_client_api)]
fn season_times(env: &WowLuaEnv) -> (i32, i32, i32) {
    env.eval(
        "local info = C_MythicPlus.GetSeasonTimesForMap(2) \
         return info.bestTime, info.lastTime, info.medal",
    )
    .unwrap()
}

#[cfg(classic_client_api)]
fn season_run(map_challenge_mode_id: i32, season: i32, duration_sec: i32) -> MythicPlusRun {
    MythicPlusRun {
        map_challenge_mode_id,
        level: 0,
        completed: true,
        season,
        run_score: 0.0,
        this_week: true,
        duration_sec,
        #[cfg(feature = "client-mists")]
        medal: None,
    }
}

#[test]
fn challenge_mode_best_time_defaults_empty() {
    let env = env();
    let (guild_best, realm_best): (Option<i32>, Option<i32>) = env
        .eval("return C_ChallengeMode.GetChallengeBestTime(2)")
        .unwrap();
    assert_eq!(guild_best, None);
    assert_eq!(realm_best, None);
}

#[test]
fn challenge_mode_reward_rows_are_empty_by_default() {
    let env = env();
    let (num_medals, slowest_limit, rewards): (i32, Option<i32>, i32) = env
        .eval(
            r#"
            local times = C_ChallengeMode.GetChallengeModeMapTimes(429)
            return C_ChallengeMode.GetNumMedals(429),
                   times[1],
                   C_ChallengeMode.GetNumChallengeMapRewards(429, 1)
            "#,
        )
        .unwrap();
    // Mists has no medal without a record of the map.
    let expected = if cfg!(feature = "client-mists") {
        (0, None)
    } else {
        (3, Some(2700))
    };
    assert_eq!((num_medals, slowest_limit), expected);
    assert_eq!(rewards, 0);
}

// ── GetCurrentSeason ─────────────────────────────────────────────────────────

#[test]
fn get_current_season_returns_14() {
    let env = env();
    let season: i32 = env.eval("return C_MythicPlus.GetCurrentSeason()").unwrap();
    assert_eq!(season, 14);
}

// ── C_ChallengeMode map probes ────────────────────────────────────────────────

#[test]
fn challenge_mode_get_map_table_returns_iterable_table() {
    let env = env();
    let result: bool = env
        .eval(
            r#"
            local maps = C_ChallengeMode.GetMapTable()
            for _ in ipairs(maps) do
            end
            return type(maps) == "table"
            "#,
        )
        .unwrap();
    assert!(result);
}

#[test]
fn affix_info_returns_name_description_and_icon() {
    let env = env();
    let (global_name, challenge_name, tww_name, pulsar_name, description_type, icon): (
        String,
        String,
        String,
        String,
        String,
        i32,
    ) = env
        .eval(
            r#"
            local globalName, description, icon = GetAffixInfo(9)
            local challengeName = C_ChallengeMode.GetAffixInfo(9)
            local twwName = GetAffixInfo(148)
            local pulsarName = GetAffixInfo(162)
            return globalName, challengeName, twwName, pulsarName, type(description), icon
            "#,
        )
        .unwrap();
    assert_eq!(global_name, "Tyrannical");
    assert_eq!(challenge_name, "Tyrannical");
    assert_eq!(tww_name, "Xal'atath's Bargain: Ascendant");
    assert_eq!(pulsar_name, "Xal'atath's Bargain: Pulsar");
    assert_eq!(description_type, "string");
    assert_ne!(icon, 0);
}

// ── GetLastWeeklyChest ───────────────────────────────────────────────────────

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn get_last_weekly_chest_returns_nothing_by_default() {
    let env = env();
    env.state().borrow_mut().mythic_plus.last_weekly_chest = None;
    let count: i32 = env
        .eval(
            r#"
            local function count_rets(...)
                return select('#', ...)
            end
            return count_rets(C_MythicPlus.GetLastWeeklyChest())
            "#,
        )
        .unwrap();
    assert_eq!(count, 0, "no weekly chest tracked by default");
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn request_helpers_are_callable_noops() {
    let env = env();
    let ok: bool = env
        .eval(
            r#"
            C_MythicPlus.RequestCurrentAffixes()
            C_MythicPlus.RequestMapInfo()
            C_MythicPlus.RequestRewards()
            return true
            "#,
        )
        .unwrap();
    assert!(ok);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn get_last_weekly_chest_returns_supplied_cache_values() {
    let env = env();
    for (challenge_map_id, level) in [(399, 12), (501, 17)] {
        env.state().borrow_mut().mythic_plus.last_weekly_chest = Some(MythicPlusLastWeeklyChest {
            challenge_map_id,
            level,
        });
        let result: (i32, i32) = env
            .eval("return C_MythicPlus.GetLastWeeklyChest()")
            .expect("last weekly chest should publish its cached values");
        assert_eq!(result, (challenge_map_id, level));
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn mythic_plus_request_events_are_deferred() {
    let env = env();
    env.exec("A_Admin.SetManualClock(0)").unwrap();
    env.exec(
        r#"
        MythicPlusEventCounts = {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("MYTHIC_PLUS_CURRENT_AFFIX_UPDATE")
        frame:RegisterEvent("CHALLENGE_MODE_MAPS_UPDATE")
        frame:RegisterEvent("WEEKLY_REWARDS_UPDATE")
        frame:SetScript("OnEvent", function(_, event)
            MythicPlusEventCounts[event] = (MythicPlusEventCounts[event] or 0) + 1
        end)
        assert(select('#', C_MythicPlus.RequestCurrentAffixes()) == 0)
        C_MythicPlus.RequestCurrentAffixes()
        assert(select('#', C_MythicPlus.RequestRewards()) == 0)
        C_MythicPlus.RequestRewards()
        C_MythicPlus.RequestMapInfo()
        C_MythicPlus.RequestMapInfo()
        assert(next(MythicPlusEventCounts) == nil)
        "#,
    )
    .expect("request APIs should not dispatch response events inline");
    env.process_timers()
        .expect("deferred request responses should dispatch at the next timer boundary");
    env.exec(
        "assert(MythicPlusEventCounts.MYTHIC_PLUS_CURRENT_AFFIX_UPDATE == 2 and MythicPlusEventCounts.CHALLENGE_MODE_MAPS_UPDATE == 1 and MythicPlusEventCounts.WEEKLY_REWARDS_UPDATE == 2)",
    )
    .expect("request throttles and deferred response counts should match R88ev policy");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn request_map_info_coalesces_and_delivers_supplied_data_after_handler() {
    let env = env();
    install_map_info_observer(&env);
    assert_initial_map_info_response_is_deferred(&env);
    assert_map_info_request_cooldown(&env);
}

fn install_map_info_observer(env: &WowLuaEnv) {
    env.exec(MAP_INFO_OBSERVER_SETUP).unwrap();
}

fn assert_initial_map_info_response_is_deferred(env: &WowLuaEnv) {
    env.fire_event("PLAYER_LOGIN").unwrap();
    env.exec("assert(MapInfoEventCount == 0 and MapInfoHandlerReturned)")
        .unwrap();
    env.exec("A_Admin.AdvanceTime(0)").unwrap();
    env.exec(
        "assert(MapInfoEventCount == 1 and MapInfoObservedName == 'Supplied map' and MapInfoObservedId == 2 and MapInfoObservedMapId == 429)",
    )
    .unwrap();
}

fn assert_map_info_request_cooldown(env: &WowLuaEnv) {
    env.exec("C_MythicPlus.RequestMapInfo(); assert(MapInfoEventCount == 1)")
        .unwrap();
    env.exec("A_Admin.AdvanceTime(60); C_MythicPlus.RequestMapInfo()")
        .unwrap();
    env.exec("assert(MapInfoEventCount == 1)").unwrap();
    env.exec("A_Admin.AdvanceTime(0.01); C_MythicPlus.RequestMapInfo()")
        .unwrap();
    env.exec("assert(MapInfoEventCount == 1)").unwrap();
    env.exec("A_Admin.AdvanceTime(0)").unwrap();
    env.exec("assert(MapInfoEventCount == 2 and MapInfoObservedMapId == 429)")
        .unwrap();
}

// ── GetRunHistory ─────────────────────────────────────────────────────────────

#[test]
fn get_run_history_empty_by_default() {
    let env = env();
    env.state().borrow_mut().mythic_plus.run_history.clear();
    let count: i32 = env
        .eval("return #C_MythicPlus.GetRunHistory(false, false, false)")
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn get_run_history_returns_seeded_runs() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.mythic_plus.run_history = vec![MythicPlusRun {
            map_challenge_mode_id: 399,
            level: 10,
            completed: true,
            season: 14,
            run_score: 150.0,
            this_week: true,
            duration_sec: 1800,
            #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
            completion_date: Some(wow_ui_sim::c_api::c_mythic_plus_calendar::CalendarTime {
                month_day: 3,
                month: 10,
                weekday: 7,
                year: 2026,
                hour: 12,
                minute: 34,
            }),
            #[cfg(feature = "client-mists")]
            medal: None,
        }];
    }
    let (count, map_id, level, completed): (i32, i32, i32, bool) = env
        .eval(
            r#"
            local runs = C_MythicPlus.GetRunHistory(false, false, false)
            local r = runs[1]
            return #runs, r.mapChallengeModeID, r.level, r.completed
            "#,
        )
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(map_id, 399);
    assert_eq!(level, 10);
    assert!(completed);
}

#[cfg(classic_client_api)]
#[test]
fn season_times_follow_the_supplied_runs_of_the_map() {
    let env = env();
    let count: i32 = env
        .eval("return select('#', C_MythicPlus.GetSeasonTimesForMap(2))")
        .unwrap();
    assert_eq!(count, 0, "a player without a run has no times");
    {
        let mut sim = env.state().borrow_mut();
        let season = sim.mythic_plus.current_season;
        sim.mythic_plus.run_history = vec![
            season_run(2, season, 1_500),
            season_run(56, season, 600),
            season_run(2, season - 1, 700),
            season_run(2, season, 1_900),
        ];
    }
    // Mists has the limits of the record only, and this environment has no record.
    let medal = if cfg!(feature = "client-mists") { 0 } else { 2 };
    assert_eq!(season_times(&env), (1_500_000, 1_900_000, medal));
}

// ── GetSeasonBestAffixScoreInfoForMap ─────────────────────────────────────────

#[test]
fn get_season_best_affix_score_info_returns_nothing_by_default() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
            local function count_rets(...)
                return select('#', ...)
            end
            return count_rets(C_MythicPlus.GetSeasonBestAffixScoreInfoForMap(399))
            "#,
        )
        .unwrap();
    assert_eq!(
        count, 0,
        "no season best data by default (mayreturnnothing)"
    );
}

// ── GetWeeklyChestRewardLevel ─────────────────────────────────────────────────

#[test]
fn get_weekly_chest_reward_level_returns_four_zeros() {
    let env = env();
    let (a, b, c, d): (i32, i32, i32, i32) = env
        .eval("return C_MythicPlus.GetWeeklyChestRewardLevel()")
        .unwrap();
    assert_eq!((a, b, c, d), (0, 0, 0, 0));
}

// ── GetOwnedKeystoneLevel ─────────────────────────────────────────────────────

#[test]
fn get_owned_keystone_level_publishes_nothing_without_an_owned_key() {
    // The client searches a player-owned collection for a qualifying entry and,
    // when none passes, has no keystone context at all and publishes nothing
    // (Q3, proved). Original consumers take the same branch for nil and for 0:
    // Blizzard_ChallengesUI/Mainline/Blizzard_ChallengesUI.lua:246 and :312 test
    // the result for truthiness, and :383 stores it.
    let env = env();
    env.state().borrow_mut().mythic_plus.owned_keystone = None;
    let count: i32 = env
        .eval("return select('#', C_MythicPlus.GetOwnedKeystoneLevel())")
        .unwrap();
    assert_eq!(count, 0, "an absent keystone context publishes nothing");
}

#[test]
fn get_owned_keystone_level_publishes_zero_when_the_context_has_no_field() {
    // Context present, no matching field: integer 0 (Q3, proved).
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.mythic_plus.owned_keystone = Some(OwnedKeystone {
            level: 0,
            challenge_map_id: 0,
        });
    }
    let (count, level): (i32, i32) = env
        .eval(
            "return select('#', C_MythicPlus.GetOwnedKeystoneLevel()), \
             C_MythicPlus.GetOwnedKeystoneLevel()",
        )
        .unwrap();
    assert_eq!(count, 1, "a present context publishes one value");
    assert_eq!(level, 0, "no field with the wanted tag carries 0");
}

#[test]
fn get_owned_keystone_level_returns_level_when_set() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.mythic_plus.owned_keystone = Some(OwnedKeystone {
            level: 15,
            challenge_map_id: 0,
        });
    }
    let level: i32 = env
        .eval("return C_MythicPlus.GetOwnedKeystoneLevel()")
        .unwrap();
    assert_eq!(level, 15);
}

// ── GetOwnedKeystoneChallengeMapID ────────────────────────────────────────────

// Wrath pins no generated documentation; the reader is unpublished there.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_owned_keystone_challenge_map_id_publishes_nothing_without_an_owned_key() {
    // Same absent-context arm as the level reader: nothing published (Q3,
    // proved). No pinned Blizzard addon calls this reader.
    let env = env();
    env.state().borrow_mut().mythic_plus.owned_keystone = None;
    let count: i32 = env
        .eval("return select('#', C_MythicPlus.GetOwnedKeystoneChallengeMapID())")
        .unwrap();
    assert_eq!(count, 0, "an absent keystone context publishes nothing");
}

// Wrath pins no generated documentation; the reader is unpublished there.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_owned_keystone_challenge_map_id_publishes_zero_when_the_context_has_no_field() {
    // Context present, no entry carrying the keystone marker: integer 0 (Q3,
    // proved).
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.mythic_plus.owned_keystone = Some(OwnedKeystone {
            level: 0,
            challenge_map_id: 0,
        });
    }
    let (count, map_id): (i32, i32) = env
        .eval(
            "return select('#', C_MythicPlus.GetOwnedKeystoneChallengeMapID()), \
             C_MythicPlus.GetOwnedKeystoneChallengeMapID()",
        )
        .unwrap();
    assert_eq!(count, 1, "a present context publishes one value");
    assert_eq!(map_id, 0, "no entry with the keystone marker carries 0");
}

// Wrath pins no generated documentation; the reader is unpublished there.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_owned_keystone_challenge_map_id_returns_the_owned_key_map() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.mythic_plus.owned_keystone = Some(OwnedKeystone {
            level: 12,
            challenge_map_id: 499,
        });
    }
    let (map_id, level): (i32, i32) = env
        .eval(
            "return C_MythicPlus.GetOwnedKeystoneChallengeMapID(), C_MythicPlus.GetOwnedKeystoneLevel()",
        )
        .unwrap();
    assert_eq!(map_id, 499);
    assert_eq!(level, 12);
}

// ── GetOwnedKeystoneMapID ─────────────────────────────────────────────────────

#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_owned_keystone_map_id_publishes_nothing_without_an_owned_key() {
    let env = env();
    env.state().borrow_mut().mythic_plus.owned_keystone = None;
    let count: i32 = env
        .eval("return select('#', C_MythicPlus.GetOwnedKeystoneMapID())")
        .unwrap();
    assert_eq!(count, 0, "no owned key publishes no map ID");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_owned_keystone_map_id_maps_owned_challenge_id() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.mythic_plus.owned_keystone = Some(OwnedKeystone {
            level: 12,
            challenge_map_id: 499,
        });
    }
    let (count, map_id): (i32, i32) = env
        .eval(
            r#"
            local function count_returns(...)
                return select('#', ...)
            end
            local count = count_returns(C_MythicPlus.GetOwnedKeystoneMapID())
            return count, C_MythicPlus.GetOwnedKeystoneMapID()
            "#,
        )
        .unwrap();
    assert_eq!(count, 1, "an owned keystone publishes one map ID");
    assert_eq!(map_id, 2649, "challenge mode 499 maps to instance map 2649");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_owned_keystone_map_id_publishes_nothing_for_unknown_challenge_id() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.mythic_plus.owned_keystone = Some(OwnedKeystone {
            level: 12,
            challenge_map_id: 999_999,
        });
    }
    let count: i32 = env
        .eval("return select('#', C_MythicPlus.GetOwnedKeystoneMapID())")
        .unwrap();
    assert_eq!(count, 0, "an unmapped challenge ID publishes nothing");
}

// ── GetWeeklyBestForMap ───────────────────────────────────────────────────────

#[test]
fn get_weekly_best_for_map_returns_nothing_when_no_data() {
    let env = env();
    env.state()
        .borrow_mut()
        .mythic_plus
        .weekly_best_per_map
        .clear();
    let count: i32 = env
        .eval(
            r#"
            local function count_rets(...)
                return select('#', ...)
            end
            return count_rets(C_MythicPlus.GetWeeklyBestForMap(399))
            "#,
        )
        .unwrap();
    assert_eq!(count, 0, "no weekly best = mayreturnnothing");
}

#[test]
fn get_weekly_best_for_map_returns_seeded_data() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.mythic_plus.weekly_best_per_map.insert(
            399,
            MythicPlusWeeklyBest {
                map_challenge_mode_id: 399,
                level: 12,
                duration_sec: 1500,
                score: 180.0,
                #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
                completion_date: Some(wow_ui_sim::c_api::c_mythic_plus_calendar::CalendarTime {
                    month_day: 3,
                    month: 10,
                    weekday: 7,
                    year: 2026,
                    hour: 12,
                    minute: 34,
                }),
                #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
                affix_ids: vec![],
                #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
                members: vec![],
            },
        );
    }
    let (duration, level): (i32, i32) = env
        .eval("return C_MythicPlus.GetWeeklyBestForMap(399)")
        .unwrap();
    assert_eq!(duration, 1500);
    assert_eq!(level, 12);
}

// ── IsMythicPlusActive ────────────────────────────────────────────────────────

#[test]
fn is_mythic_plus_active_follows_default_season() {
    let env = env();
    let active: bool = env
        .eval("return C_MythicPlus.IsMythicPlusActive()")
        .unwrap();
    assert_eq!(
        active,
        wow_ui_sim::client_profile::ACTIVE.uses_tracked_season_maps()
    );
}

#[test]
fn is_mythic_plus_active_toggle() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.mythic_plus.season_active = true;
        sim.mythic_plus.is_active = false;
    }
    let active: bool = env
        .eval("return C_MythicPlus.IsMythicPlusActive()")
        .unwrap();
    assert!(active);
}

// ── IsWeeklyRewardAvailable ───────────────────────────────────────────────────

#[cfg(not(feature = "retail-12-0-0"))]
#[test]
fn is_weekly_reward_available_false_by_default() {
    let env = env();
    let available: bool = env
        .eval("return C_MythicPlus.IsWeeklyRewardAvailable()")
        .unwrap();
    assert!(!available);
}

#[cfg(not(feature = "retail-12-0-0"))]
#[test]
fn is_weekly_reward_available_toggle() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.mythic_plus.is_weekly_reward_available = true;
    }
    let available: bool = env
        .eval("return C_MythicPlus.IsWeeklyRewardAvailable()")
        .unwrap();
    assert!(available);
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_keystone_reward_level_reads_supplied_difficulty() {
    let env = env();
    env.exec(r#"
        A_Admin.SetActivityCatalog('{"mythicRewardLevels":{"2":{"weekly":250,"endOfRun":240},"8":{"weekly":270,"endOfRun":263}}}')
        assert(C_MythicPlus.GetRewardLevelFromKeystoneLevel(2) == 250)
        assert(C_MythicPlus.GetRewardLevelFromKeystoneLevel(8) == 270)
        assert(C_MythicPlus.GetRewardLevelFromKeystoneLevel(3) == nil)
    "#).unwrap();
}
