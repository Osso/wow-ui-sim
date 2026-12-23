//! Tests for achievements: earn/remove via admin API, query via GetAchievementInfo.

use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::AchievementInfo;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

/// Supplied simulator state only; no native reward catalog or unknown-ID contract.
#[test]
fn test_reward_item_id_tracks_supplied_achievement_state() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        for (achievement_id, reward_item_id) in [(700001, Some(180001)), (700002, None)] {
            state.achievements.insert(
                achievement_id,
                AchievementInfo {
                    achievement_id,
                    name: format!("Reward fixture {achievement_id}"),
                    points: 10,
                    description: String::new(),
                    flags: 0,
                    icon: 0,
                    reward_text: String::new(),
                    is_guild: false,
                    is_statistic: false,
                    reward_item_id,
                },
            );
        }
    }
    let initial: (i64, bool, i64, i64) = env
        .eval(
            r#"
            return C_AchievementInfo.GetRewardItemID(700001),
                   C_AchievementInfo.GetRewardItemID(700002) == nil,
                   select('#', C_AchievementInfo.GetRewardItemID(700001)),
                   select('#', C_AchievementInfo.GetRewardItemID(700002))
            "#,
        )
        .unwrap();
    assert_eq!(initial, (180001, true, 1, 1));

    {
        let mut state = env.state().borrow_mut();
        state.achievements.get_mut(&700001).unwrap().reward_item_id = None;
        state.achievements.get_mut(&700002).unwrap().reward_item_id = Some(180002);
    }
    let updated: (bool, i64, i64, i64) = env
        .eval(
            r#"
            return C_AchievementInfo.GetRewardItemID(700001) == nil,
                   C_AchievementInfo.GetRewardItemID(700002),
                   select('#', C_AchievementInfo.GetRewardItemID(700001)),
                   select('#', C_AchievementInfo.GetRewardItemID(700002))
            "#,
        )
        .unwrap();
    assert_eq!(updated, (true, 180002, 1, 1));
}

#[test]
fn test_achievement_not_completed_by_default() {
    let env = env();
    let completed: bool = env
        .eval("local _, _, _, c = GetAchievementInfo(6); return c")
        .unwrap();
    assert!(!completed);
}

#[test]
fn test_earn_achievement() {
    let env = env();
    env.exec("A_Admin.SetAchievementEarned(6, true)").unwrap();
    let completed: bool = env
        .eval("local _, _, _, c = GetAchievementInfo(6); return c")
        .unwrap();
    assert!(completed);
}

#[test]
fn test_remove_achievement() {
    let env = env();
    env.exec("A_Admin.SetAchievementEarned(6, true)").unwrap();
    env.exec("A_Admin.SetAchievementEarned(6, false)").unwrap();
    let completed: bool = env
        .eval("local _, _, _, c = GetAchievementInfo(6); return c")
        .unwrap();
    assert!(!completed);
}

#[test]
fn test_has_achievement_false_by_default() {
    let env = env();
    let has: bool = env.eval("return A_Admin.HasAchievement(999)").unwrap();
    assert!(!has);
}

#[test]
fn test_has_achievement_true_after_earning() {
    let env = env();
    env.exec("A_Admin.SetAchievementEarned(999, true)").unwrap();
    let has: bool = env.eval("return A_Admin.HasAchievement(999)").unwrap();
    assert!(has);
}

#[test]
fn test_multiple_achievements_independent() {
    let env = env();
    env.exec("A_Admin.SetAchievementEarned(100, true)").unwrap();
    env.exec("A_Admin.SetAchievementEarned(200, true)").unwrap();
    let (a, b, c): (bool, bool, bool) = env
        .eval(
            "return A_Admin.HasAchievement(100), \
                    A_Admin.HasAchievement(200), \
                    A_Admin.HasAchievement(300)",
        )
        .unwrap();
    assert!(a);
    assert!(b);
    assert!(!c);
}

#[test]
fn test_achievement_info_returns_id() {
    let env = env();
    let id: i64 = env
        .eval("local id = GetAchievementInfo(42); return id")
        .unwrap();
    assert_eq!(id, 42);
}

// ============================================================================
// Achievement Categories
// ============================================================================

