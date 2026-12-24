//! The original Era and Anniversary reputation pane lists the supplied factions.
#![cfg(any(feature = "client-era", feature = "client-anniversary"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use crate::common::watched_faction;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::FactionEntry;

fn header(faction_id: u32, name: &str) -> FactionEntry {
    FactionEntry {
        faction_id,
        name: name.into(),
        is_header: true,
        ..FactionEntry::default()
    }
}

fn faction(faction_id: u32, name: &str) -> FactionEntry {
    FactionEntry {
        faction_id,
        name: name.into(),
        description: format!("About {name}"),
        standing: 5,
        bottom: 3000,
        top: 9000,
        earned: 4200,
        can_toggle_at_war: true,
        ..FactionEntry::default()
    }
}

fn open_pane() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
    env.state().borrow_mut().factions = vec![
        header(469, "Alliance"),
        faction(72, "Stormwind"),
        faction(47, "Ironforge"),
        header(169, "Steamwheedle Cartel"),
        faction(21, "Booty Bay"),
    ];
    env.exec(
        r#"
        ToggleCharacter("ReputationFrame")
        assert(ReputationFrame:IsVisible(), "the pane opens")
        function BarText(index) return _G["ReputationBar" .. index .. "FactionName"]:GetText() end
        "#,
    )
    .unwrap();
    env
}

#[test]
fn rows_show_the_supplied_standing_and_headers_collapse() {
    open_pane()
        .exec(
            r#"
            assert(GetNumFactions() == 5 and select(14, GetFactionInfo(2)) == 72)
            assert(select('#', GetFactionInfo(2)) == 16)
            assert(ReputationHeader1:IsShown() and ReputationHeader1.Text:GetText() == "Alliance")
            assert(BarText(2) == "Stormwind" and BarText(5) == "Booty Bay")
            assert(ReputationBar2:GetValue() == 1200, "value above the standing minimum")
            assert(select(2, ReputationBar2:GetMinMaxValues()) == 6000)

            ReputationHeader1:Click()
            assert(GetNumFactions() == 3 and ReputationHeader1.isCollapsed)
            assert(ReputationHeader2.Text:GetText() == "Steamwheedle Cartel" and BarText(3) == "Booty Bay")
            ReputationHeader1:Click()
            assert(GetNumFactions() == 5 and BarText(2) == "Stormwind")
            "#,
        )
        .expect("reputation rows");
}

#[test]
fn detail_checkboxes_change_the_selected_faction() {
    let env = open_pane();
    env.exec(
        r##"
            ReputationBar_OnClick(ReputationBar5)
            assert(ReputationDetailFactionName:GetText() == "Booty Bay")
            assert(ReputationDetailFactionDescription:GetText() == "About Booty Bay")

            ReputationDetailAtWarCheckbox:Click()
            assert(ReputationBar5AtWarCheck:IsShown(), "at war")
            ReputationDetailMainScreenCheckbox:Click()
            "##,
    )
    .expect("at war and watch request");
    env.process_timers().expect("the watch changes");
    env.exec(
            r##"
            assert(C_Reputation.GetWatchedFactionData().name == "Booty Bay" and ReputationBar5Check:IsShown())

            ReputationDetailInactiveCheckbox:Click()
            assert(IsFactionInactive(6) and GetSelectedFaction() == 6, "last row, below its header")
            assert(BarText(6) == "Booty Bay" and ReputationHeader5:IsShown())
            assert(select("#", GetFactionInfo(5)) == 14 and GetFactionInfo(5) == FACTION_INACTIVE)
            assert(select(3, GetFactionInfo(5)) == 1 and select(14, GetFactionInfo(5)) == 0)
            assert(select(11, GetFactionInfo(5)) == nil, "no hasRep value")
            ReputationDetailInactiveCheckbox:Click()
            assert(IsFactionInactive(5) == false and BarText(5) == "Booty Bay")
            "##,
        )
        .expect("reputation details");
}

#[test]
fn an_index_outside_the_list_reads_the_other_header() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().factions = vec![faction(72, "Stormwind")];
    env.exec(
        r##"
        assert(select("#", GetFactionInfo(0)) == 13 and GetFactionInfo(0) == nil)
        SetSelectedFaction(1)
        assert(GetSelectedFaction() == 1)
        SetSelectedFaction(9)
        assert(GetSelectedFaction() == 0)
        "##,
    )
    .unwrap();
    env.state().borrow_mut().factions.push(header(0, "Other"));
    env.exec(
        r##"
        for _, index in ipairs({0, 2, 9}) do
            assert(GetFactionInfo(index) == FACTION_OTHER, index)
            assert(select("#", GetFactionInfo(index)) == 14, index)
        end
        "##,
    )
    .unwrap();
}

