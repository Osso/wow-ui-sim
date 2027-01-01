pub(crate) use sim_quests::lua_api::globals::real::tracked_achievements::register_all;
#[cfg(all(test, feature = "client-mists"))]
mod tests {
    #[test]
    fn mists_tracking_sends_the_list_event_with_the_direction() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        env.exec(
            r##"
            local events = {}
            local observer = CreateFrame("Frame")
            observer:RegisterEvent("TRACKED_ACHIEVEMENT_LIST_CHANGED")
            observer:RegisterEvent("TRACKED_ACHIEVEMENT_UPDATE")
            observer:SetScript("OnEvent", function(_, event, id, added)
                table.insert(events, event .. ":" .. id .. ":" .. tostring(added))
            end)
            assert(select("#", GetTrackedAchievements()) == 0)
            AddTrackedAchievement(6)
            assert(IsTrackedAchievement(6) and GetTrackedAchievements() == 6)
            RemoveTrackedAchievement(6)
            assert(GetNumTrackedAchievements() == 0)
            assert(table.concat(events, ",") ==
                "TRACKED_ACHIEVEMENT_LIST_CHANGED:6:true,TRACKED_ACHIEVEMENT_LIST_CHANGED:6:false")
            "##,
        )
        .expect("the Mists list event carries the achievement and the direction");
    }
}