// Wrath uses its own catalog: tests/wrath_achievement_catalog.rs.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_get_category_list_returns_expanded_blizzard_category_set() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        let actual: (i32, i32, i32, i32) = env
            .eval("local ids=GetCategoryList(); return #ids, ids[4], ids[#ids-1], ids[#ids]")
            .unwrap();
        assert_eq!(actual, (28, 15594, 14777, 14778));
        return;
    }
    let (count, fourth, penultimate, last): (i32, i32, i32, i32) = env
        .eval("local ids = GetCategoryList(); return #ids, ids[4], ids[#ids - 1], ids[#ids]")
        .unwrap();
    assert_eq!(
        count,
        if cfg!(feature = "client-retail") {
            14
        } else {
            13
        }
    );
    assert_eq!(fourth, 15522);
    assert_eq!(penultimate, 15246);
    assert_eq!(last, 81);
}

#[test]
fn test_get_category_info_general() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        let actual: (String,i32,i32,String,i32,i32) = env.eval("local a,b,c=GetCategoryInfo(15568); local d,e,f=GetCategoryInfo(15586); return a,b,c,d,e,f").unwrap();
        assert_eq!(
            actual,
            ("Classes".into(), -1, 0, "Tradeskills".into(), -1, 0)
        );
        return;
    }
    let (name, parent, flags): (String, i32, i32) = env
        .eval("local n, p, f = GetCategoryInfo(92); return n, p, f")
        .unwrap();
    assert_eq!(
        name,
        if cfg!(feature = "client-retail") {
            "Characters"
        } else {
            "General"
        }
    );
    assert_eq!(parent, -1);
    assert_eq!(flags, 0);
}

#[test]
fn test_get_category_info_feats_of_strength() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        let names: (String, String) = env
            .eval("return (GetCategoryInfo(15596)), (GetCategoryInfo(15594))")
            .unwrap();
        assert_eq!(names, ("Adventure".into(), "Raids".into()));
        return;
    }
    let name: String = env.eval("local n = GetCategoryInfo(81); return n").unwrap();
    assert_eq!(name, "Feats of Strength");
}

#[test]
fn test_get_category_info_unknown_returns_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("local n = GetCategoryInfo(99999); return n == nil")
        .unwrap();
    assert!(is_nil);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_get_category_num_achievements_returns_three_values() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        env.exec("for _,row in ipairs({{15580,3},{15568,27}}) do local t,c,i=GetCategoryNumAchievements(row[1]); assert(t==row[2] and c==0 and i==row[2]) end").unwrap();
        return;
    }
    let (total, completed, incomplete): (i32, i32, i32) =
        env.eval("return GetCategoryNumAchievements(92)").unwrap();
    let expected = if cfg!(feature = "client-retail") {
        7
    } else {
        6
    };
    assert_eq!(total, expected);
    assert_eq!(completed, 0);
    assert_eq!(incomplete, expected);
}