/// The default character, a Human Paladin, with the game scenario.
fn open_default_pane() -> WowLuaEnv {
    let env =
        selected_game_ui::load_selected_game_ui_with("", &["Blizzard_UIPanels_Game"], |env| {
            env.state().borrow_mut().populate_shipped_scenario()
        });
    env.exec(
        r#"
        ToggleCharacter("ReputationFrame")
        assert(ReputationFrame:IsVisible(), "the pane opens")
        function BarText(index) return _G["ReputationBar" .. index .. "FactionName"]:GetText() end
        function HeaderText(index) return _G["ReputationHeader" .. index].Text:GetText() end
        function WatchBar()
            for _, container in ipairs(StatusTrackingBarManager.barContainers) do
                if container.shownBarIndex == StatusTrackingBarInfo.BarsEnum.Reputation then
                    return container:GetShownBar()
                end
            end
        end
        "#,
    )
    .unwrap();
    env
}

/// The status bar containers fade before they change bars.
fn settle_status_bar_fades(env: &WowLuaEnv) {
    for _ in 0..12 {
        env.fire_on_update(0.25).expect("OnUpdate tick");
    }
}

fn lua_error_count(env: &WowLuaEnv) -> usize {
    env.state().borrow().lua_errors.len()
}

fn assert_no_new_lua_errors(env: &WowLuaEnv, before: usize) {
    let errors = env.state().borrow().lua_errors[before..].to_vec();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn the_default_character_lists_the_vanilla_factions_under_their_headers() {
    let env = open_default_pane();
    let errors = lua_error_count(&env);
    env.exec(
        r#"
        local names = {}
        for index = 1, GetNumFactions() do
            local name, _, _, _, _, _, _, _, isHeader = GetFactionInfo(index)
            names[#names + 1] = isHeader and "[" .. name .. "]" or name
        end
        assert(table.concat(names, ",") == "[Alliance],Darnassus,Gnomeregan Exiles,Ironforge,Stormwind,"
            .. "[Steamwheedle Cartel],Booty Bay,Everlook,Gadgetzan,Ratchet,[" .. FACTION_OTHER .. "],"
            .. "Argent Dawn,Bloodsail Buccaneers,Cenarion Circle,Thorium Brotherhood,Timbermaw Hold",
            table.concat(names, ","))

        assert(HeaderText(1) == "Alliance" and BarText(2) == "Darnassus" and BarText(5) == "Stormwind")
        assert(HeaderText(6) == "Steamwheedle Cartel" and BarText(15) == "Thorium Brotherhood")
        assert(ReputationBar5FactionStanding:GetText() == FACTION_STANDING_LABEL5)
        assert(ReputationBar5:GetValue() == 1000 and select(2, ReputationBar5:GetMinMaxValues()) == 6000)

        ReputationHeader1:Click()
        assert(GetNumFactions() == 12 and ReputationHeader1.isCollapsed)
        assert(HeaderText(2) == "Steamwheedle Cartel" and BarText(12) == "Timbermaw Hold")
        ReputationHeader1:Click()
        assert(GetNumFactions() == 16 and BarText(2) == "Darnassus")
        "#,
    )
    .expect("default reputation list");
    assert_no_new_lua_errors(&env, errors);
}

#[test]
fn war_can_be_declared_only_where_the_faction_permits_it() {
    let env = open_default_pane();
    let errors = lua_error_count(&env);
    env.exec(
        r#"
        ReputationBar_OnClick(ReputationBar5)
        assert(ReputationDetailFactionName:GetText() == "Stormwind")
        assert(not ReputationDetailAtWarCheckbox:IsEnabled(), "peace forced")

        ReputationBar_OnClick(ReputationBar7)
        assert(ReputationDetailFactionName:GetText() == "Booty Bay")
        assert(ReputationDetailAtWarCheckbox:IsEnabled() and not ReputationBar7AtWarCheck:IsShown())
        ReputationDetailAtWarCheckbox:Click()
        assert(select(7, GetFactionInfo(7)) == true and ReputationBar7AtWarCheck:IsShown())
        ReputationDetailAtWarCheckbox:Click()
        assert(select(7, GetFactionInfo(7)) == false and not ReputationBar7AtWarCheck:IsShown())

        assert(ReputationBar13AtWarCheck:IsShown(), "Bloodsail Buccaneers start at war")
        assert(select(8, GetFactionInfo(13)) == false, "below Unfriendly")
        "#,
    )
    .expect("at war");
    assert_no_new_lua_errors(&env, errors);
}

#[test]
fn watching_a_faction_shows_the_watch_bar() {
    let env = open_default_pane();
    let errors = lua_error_count(&env);
    settle_status_bar_fades(&env);
    env.exec(
        r#"
        assert(C_Reputation.GetWatchedFactionData() == nil and WatchBar() == nil, "nothing watched")
        ReputationBar_OnClick(ReputationBar5)
        ReputationDetailMainScreenCheckbox:Click()
        "#,
    )
    .expect("watch Stormwind");
    env.process_timers().expect("the watch changes");
    env.exec("assert(ReputationBar5Check:IsShown())")
        .expect("the event updates the row");
    settle_status_bar_fades(&env);
    env.exec(
        r#"
        local data = C_Reputation.GetWatchedFactionData()
        assert(data.factionID == 72 and data.name == "Stormwind" and data.reaction == 5)
        assert(data.currentReactionThreshold == 3000 and data.nextReactionThreshold == 9000)
        assert(data.currentStanding == 4000)
        local bar = WatchBar()
        assert(bar and bar:IsVisible() and bar.factionID == 72, "watch bar")
        ReputationDetailMainScreenCheckbox:Click()
        "#,
    )
    .expect("watch bar shown");
    env.process_timers().expect("the watch changes");
    settle_status_bar_fades(&env);
    env.exec(r#"assert(C_Reputation.GetWatchedFactionData() == nil and WatchBar() == nil)"#)
        .expect("watch bar hidden");
    assert_no_new_lua_errors(&env, errors);
}

/// INFERRED from Mists (clean room answer 175).
#[test]
fn the_watch_and_its_event_change_after_the_setter_returned() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().factions = vec![
        header(469, "Alliance"),
        faction(72, "Stormwind"),
        faction(47, "Ironforge"),
    ];
    watched_faction::assert_the_watch_changes_after_the_setter(&env);
    watched_faction::assert_the_setter_checks_its_argument(&env);
}

#[test]
fn members_that_the_clients_lack_do_not_exist() {
    open_default_pane()
        .exec(
            r#"
            assert(GetWatchedFactionInfo == nil and SetWatchedFaction == nil)
            for _, name in ipairs({
                "GetNumFactions", "GetFactionDataByIndex", "GetFactionDataByID", "SetWatchedFactionByID",
                "SetWatchedFactionByIndex", "ToggleFactionAtWar", "CollapseFactionHeader",
                "ExpandFactionHeader", "GetSelectedFaction", "SetSelectedFaction",
            }) do
                assert(C_Reputation[name] == nil, name)
            end
            "#,
        )
        .expect("absent members");
}

#[test]
fn c_reputation_reads_the_supplied_factions() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().factions = vec![header(469, "Alliance"), faction(72, "Stormwind")];
    env.state().borrow_mut().world.guild_name = None;
    env.exec(
        r##"
        assert(C_Reputation.GetWatchedFactionData() == nil)
        SetWatchedFactionIndex(2)
        "##,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec(
        r##"
        local data = C_Reputation.GetWatchedFactionData()
        assert(data.factionID == 72 and data.name == "Stormwind" and data.description == "About Stormwind")
        assert(data.reaction == 5 and data.currentStanding == 4200)
        assert(data.currentReactionThreshold == 3000 and data.nextReactionThreshold == 9000)
        assert(data.isWatched == true and data.isHeader == false and data.canToggleAtWar == true)
        SetWatchedFactionIndex(0)
        "##,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec(
        r##"
        assert(C_Reputation.GetWatchedFactionData() == nil)

        assert(C_Reputation.IsAccountWideReputation(72) == false)
        assert(select("#", C_Reputation.RequestFactionParagonPreloadRewardData(72)) == 0)
        assert(C_Reputation.GetGuildFactionData() == nil)
        "##,
    )
    .unwrap();
    env.state().borrow_mut().world.guild_name = Some("Night Watch".into());
    env.exec(
        r#"
        local guild = C_Reputation.GetGuildFactionData()
        assert(guild.factionID == 1168 and guild.name == "Night Watch" and guild.reaction == 8)
        assert(guild.currentStanding == 1000 and guild.nextReactionThreshold == 1000)
        "#,
    )
    .unwrap();
}
