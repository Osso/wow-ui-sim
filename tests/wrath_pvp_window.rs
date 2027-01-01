//! The stock PvP window of Wrath (`FrameXML/PVPFrame.lua`) shows the stored numbers.
#![cfg(feature = "client-wrath")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn started_game() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    env
}

#[test]
fn the_window_shows_kills_and_honor_of_today_yesterday_and_lifetime() {
    let env = started_game();
    env.exec(
        r#"
        A_Admin.SetPVPLifetimeStats(912, 0, 5)
        A_Admin.SetPVPRecentStats(17, 340, 23, 460)
        PVPHonor_Update()
        local function shown(name) return _G[name]:GetText() end
        assert(shown("PVPHonorTodayKills") == "17", shown("PVPHonorTodayKills"))
        assert(shown("PVPHonorTodayHonor") == "340", shown("PVPHonorTodayHonor"))
        assert(shown("PVPHonorYesterdayKills") == "23", shown("PVPHonorYesterdayKills"))
        assert(shown("PVPHonorYesterdayHonor") == "460", shown("PVPHonorYesterdayHonor"))
        assert(shown("PVPHonorLifetimeKills") == "912", shown("PVPHonorLifetimeKills"))
        "#,
    )
    .expect("stored PvP numbers");
}

#[test]
fn the_window_shows_the_points_of_the_currency_list() {
    let env = started_game();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        PVPHonor_Update()
        assert(PVPFrameHonorPoints:GetText() == "1840", PVPFrameHonorPoints:GetText())
        assert(PVPFrameArenaPoints:GetText() == "250", PVPFrameArenaPoints:GetText())
        "#,
    )
    .expect("points of the currency list");
}

#[test]
fn the_minimap_caption_has_the_color_of_the_territory() {
    let env = started_game();
    env.exec(
        r#"
        local function caption(territory)
            A_Admin.SetZonePVP(territory, false, "")
            Minimap_Update()
            local r, g, b = MinimapZoneText:GetTextColor()
            return string.format("%.2f %.2f %.2f", r, g, b)
        end
        assert(caption("friendly") == "0.10 1.00 0.10", caption("friendly"))
        assert(caption("sanctuary") == "0.41 0.80 0.94", caption("sanctuary"))
        assert(caption("contested") == "1.00 0.70 0.00", caption("contested"))
        "#,
    )
    .expect("territory color");
}

#[test]
fn the_window_shows_the_off_season_notice_without_a_season() {
    let env = started_game();
    env.exec(
        r#"
        PVPFrame:Show()
        assert(not PVPFrameOffSeason:IsShown(), "season 8 runs")
        A_Admin.SetCurrentArenaSeason(0)
        PVPFrame_Update()
        assert(PVPFrameOffSeason:IsShown(), "no season")
        "#,
    )
    .expect("off-season notice");
}

/// The player is captain of a team of two with one more member, who is offline.
const TEAM_OF_TWO: &str = r#"
    local function member(name, online, played, won, rating)
        return {name = name, level = 80, classID = 2, online = online, played = played, won = won,
            seasonPlayed = played * 10, seasonWon = won * 10, rating = rating}
    end
    A_Admin.SetArenaTeam({size = 2, name = "Gate Crashers", rating = 1712, rank = 43,
        played = 10, won = 6, seasonPlayed = 90, seasonWon = 50,
        members = {member(UnitName("player"), true, 8, 5, 1650), member("Zala", false, 9, 4, 1801)}})
"#;

/// `started_game` with that team and with its roster window open.
fn open_team_window() -> WowLuaEnv {
    let env = started_game();
    env.exec(TEAM_OF_TWO).expect("arena team");
    env.process_timers().unwrap();
    env.exec("PVPFrame:Show() PVPTeam_OnClick(PVPTeam1)")
        .expect("open the roster");
    env.process_timers().unwrap();
    env
}

