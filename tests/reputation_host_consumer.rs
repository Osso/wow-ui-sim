#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::c_api::reputation_model::ReputationFaction;
use wow_ui_sim::lua_api::WowLuaEnv;

fn load_reputation_panel() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec("A_Admin.SetReputationFactions({})").unwrap();
    env.set_screen_size(1024.0, 768.0);
    crate::common::load_game_startup_inventory(&env);
    env
}

fn supply_rows(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.reputation.factions = [
        (899_101, "Fixture faction Alpha", 1500),
        (899_102, "Fixture faction Beta", 2400),
    ]
    .into_iter()
    .map(|(faction_id, name, standing)| ReputationFaction {
        faction_id,
        name: Some(name.to_owned()),
        reaction: 5,
        standing,
        top: 6000,
        ..Default::default()
    })
    .collect();
}

#[test]
fn original_reputation_panel_rebuilds_from_host_rows() {
    let env = load_reputation_panel();
    env.exec(
        r#"
        local panel = assert(ReputationFrame)
        local character = assert(CharacterFrame, "original CharacterFrame missing")
        character.activeSubframe = "ReputationFrame"
        ShowUIPanel(character)
        panel:Show()
        assert(panel:IsVisible(), "original panel is not visible")
        panel:Update()
        assert(panel.ScrollBox:GetDataProvider():GetSize() == 0, "host rows must start empty")
    "#,
    )
    .expect("original panel should render empty history");
    supply_rows(&env);
    env.exec(r#"
        local panel = ReputationFrame
        panel:Update()
        assert(panel.ScrollBox:GetDataProvider():GetSize() == 2, "both host rows must be presented")
        local function check(id, label, standing)
            local row = assert(panel.ScrollBox:FindFrameByPredicate(
                function(_, entry) return entry.factionID == id end), "original row not materialized: " .. id)
            assert(row.Content.Name:GetText() == label, "original row must display supplied name")
            assert(row.elementData.currentStanding == standing, "original row must consume standing")
        end
        check(899101, "Fixture faction Alpha", 1500)
        check(899102, "Fixture faction Beta", 2400)
    "#).expect("original panel should present distinct host rows");
}

fn run_grouped_reputation_case(selector: &str, action: &str) {
    let env = load_reputation_panel();
    env.exec(&format!(
        "local choice = {selector}\n{}\n{action}",
        include_str!("fixtures/reputation/grouped_panel.lua")
    ))
    .expect("original grouped reputation panel behavior");
}

#[test]
fn original_reputation_moves_stormwind_to_inactive() {
    run_grouped_reputation_case("72", include_str!("fixtures/reputation/move_inactive.lua"));
}

#[test]
fn original_reputation_moves_ironforge_to_inactive() {
    run_grouped_reputation_case("47", include_str!("fixtures/reputation/move_inactive.lua"));
}

#[test]
fn original_reputation_collapses_alliance() {
    run_grouped_reputation_case(
        "'Alliance'",
        include_str!("fixtures/reputation/collapse_header.lua"),
    );
}

#[test]
fn original_reputation_collapses_inactive() {
    run_grouped_reputation_case(
        "'Inactive'",
        include_str!("fixtures/reputation/collapse_header.lua"),
    );
}
