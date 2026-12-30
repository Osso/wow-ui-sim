//! The recruiter, the troop classes, the follower spells and the talent research.
//! Contracts: `docs/specs/garrison-state.md`, `docs/specs/garrison-talent-reads.md`.
#![cfg(feature = "retail-12-1-5")]

use wow_ui_sim::lua_api::WowLuaEnv;

/// `seen` collects the events with their arguments.
const PRELUDE: &str = r##"
    G, seen = C_Garrison, {}
    local listener = CreateFrame("Frame")
    for _, event in ipairs({"GARRISON_RECRUITMENT_NPC_OPENED", "GARRISON_RECRUITMENT_NPC_CLOSED",
        "GARRISON_RECRUITMENT_FOLLOWERS_GENERATED", "GARRISON_RECRUIT_FOLLOWER_RESULT",
        "GARRISON_FOLLOWER_ADDED", "GARRISON_FOLLOWER_CATEGORIES_UPDATED",
        "GARRISON_TALENT_RESEARCH_STARTED"}) do
        listener:RegisterEvent(event)
    end
    listener:SetScript("OnEvent", function(_, event, ...)
        local parts = {event}
        for i = 1, select("#", ...) do parts[i + 1] = tostring((select(i, ...))) end
        seen[#seen + 1] = table.concat(parts, " ")
    end)
    function take_seen()
        local text = table.concat(seen, "\n")
        seen = {}
        return text
    end
    function count(...) return select("#", ...) end
    A_Admin.SetManualClock(100)
"##;

/// A Horde player.
fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().player.race_index = 1;
    env.exec(PRELUDE).unwrap();
    env
}