#[test]
fn the_team_window_shows_the_roster_and_sorts_it() {
    let env = open_team_window();
    env.exec(
        r##"
        local function shown(name) return _G["PVPTeamDetails" .. name]:GetText() end
        assert(PVPTeam1DataName:GetText() == "Gate Crashers", PVPTeam1DataName:GetText())
        assert(PVPTeam1DataRating:GetText() == "1712", PVPTeam1DataRating:GetText())
        assert(PVPTeamDetails:IsShown(), "roster window")
        assert(shown("Button1NameText") == UnitName("player"), shown("Button1NameText"))
        assert(shown("Button1PlayedText") == "8", shown("Button1PlayedText"))
        assert(shown("Button2RatingText") == "1801", shown("Button2RatingText"))
        assert(not PVPTeamDetailsButton3:IsShown(), "two members")
        assert(GetNumArenaTeamMembers(1) == 1 and GetNumArenaTeamMembers(1, 1) == 2)
        assert(select("#", GetArenaTeam(1)) == 22 and select(11, GetArenaTeam(1)) == 80)
        SetArenaTeamRosterSelection(1, 1)
        SortArenaTeamRoster("rating")
        "##,
    )
    .expect("roster");
    env.process_timers().unwrap();
    env.exec(
        r#"
        assert(PVPTeamDetailsButton1NameText:GetText() == "Zala", "highest rating first")
        assert(GetArenaTeamRosterSelection(1) == 2, "the selection follows its member")
        "#,
    )
    .expect("sorted roster");
}

#[test]
fn a_captain_manages_his_team_and_leaves_it_as_a_member() {
    let env = open_team_window();
    env.exec(
        r#"
        Lines = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("CHAT_MSG_SYSTEM")
        listener:SetScript("OnEvent", function(_, _, text) table.insert(Lines, text) end)
        assert(IsArenaTeamCaptain(1) and IsInArenaTeam(), "captain")
        SlashCmdList["TEAM_QUIT"]("2v2")
        assert(GetArenaTeam(1), "a captain with members stays")
        SlashCmdList["TEAM_CAPTAIN"]("2v2 zala")
        assert(not IsArenaTeamCaptain(1), "Zala is the captain")
        SlashCmdList["TEAM_UNINVITE"]("2v2 Zala")
        assert(GetNumArenaTeamMembers(1, 1) == 2, "only the captain removes members")
        SlashCmdList["TEAM_QUIT"]("2v2")
        assert(not GetArenaTeam(1) and not IsInArenaTeam(), "the player left")
        "#,
    )
    .expect("team commands");
    env.process_timers().unwrap();
    env.exec(
        r#"
        local expected = {
            ERR_ARENA_TEAM_LEADER_LEAVE_S,
            format(ERR_ARENA_TEAM_LEADER_CHANGED_SSS, UnitName("player"), "Zala", "Gate Crashers"),
            ERR_ARENA_TEAM_PERMISSIONS,
            format(ERR_ARENA_TEAM_QUIT_S, "Gate Crashers"),
        }
        assert(table.concat(Lines, "|") == table.concat(expected, "|"), table.concat(Lines, "|"))
        assert(not PVPTeamDetails:IsShown(), "the window closes without the team")
        "#,
    )
    .expect("lines and window");
}

#[test]
fn a_captain_removes_a_member_and_disbands_the_team() {
    let env = open_team_window();
    env.exec(
        r#"
        ArenaTeamUninviteByName(1, "Zala")
        assert(GetNumArenaTeamMembers(1, 1) == 1 and GetArenaTeamRosterInfo(1, 2) == nil)
        SlashCmdList["TEAM_DISBAND"]("2v2")
        StaticPopup1Button1:Click()
        assert(not GetArenaTeam(1), "disbanded")
        "#,
    )
    .expect("remove and disband");
}

#[test]
fn an_accepted_invitation_makes_the_player_a_member() {
    let env = started_game();
    env.exec(
        r#"
        local info = {size = 3, name = "Three Winds", rating = 1500, rank = 9, played = 0, won = 0,
            seasonPlayed = 4, seasonWon = 2, members = {{name = "Zala", level = 80, classID = 2,
            online = true, played = 0, won = 0, seasonPlayed = 4, seasonWon = 2, rating = 1510}}}
        A_Admin.OfferArenaTeamInvite("Zala", info)
        assert(StaticPopup1Text:GetText() == format(ARENA_TEAM_INVITATION, "Zala", "Three Winds"))
        StaticPopup1Button2:Click()
        AcceptArenaTeam()
        assert(not GetArenaTeam(2), "declined")
        A_Admin.OfferArenaTeamInvite("Zala", info)
        StaticPopup1Button1:Click()
        assert(GetArenaTeam(2) == "Three Winds" and not IsArenaTeamCaptain(2))
        assert(GetArenaTeamRosterInfo(2, 2) == UnitName("player"))
        "#,
    )
    .expect("invitation");
}