#[test]
fn test_get_guild_category_list_matches_blizzard_shape() {
    let env = env();
    let (count, first, last): (i32, i32, i32) = env
        .eval("local ids = GetGuildCategoryList(); return #ids, ids[1], ids[#ids]")
        .unwrap();
    assert_eq!(count, 8);
    assert_eq!(first, 15076);
    assert_eq!(last, 15093);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_get_statistics_category_list_includes_root_and_children() {
    let env = env();
    let ids: String = env
        .eval("return table.concat(GetStatisticsCategoryList(), ',')")
        .unwrap();
    if cfg!(feature = "client-retail") {
        // Exact selected 70783 Achievement_Category rows: statistics-scenario.provenance.json.
        assert_eq!(ids, "1,130,128,122,133,21,140");
        let (name, parent): (String, i32) = env
            .eval("local n,p = GetCategoryInfo(130); return n,p")
            .unwrap();
        assert_eq!((name.as_str(), parent), ("Character", 1));
    } else {
        assert_eq!(ids, "130,1,122,124,128");
    }
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_category_info_reports_parent_for_nested_category() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        let actual: (String,i32,i32,String,i32,i32) = env.eval("local a,b,c=GetCategoryInfo(15580); local d,e,f=GetCategoryInfo(15588); return a,b,c,d,e,f").unwrap();
        assert_eq!(
            actual,
            ("Paladin".into(), 15568, 0, "Blacksmithing".into(), 15586, 0)
        );
        return;
    }
    let (name, parent, flags): (String, i32, i32) = env
        .eval("local n, p, f = GetCategoryInfo(202); return n, p, f")
        .unwrap();
    assert_eq!(name, "Exalted Reputations");
    assert_eq!(parent, 201);
    assert_eq!(flags, 0);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_category_num_achievements_counts_nested_children() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        env.exec("for _,row in ipairs({{15568,27},{15594,4}}) do local t,c,i=GetCategoryNumAchievements(row[1]); assert(t==row[2] and c==0 and i==row[2]) end").unwrap();
        return;
    }
    let (total, completed, incomplete): (i32, i32, i32) =
        env.eval("return GetCategoryNumAchievements(201)").unwrap();
    let expected = if cfg!(feature = "client-retail") {
        1
    } else {
        2
    };
    assert_eq!(total, expected);
    assert_eq!(completed, 0);
    assert_eq!(incomplete, expected);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_category_achievement_points_sum_completed_nested_children() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        // This test supplies point metadata, as below. Use actual 70707
        // membership: Raids includes 64030 directly and Tier 1 Gear includes 64120.
        supply_nested_category_achievements(
            &env,
            &[
                (64030, "Conqueror of the Lair"),
                (64120, "Hidden: Well Equipped (Tier 1)"),
            ],
        );
        env.exec(
            "A_Admin.SetAchievementEarned(64030,true); A_Admin.SetAchievementEarned(64120,true)",
        )
        .unwrap();
        let points: (i32,i32,i32,i32) = env.eval("return GetCategoryAchievementPoints(15594,true), GetCategoryAchievementPoints(15594,false), GetCategoryAchievementPoints(15626,false), GetCategoryAchievementPoints(999999,true)").unwrap();
        assert_eq!(points, (20, 10, 10, 0));
        return;
    }
    supply_nested_category_achievements(
        &env,
        &[
            (948, "Ambassador of the Alliance"),
            (1017, "Can I Keep Him?"),
        ],
    );
    env.exec("A_Admin.SetAchievementEarned(948, true)").unwrap();
    env.exec("A_Admin.SetAchievementEarned(1017, true)")
        .unwrap();
    let (parent_total, child_excluded, missing): (i32, i32, i32) = env
        .eval(
            r#"
            return GetCategoryAchievementPoints(201, true),
                   GetCategoryAchievementPoints(201, false),
                   GetCategoryAchievementPoints(999999, true)
            "#,
        )
        .unwrap();

    assert_eq!(
        parent_total,
        if cfg!(feature = "client-retail") {
            10
        } else {
            20
        }
    );
    assert_eq!(child_excluded, 10);
    assert_eq!(missing, 0);
    if cfg!(feature = "client-retail") {
        let pet_battles: (i32, i32) = env.eval("return GetCategoryAchievementPoints(15117, true), GetCategoryAchievementPoints(15117, false)").unwrap();
        assert_eq!(pet_battles, (10, 0));
    }
}

#[cfg(not(feature = "client-wrath"))]
fn supply_nested_category_achievements(env: &WowLuaEnv, rows: &[(i32, &str)]) {
    let mut sim = env.state().borrow_mut();
    for &(id, name) in rows {
        sim.achievements.insert(
            id,
            AchievementInfo {
                achievement_id: id,
                name: name.into(),
                points: 10,
                description: String::new(),
                flags: 0,
                icon: 0,
                reward_text: String::new(),
                is_guild: false,
                is_statistic: false,
                reward_item_id: None,
            },
        );
    }
}

#[test]
fn test_achievement_info_returns_real_name() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        let names: (String,String) = env.eval("return (select(2,GetAchievementInfo(63981))), (select(2,GetAchievementInfo(63982)))").unwrap();
        assert_eq!(
            names,
            ("Novice Paladin".into(), "Experienced Paladin".into())
        );
        return;
    }
    let name: String = env
        .eval("local _, name = GetAchievementInfo(6); return name")
        .unwrap();
    assert_eq!(name, "Level 10");
}

