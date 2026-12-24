//! The original Wrath achievement panel shows the achievements and texts of its client.
#![cfg(feature = "client-wrath")]

use crate::common;

fn scenario_env() -> wow_ui_sim::lua_api::WowLuaEnv {
    let env = common::panel_fixtures::setup_env();
    env.state().borrow_mut().populate_shipped_scenario();
    env
}

#[test]
fn summary_and_category_list_show_wrath_text() {
    scenario_env()
        .exec(
            r#"
            ToggleAchievementFrame()
            assert(AchievementFrameHeaderTitle:GetText() == "Achievement Points", "client string")
            local names = {}
            for _, id in ipairs(GetCategoryList()) do
                local name, parent = GetCategoryInfo(id)
                if parent == -1 then names[#names + 1] = name end
            end
            assert(table.concat(names, ";") == "General;Quests;Exploration;Player vs. Player;"
                .. "Dungeons & Raids;Professions;Reputation;World Events;Feats of Strength",
                table.concat(names, ";"))
            assert(AchievementFrameSummaryAchievement1Label:GetText() == "Professional Journeyman")
            assert(select('#', GetLatestCompletedAchievements()) == 3)
            "#,
        )
        .expect("achievement summary");
}

#[test]
fn category_shows_own_achievements_with_completed_first() {
    scenario_env()
        .exec(
            r#"
            ToggleAchievementFrame()
            local total, completed = GetCategoryNumAchievements(92)
            assert(total == 54 and completed == 1, total .. "," .. completed)
            AchievementFrame_SelectAchievement(6)
            assert(AchievementFrameAchievementsContainerButton1Label:GetText() == "Level 10")
            assert(GetAchievementInfo(92, 1) == 6)
            assert(GetPreviousAchievement(12) == 11 and GetNextAchievement(12) == 13)
            assert(GetAchievementCategory(776) == 14777)

            local seen = {}
            for index = 1, GetCategoryNumAchievements(95) do seen[GetAchievementInfo(95, index)] = true end
            assert(seen[614] and not seen[619], "only the player's faction")
            "#,
        )
        .expect("achievement category");
}

#[test]
fn statistics_tab_lists_names_without_values() {
    scenario_env()
        .exec(
            r#"
            ToggleAchievementFrame(true)
            local first
            for _, id in ipairs(GetStatisticsCategoryList()) do
                local name, parent = GetCategoryInfo(id)
                if parent == -1 then first = first or name end
            end
            assert(first == "Character", first)
            AchievementFrameCategories_SelectButton(AchievementFrameCategoriesContainerButton2)
            assert(AchievementFrameStatsContainerButton2:GetText() ~= "", "statistic name")
            assert(AchievementFrameStatsContainerButton2Value:GetText() == "--", "no value")
            "#,
        )
        .expect("statistics");
}
