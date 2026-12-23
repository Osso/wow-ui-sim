//! The original Era and Anniversary reputation pane lists the supplied factions.
#![cfg(any(feature = "client-era", feature = "client-anniversary"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::FactionEntry;

fn header(name: &str) -> FactionEntry {
    FactionEntry {
        name: name.into(),
        is_header: true,
        ..FactionEntry::default()
    }
}

fn faction(faction_id: i32, name: &str) -> FactionEntry {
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
        header("Alliance"),
        faction(72, "Stormwind"),
        faction(47, "Ironforge"),
        header("Steamwheedle Cartel"),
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
    open_pane()
        .exec(
            r#"
            ReputationBar_OnClick(ReputationBar5)
            assert(ReputationDetailFactionName:GetText() == "Booty Bay")
            assert(ReputationDetailFactionDescription:GetText() == "About Booty Bay")

            ReputationDetailAtWarCheckbox:Click()
            assert(ReputationBar5AtWarCheck:IsShown(), "at war")
            ReputationDetailMainScreenCheckbox:Click()
            assert(GetWatchedFactionInfo() == "Booty Bay" and ReputationBar5Check:IsShown())

            ReputationDetailInactiveCheckbox:Click()
            assert(IsFactionInactive(6) and GetSelectedFaction() == 6, "last row, below its header")
            assert(BarText(6) == "Booty Bay" and ReputationHeader5:IsShown())
            ReputationDetailInactiveCheckbox:Click()
            assert(not IsFactionInactive(5) and BarText(5) == "Booty Bay")
            "#,
        )
        .expect("reputation details");
}