#[test]
fn test_incomplete_achievement_returns_nil_completion_date_fields() {
    let env = env();
    let (month_is_empty, day_is_empty, year_is_empty): (bool, bool, bool) = env
        .eval(
            r#"
            local _, _, _, _, month, day, year = GetAchievementInfo(6)
            return month == nil or month == 0, day == nil or day == 0, year == nil or year == 0
            "#,
        )
        .unwrap();
    assert!(month_is_empty);
    assert!(day_is_empty);
    assert!(year_is_empty);
}

#[test]
fn test_general_summary_seed_has_display_data_for_default_ids() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        env.exec("for _,id in ipairs({63981,63982,63983}) do local _, name = GetAchievementInfo(id); assert(type(name)=='string' and name~='') end").unwrap();
        return;
    }
    let seeded_names_present: bool = env
        .eval(
            r#"
            local ids = {6, 7, 8, 9, 10, 11}
            local seededCount = 0
            for _, id in ipairs(ids) do
                local _, name = GetAchievementInfo(id)
                if type(name) == "string" and name ~= "" then
                    seededCount = seededCount + 1
                end
            end
            return seededCount > 0
            "#,
        )
        .unwrap();
    assert!(seeded_names_present);
}

#[test]
fn test_achievement_info_explore_elwynn() {
    let env = env();
    let (name, points): (String, i32) = env
        .eval("local _, name, pts = GetAchievementInfo(776); return name, pts")
        .unwrap();
    assert_eq!(name, "Explore Elwynn Forest");
    if cfg!(feature = "client-wowforever") {
        let westfall: (String, i32) = env
            .eval("local _,name,points=GetAchievementInfo(802); return name,points")
            .unwrap();
        assert_eq!(westfall, ("Explore Westfall".into(), 0));
    }
    assert_eq!(
        points,
        if cfg!(feature = "client-wowforever") {
            0
        } else {
            10
        }
    );
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_achievement_info_full_signature() {
    let env = env();
    env.exec("A_Admin.SetAchievementEarned(776, true)").unwrap();
    let (
        id,
        name,
        points,
        completed,
        month,
        day,
        year,
        desc,
        flags,
        icon,
        reward,
        is_guild,
        was_earned,
    ): (
        i32,
        String,
        i32,
        bool,
        i32,
        i32,
        i32,
        String,
        i32,
        i32,
        String,
        bool,
        bool,
    ) = env
        .eval(
            r#"
            local id, name, pts, comp, m, d, y, desc, fl, ic, rw, ig, we = GetAchievementInfo(776)
            return id, name, pts, comp, m, d, y, desc, fl, ic, rw, ig, we
            "#,
        )
        .unwrap();
    assert_eq!(id, 776);
    assert_eq!(name, "Explore Elwynn Forest");
    assert_eq!(
        points,
        if cfg!(feature = "client-wowforever") {
            0
        } else {
            10
        }
    );
    assert!(completed);
    assert_eq!(month, 4);
    assert_eq!(day, 14);
    assert_eq!(year, 2026);
    assert_eq!(
        desc,
        "Explore Elwynn Forest, revealing the covered areas of the world map."
    );
    assert_eq!(flags, 0);
    assert_eq!(
        icon,
        if cfg!(feature = "client-wowforever") {
            236761
        } else {
            236809
        }
    );
    assert_eq!(reward, "");
    assert!(!is_guild);
    assert!(was_earned);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_category_num_updates_with_earned() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        env.exec(
            "A_Admin.SetAchievementEarned(63981,true); A_Admin.SetAchievementEarned(63982,true)",
        )
        .unwrap();
        let actual: (i32, i32, i32) = env
            .eval("return GetCategoryNumAchievements(15580)")
            .unwrap();
        assert_eq!(actual, (3, 2, 1));
        return;
    }
    env.exec("A_Admin.SetAchievementEarned(6, true)").unwrap();
    let (total, completed, incomplete): (i32, i32, i32) =
        env.eval("return GetCategoryNumAchievements(92)").unwrap();
    let expected = if cfg!(feature = "client-retail") {
        7
    } else {
        6
    };
    assert_eq!(total, expected);
    assert_eq!(completed, 1);
    assert_eq!(incomplete, expected - 1);
}

