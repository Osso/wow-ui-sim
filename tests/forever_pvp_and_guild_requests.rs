//! The PvP, guild and settings globals that Forever shares with Retail
//! (specs: docs/specs/pvp-talent-state.md, docs/specs/api-gaps-90.md).
#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::GuildRecipeMember;

fn check(lua: &str) {
    WowLuaEnv::new().unwrap().exec(lua).unwrap();
}

#[test]
fn a_pvp_talent_moves_to_the_slot_that_learns_it() {
    check(
        r#"
        local updates = 0
        A_Admin.SetPvpTalentUiAvailability(true, "")
        for id = 11, 12 do
            A_Admin.SetPvpTalentInfo(id, "Talent " .. id, 1, false, true, 100 + id, true, false, false, false, nil)
        end
        A_Admin.SetPvpTalentInfo(13, "Locked", 1, false, true, 113, false, false, false, false, nil)
        for slot = 1, 3 do A_Admin.SetPvpTalentSlotInfo(slot, true, 20, { 11, 12, 13 }) end
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("PLAYER_PVP_TALENT_UPDATE")
        frame:SetScript("OnEvent", function() updates = updates + 1 end)
        local function selected(slot)
            return C_SpecializationInfo.GetPvpTalentSlotInfo(slot).selectedTalentID
        end
        assert(LearnPvpTalent(11, 3) == true and updates == 1)
        assert(selected(1) == nil and selected(3) == 11)
        assert(LearnPvpTalent(12, 1) == true and LearnPvpTalent(11, 1) == true)
        assert(selected(1) == 11 and selected(3) == nil)
        assert(#C_SpecializationInfo.GetAllSelectedPvpTalentIDs() == 1)
        assert(select(4, GetPvpTalentInfoByID(11)) == true and select(4, GetPvpTalentInfoByID(12)) == false)
        assert(LearnPvpTalent(13, 2) == false and LearnPvpTalent(11, 4) == false and updates == 3)
        "#,
    );
}

#[test]
fn the_rated_specialization_statistics_are_the_supplied_ones() {
    check(
        r#"
        assert(C_PvP.GetPersonalRatedSoloShuffleSpecStats() == nil)
        A_Admin.SetRatedPvpSpecStats(65, 4, 70, 9, 66, 5, 70, 8)
        local shuffle = C_PvP.GetPersonalRatedSoloShuffleSpecStats()
        assert(shuffle.weeklyMostPlayedSpecID == 65 and shuffle.seasonMostPlayedSpecID == 70)
        assert(C_PvP.GetPersonalRatedBGBlitzSpecStats().weeklyMostPlayedSpecID == 66)
        "#,
    );
}

#[test]
fn the_guild_recipe_reply_names_its_members() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let smith = GuildRecipeMember {
            display_name: "Smith".into(),
            full_name: "Smith-Realm".into(),
            class_file_name: "WARRIOR".into(),
            online: true,
        };
        sim.world
            .guild_recipe_members
            .insert((164, 2660), vec![smith]);
        let answers = &mut sim.world.guild_recipe_query_results;
        answers.insert((164, 2660, None), 2660);
    }
    env.exec(
        r#"
        REPLIES = 0
        local list = CreateFrame("Frame")
        list:RegisterEvent("GUILD_RECIPE_KNOWN_BY_MEMBERS")
        list:SetScript("OnEvent", function() REPLIES = REPLIES + 1 end)
        assert(C_GuildInfo.QueryGuildMembersForRecipe(164, 2660) == 2660)
        assert(REPLIES == 0, "the reply comes after the call")
        local skill, recipe, count = GetGuildRecipeInfoPostQuery()
        assert(skill == 164 and recipe == 2660 and count == 1)
        local name, fullName, class, online = GetGuildRecipeMember(1)
        assert(name == "Smith" and fullName == "Smith-Realm" and class == "WARRIOR" and online == true)
        assert(GetGuildRecipeMember(2) == nil)
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec("assert(REPLIES == 1, REPLIES)").unwrap();
}

#[test]
fn the_graphics_setting_is_normal_or_raid() {
    check(
        r#"
        assert(GetCurrentGraphicsSetting() == 0)
        SetCurrentGraphicsSetting(1)
        assert(GetCurrentGraphicsSetting() == 1 and not pcall(SetCurrentGraphicsSetting, 2))
        assert(GetGraphicsAPIs() == "Auto")
        "#,
    );
}

#[test]
fn a_player_without_essence_has_no_partial_power() {
    check("assert(UnitPartialPower('player', 19) == 0 and UnitPartialPower('player') == 0)");
}