#[test]
fn the_recruiter_offers_followers_for_the_wanted_mechanic() {
    env()
        .exec(
            r#"
        assert(not G.CanGenerateRecruits() and #G.GetAvailableRecruits() == 0)
        A_Admin.OpenGarrisonRecruiter()
        assert(take_seen() == "GARRISON_RECRUITMENT_NPC_OPENED 1")
        assert(G.CanGenerateRecruits() and G.CanSetRecruitmentPreference())
        assert(count(G.GetRecruitmentPreferences()) == 0)

        G.GenerateRecruits(9, 0)
        assert(take_seen() == "" and not G.CanGenerateRecruits())
        A_Admin.AdvanceTime(0.1)
        assert(take_seen() == "GARRISON_RECRUITMENT_FOLLOWERS_GENERATED")
        local recruits = G.GetAvailableRecruits()
        assert(#recruits == 3 and recruits[1].name == "Vella A'nar" and recruits[1].followerID == 90)
        assert(recruits[2].followerID == 95 and recruits[3].followerID == 100)
        local names = {}
        for index = 1, 3 do
            for _, ability in ipairs(G.GetRecruitAbilities(index)) do names[#names + 1] = ability.id end
        end
        assert(table.concat(names, " ") == "172 4 104 7 134 8", table.concat(names, " "))
        assert(count(G.GetRecruitAbilities(4)) == 0)
        assert(not pcall(G.GetRecruitAbilities, 5) and not pcall(G.RecruitFollower, 4))

        G.RecruitFollower(2)
        local added, result = strsplit("\n", take_seen())
        assert(added:find("^GARRISON_FOLLOWER_ADDED 0x0000000000000001 Kablouie One%-Eye"), added)
        assert(result == "GARRISON_RECRUIT_FOLLOWER_RESULT" and #G.GetAvailableRecruits() == 0)
        local follower = G.GetFollowers(1)[1]
        assert(follower.garrFollowerID == 95 and #G.GetFollowerAbilities(follower.followerID) == 2)

        G.CloseRecruitmentNPC()
        assert(take_seen() == "GARRISON_RECRUITMENT_NPC_CLOSED")
    "#,
        )
        .unwrap();
}

#[test]
fn the_recruiter_lists_and_keeps_the_preferences() {
    env()
        .exec(
            r#"
        local list = {"old", old = true}
        assert(G.GetRecruiterAbilityList(false, list) == list and list.old == nil)
        local ids = {}
        for index, entry in ipairs(list) do ids[index] = entry.id end
        assert(table.concat(ids, " ") == "1 2 3 4 6 7 8 9 10", table.concat(ids, " "))
        assert(list[8].name == "Deadly Minions" and list[8].category == nil)
        local traits = G.GetRecruiterAbilityList(true)
        assert(traits[1].name == "Orcslayer" and traits[1].category == "Slayer")
        -- No follower gets the trait Mentor by chance.
        for _, entry in ipairs(traits) do assert(entry.name ~= "Mentor") end
        assert(G.GetRecruiterAbilityCategories()[1] == "Slayer")
        assert(not pcall(G.GetRecruiterAbilityList) and not pcall(G.SetRecruitmentPreferences, 1))

        A_Admin.OpenGarrisonRecruiter([[{"canSetPreference":true,"preference":{"traitID":4},
            "recruits":[{"garrFollowerID":90,"abilityIDs":[172]}]}]])
        assert(G.CanSetRecruitmentPreference() and not G.CanGenerateRecruits())
        assert(G.GetAvailableRecruits()[1].followerID == 90)
        local is_mechanic, name, _, _, id = G.GetRecruitmentPreferences()
        assert(is_mechanic == false and name == "Orcslayer" and id == 4)
        G.SetRecruitmentPreferences(9, 0)
        is_mechanic, name, _, _, id = G.GetRecruitmentPreferences()
        assert(is_mechanic and name == "Deadly Minions" and id == 9)
    "#,
        )
        .unwrap();
}

/// Class 65 of the followers 475 and 623 has a limit of 4.
#[test]
fn troop_classes_have_a_limit_and_a_count() {
    env()
        .exec(
            r#"
        assert(count(G.GetClassSpecCategoryInfo(99)) == 0 and #G.GetClassSpecCategoryInfo(4) == 0)
        A_Admin.AddGarrisonFollower(475)
        A_Admin.AddGarrisonFollower(623)
        take_seen()
        local list = G.GetClassSpecCategoryInfo(4)
        assert(#list == 1 and list[1].classSpec == 65 and list[1].limit == 4 and list[1].count == 2)
        assert(list[1].name == "Student of The Crane")
        G.RequestClassSpecCategoryInfo(99)
        assert(take_seen() == "")
        G.RequestClassSpecCategoryInfo(4)
        assert(take_seen() == "GARRISON_FOLLOWER_CATEGORIES_UPDATED")
    "#,
        )
        .unwrap();
}

/// Mission 912 names follower 639, mission 3 names none.
#[test]
fn an_error_message_names_the_only_required_follower() {
    env()
        .exec(
            r#"
        local only, id = G.ShowFollowerNameInErrorMessage(912)
        assert(only and id == 639)
        only, id = G.ShowFollowerNameInErrorMessage(3)
        assert(only == false and id == 0)
        assert(count(G.GetShipDeathAnimInfo()) == 6)
    "#,
        )
        .unwrap();
}

#[test]
fn no_waiting_spell_takes_a_follower() {
    env()
        .exec(
            r#"
        local id = A_Admin.AddGarrisonFollower(34)
        local absent = "0x00000000000000ff"
        assert(G.TargetSpellHasFollowerItemLevelUpgrade() == false)
        assert(G.TargetSpellHasFollowerTemporaryAbility() == false)
        assert(count(G.TargetSpellHasFollowerReroll()) == 3)
        assert(G.CanSpellTargetFollowerIDWithAddAbility(absent) == false)
        assert(G.CastSpellOnFollower(id) == false and count(G.CastSpellOnFollower(absent)) == 0)
        assert(G.CastSpellOnFollowerAbility(id, 104) == false)
        assert(not pcall(G.CastSpellOnFollower, "Olin"))
        assert(not pcall(G.CastSpellOnFollowerAbility, absent, "x"))
        assert(count(G.CastItemSpellOnFollowerAbility(absent, "x")) == 0)
        assert(count(G.CastItemSpellOnFollowerAbility(id, 104)) == 0)
    "#,
        )
        .unwrap();
}

/// Talent 1056 of tree 308 takes an hour, 1000 of currency 1813 and 1 of currency 1810.
#[test]
fn research_needs_the_open_npc_and_the_price_and_gives_a_rank() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        let mut anima = sim.currency_info[&1813].clone();
        anima.quantity = 1500;
        sim.currency_info.insert(1813, anima.clone());
        anima.quantity = 1;
        sim.currency_info.insert(1810, anima);
    }
    env.exec("G.ResearchTalent(1056, 1) assert(take_seen() == '')")
        .unwrap();
    env.state()
        .borrow_mut()
        .active_player_interactions
        .insert(35);
    env.exec(
        r#"
        G.ResearchTalent(1056, 2)
        assert(take_seen() == "")
        G.ResearchTalent(1056, 1)
        assert(take_seen() == "GARRISON_TALENT_RESEARCH_STARTED 111 308 1056")
        local talent = G.GetTalentInfo(1056)
        assert(talent.isBeingResearched and talent.timeRemaining == 3600 and talent.talentRank == 0)
        G.ResearchTalent(1056, 1)
        assert(take_seen() == "")
        A_Admin.AdvanceTime(3600)
        talent = G.GetTalentInfo(1056)
        assert(not talent.isBeingResearched and talent.talentRank == 1)
    "#,
    )
    .unwrap();
    assert_eq!(env.state().borrow().currency_info[&1813].quantity, 500);
}