#[test]
fn test_has_completed_any_achievement_is_available_for_ui_gating() {
    let env = env();
    // Retail and Forever read the earned-achievement model (10216db198).
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    {
        let before: bool = env.eval("return HasCompletedAnyAchievement()").unwrap();
        assert!(!before, "no earned achievement must report false");
    }
    env.exec("A_Admin.SetAchievementEarned(6, true)").unwrap();
    let completed_any: bool = env.eval("return HasCompletedAnyAchievement()").unwrap();
    assert!(completed_any);
}

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn test_can_show_achievement_ui_is_enabled() {
    let env = env();
    let can_show: bool = env.eval("return CanShowAchievementUI()").unwrap();
    assert!(can_show);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_get_achievement_category_returns_seeded_category() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        let actual:(i32,i32,i32)=env.eval("return GetAchievementCategory(63981), GetAchievementCategory(776), GetAchievementCategory(64021)").unwrap();
        assert_eq!(actual, (15580, 14777, 15597));
        return;
    }
    let (general, exploration, pvp): (i32, i32, i32) = env
        .eval(
            r#"
            return GetAchievementCategory(6),
                   GetAchievementCategory(776),
                   GetAchievementCategory(558)
            "#,
        )
        .unwrap();
    assert_eq!(general, 92);
    assert_eq!(exploration, 97);
    assert_eq!(pvp, 95);
}

#[test]
fn test_previous_and_next_achievement_follow_category_order() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        // No 70707 achievement in this catalog has Supercedes > 0.
        env.exec("for _,id in ipairs({63981,63982}) do assert(GetPreviousAchievement(id)==nil); local nextID,complete=GetNextAchievement(id); assert(nextID==nil and complete==false) end").unwrap();
        return;
    }
    let (prev, next_id, next_complete): (i32, i32, bool) = env
        .eval(
            r#"
            local prev = GetPreviousAchievement(7)
            local next_id, completed = GetNextAchievement(7)
            return prev, next_id, completed
            "#,
        )
        .unwrap();
    assert_eq!(prev, 6);
    assert_eq!(next_id, 8);
    assert!(!next_complete);
}

#[test]
fn test_previous_and_next_achievement_handle_category_edges_and_completion() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        env.exec("A_Admin.SetAchievementEarned(63982,true); for _,id in ipairs({63981,63982}) do assert(GetPreviousAchievement(id)==nil); local nextID,complete=GetNextAchievement(id); assert(nextID==nil and complete==false) end").unwrap();
        return;
    }
    env.exec("A_Admin.SetAchievementEarned(8, true)").unwrap();
    if cfg!(feature = "client-wrath") {
        env.exec("LAST_LEVEL_ACHIEVEMENT = 13").unwrap();
    }
    let (prev_is_nil, next_id, next_complete, last_next_is_nil): (bool, i32, bool, bool) = env
        .eval(
            r#"
            local prev = GetPreviousAchievement(6)
            local next_id, completed = GetNextAchievement(7)
            local last = LAST_LEVEL_ACHIEVEMENT or C_AchievementInfo.IsValidAchievement(545) and 545 or 11
            local last_next = GetNextAchievement(last)
            return prev == nil, next_id, completed, last_next == nil
            "#,
        )
        .unwrap();
    assert!(prev_is_nil);
    assert_eq!(next_id, 8);
    assert!(next_complete);
    assert!(last_next_is_nil);
}

#[test]
fn test_latest_completed_achievements_returns_varargs_ids() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        env.exec("A_Admin.SetAchievementEarned(802,true); A_Admin.SetAchievementEarned(776,true)")
            .unwrap();
        let actual:(i32,i32,i32)=env.eval("local a,b=GetLatestCompletedAchievements(false); return select('#',GetLatestCompletedAchievements(false)),a,b").unwrap();
        assert_eq!(actual, (2, 776, 802));
        return;
    }
    env.exec(
        r#"
        A_Admin.SetAchievementEarned(776, true)
        A_Admin.SetAchievementEarned(6, true)
        "#,
    )
    .unwrap();
    let (count, first, second): (i32, i32, i32) = env
        .eval(
            r##"
            local first, second = GetLatestCompletedAchievements(false)
            return select("#", GetLatestCompletedAchievements(false)), first, second
            "##,
        )
        .unwrap();
    assert_eq!(count, 2);
    assert_eq!(first, 6);
    assert_eq!(second, 776);
}

