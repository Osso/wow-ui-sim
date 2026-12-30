//! The stock watch frame marks the line of an achievement that the character cannot earn
//! (`Wrath/WatchFrame.lua:845`). The TOC selects that file on Mists only.
//! See `docs/specs/achievement-eligibility.md`.
#![cfg(classic_client_api)]

use wow_ui_sim::lua_api::WowLuaEnv;
#[cfg(feature = "client-mists")]
use {crate::classic_bags_bank::classic_env, crate::common::panel_fixtures::recorded_lua_errors};

/// "Level 10": an achievement without criteria, so the watch frame shows its description.
#[cfg(feature = "client-mists")]
const LEVEL_10: i32 = 6;

/// Below expansion level 2 the client answers before it reads the argument.
#[test]
fn the_expansion_level_decides_whether_there_is_a_result() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local usage = "Usage: IsAchievementEligible(achievementID)"
        if GetClassicExpansionLevel() < 2 then
            assert(select("#", IsAchievementEligible(6)) == 0)
            assert(select("#", IsAchievementEligible()) == 0)
        else
            assert(IsAchievementEligible(6) == true and IsAchievementEligible("99001.5") == true)
            local ok, message = pcall(IsAchievementEligible)
            assert(not ok and message:find(usage, 1, true), message)
        end
        "##,
    )
    .unwrap();
}

#[cfg(feature = "client-mists")]
#[test]
fn the_watch_frame_dims_an_achievement_that_is_not_eligible() {
    let env = classic_env();
    env.exec(
        r#"
        A_Admin.SetAchievementEarned(6, false)
        assert(GetAchievementNumCriteria(6) == 0)
        function DescriptionLine()
            WatchFrame_Update()
            local description = select(8, GetAchievementInfo(6))
            for line in WatchFrame.linePool:EnumerateActive() do
                if line.text:GetText() == description then return line.text end
            end
            error("no line with the description")
        end
        AddTrackedAchievement(6)
        assert(IsAchievementEligible(6) == true and DescriptionLine().eligible == true)
        "#,
    )
    .unwrap();
    {
        // A group without a tree is not eligible.
        let mut state = env.state().borrow_mut();
        let inputs = &mut state.achievement_eligibility;
        inputs.achievement_tree_ids.insert(LEVEL_10, LEVEL_10);
        inputs.groups.insert(LEVEL_10, None);
    }
    env.exec(
        r#"
        local text = DescriptionLine()
        assert(IsAchievementEligible(6) == false and text.eligible == false)
        local red, green = text:GetTextColor()
        assert(red > green, "the line has the dim red color")
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}