// ============================================================================
// GetAchievementCriteriaInfo
// ============================================================================

#[test]
fn test_achievement_num_criteria() {
    let env = env();
    let count: i32 = env.eval("return GetAchievementNumCriteria(948)").unwrap();
    assert_eq!(count, 5); // Ambassador: 5 factions
}

#[test]
fn test_achievement_num_criteria_returns_zero_for_seeded_rows_without_criteria() {
    let env = env();
    let count: i32 = env.eval("return GetAchievementNumCriteria(6)").unwrap();
    assert_eq!(count, 0);
}

#[test]
fn test_achievement_criteria_info_returns_name() {
    let env = env();
    let name: String = env
        .eval("return GetAchievementCriteriaInfo(948, 1)")
        .unwrap();
    assert_eq!(name, "Exalted with Stormwind");
}

#[test]
fn test_achievement_criteria_info_matches_blizzard_multiret_shape() {
    let env = env();
    let (
        name,
        criteria_type,
        completed,
        quantity,
        required_quantity,
        char_name,
        criteria_flags,
        asset_id,
        quantity_string,
        criteria_id,
        eligible,
        duration,
        elapsed,
    ): (
        String,
        i32,
        bool,
        i32,
        i32,
        String,
        i32,
        i32,
        String,
        i32,
        bool,
        i32,
        i32,
    ) = env
        .eval(
            r#"
            local name, criteriaType, completed, quantity, reqQuantity, charName, criteriaFlags, assetID, quantityString, criteriaID, eligible, duration, elapsed =
                GetAchievementCriteriaInfo(948, 1)
            return name, criteriaType, completed, quantity, reqQuantity, charName, criteriaFlags, assetID, quantityString, criteriaID, eligible, duration, elapsed
            "#,
        )
        .unwrap();
    assert_eq!(name, "Exalted with Stormwind");
    assert_eq!(criteria_type, 0);
    assert!(!completed);
    assert_eq!(quantity, 0);
    assert_eq!(required_quantity, 1);
    assert_eq!(char_name, "");
    assert_eq!(criteria_flags, 0);
    assert_eq!(asset_id, 0);
    assert_eq!(quantity_string, "0/1");
    assert_eq!(criteria_id, 5331);
    assert!(eligible);
    assert_eq!(duration, 0);
    assert_eq!(elapsed, 0);
}

#[test]
fn test_achievement_criteria_info_defaults_progress_to_zero_before_earning() {
    let env = env();
    let (name, completed, qty, req): (String, bool, i32, i32) = env
        .eval(
            r#"
            local n, _, c, q, r = GetAchievementCriteriaInfo(948, 2)
            return n, c, q, r
            "#,
        )
        .unwrap();
    assert_eq!(name, "Exalted with Ironforge");
    assert!(!completed);
    assert_eq!(qty, 0);
    assert_eq!(req, 1);
}

#[test]
fn test_achievement_criteria_completed_tracks_earned() {
    let env = env();
    env.exec("A_Admin.SetAchievementEarned(513, true)").unwrap();
    let (name, completed, qty, req): (String, bool, i32, i32) = env
        .eval(
            r#"
            local n, _, c, q, r = GetAchievementCriteriaInfo(513, 1)
            return n, c, q, r
            "#,
        )
        .unwrap();
    assert_eq!(name, "Honorable kills");
    assert!(completed);
    assert_eq!(qty, 100);
    assert_eq!(req, 100);
}

#[test]
fn test_achievement_criteria_nil_for_invalid_index() {
    let env = env();
    let is_nil: bool = env
        .eval("return GetAchievementCriteriaInfo(6, 99) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_achievement_criteria_nil_for_unknown_achievement() {
    let env = env();
    let is_nil: bool = env
        .eval("return GetAchievementCriteriaInfo(999999, 1) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_achievement_criteria_by_id_matches_index_tuple_not_index_position() {
    let env = env();
    let (stormwind_id, ironforge_id, tuples_equal): (i32, i32, bool) = env
        .eval(
            r#"
            local function same_tuple(achievementID, index, criteriaID)
                local indexed = { GetAchievementCriteriaInfo(achievementID, index) }
                local byID = { GetAchievementCriteriaInfoByID(achievementID, criteriaID) }
                for i = 1, 13 do
                    if indexed[i] ~= byID[i] then return false end
                end
                return true
            end
            local _, _, _, _, _, _, _, _, _, stormwindID = GetAchievementCriteriaInfo(948, 1)
            local _, _, _, _, _, _, _, _, _, ironforgeID = GetAchievementCriteriaInfo(948, 2)
            return stormwindID, ironforgeID,
                same_tuple(948, 1, 5331) and same_tuple(948, 2, 5330)
            "#,
        )
        .unwrap();
    assert_eq!(stormwind_id, 5331);
    assert_eq!(ironforge_id, 5330);
    assert!(tuples_equal);
}

#[test]
fn test_achievement_criteria_by_id_tracks_completion_of_same_criterion() {
    let env = env();
    env.exec("A_Admin.SetAchievementEarned(513, true)").unwrap();
    let (name, completed, quantity, required, criteria_id): (String, bool, i32, i32, i32) = env
        .eval(
            r#"
            local name, _, completed, quantity, required, _, _, _, _, criteriaID =
                GetAchievementCriteriaInfoByID(513, 13253)
            return name, completed, quantity, required, criteriaID
            "#,
        )
        .unwrap();
    assert_eq!(name, "Honorable kills");
    assert!(completed);
    assert_eq!((quantity, required, criteria_id), (100, 100, 13253));
}

#[test]
fn test_achievement_criteria_by_id_returns_nil_for_missing_id_or_achievement() {
    let env = env();
    let (index_not_id, foreign_id, unknown_id, unknown_achievement, no_criteria): (
        bool,
        bool,
        bool,
        bool,
        bool,
    ) = env
        .eval(
            r#"
            return GetAchievementCriteriaInfoByID(948, 1) == nil,
                GetAchievementCriteriaInfoByID(513, 5331) == nil,
                GetAchievementCriteriaInfoByID(948, 999999) == nil,
                GetAchievementCriteriaInfoByID(999999, 5331) == nil,
                GetAchievementCriteriaInfoByID(6, 5331) == nil
            "#,
        )
        .unwrap();
    assert!(index_not_id && foreign_id && unknown_id && unknown_achievement && no_criteria);
}

// ============================================================================
// A_Admin.EarnAchievement
// ============================================================================

/// The documented payload is `achievementID, alreadyEarned`; the Wrath UI reads only the ID.
const FIRST_EARN_EVENT: &str = if cfg!(feature = "client-wrath") {
    "ACHIEVEMENT_EARNED|6"
} else {
    "ACHIEVEMENT_EARNED|6|false"
};

#[test]
fn test_earn_achievement_sets_earned_and_fires_event() {
    let env = env();
    event_log::install(&env);
    let completed: bool = env
        .eval(
            r#"
            A_Admin.EarnAchievement(6)
            local _, _, _, c = GetAchievementInfo(6)
            return c
            "#,
        )
        .unwrap();
    assert!(completed);
    assert_eq!(event_log::take(&env), [FIRST_EARN_EVENT]);
}

#[test]
fn test_earn_achievement_does_not_fire_duplicate_event() {
    let env = env();
    event_log::install(&env);
    env.exec(
        r#"
        A_Admin.EarnAchievement(6)
        A_Admin.EarnAchievement(6)
        "#,
    )
    .unwrap();

    env.process_timers().unwrap();
    assert_eq!(event_log::take(&env), [FIRST_EARN_EVENT]);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn repeated_achievement_input_reports_already_earned() {
    let env = env();
    event_log::install(&env);
    env.exec(
        r#"
        A_Admin.SetAchievementEarned(6, true)
        A_Admin.SetAchievementEarned(6, true)
        A_Admin.SetAchievementEarned(6, false)
        "#,
    )
    .unwrap();
    assert_eq!(
        event_log::take(&env),
        ["ACHIEVEMENT_EARNED|6|false", "ACHIEVEMENT_EARNED|6|true"]
    );
}
