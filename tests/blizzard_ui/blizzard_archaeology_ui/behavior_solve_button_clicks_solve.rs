//! SOLVE button routing for `Blizzard_ArchaeologyUI`.

use crate::common::blizzard_addon_harness::{
    load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};
use crate::common::event_log;
use crate::common::panel_fixtures::{blizzard_ui_dir, load_panel_addons};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{ArchaeologyArtifact, ArchaeologyRace, SelectedArtifact};
use wow_ui_sim::startup::settle_headless_startup;

const ROOT: &str = "Blizzard_ArchaeologyUI";
const ARTIFACT_NAME: &str = "Belt Buckle of Zaldarinnu";

#[test]
fn archaeology_solve_button_click_solves_selected_artifact() {
    let ui_dir = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui_dir);

    load_panel_addons(&env);
    seed_solvable_artifact(&env);
    load_blizzard_addon_closure_into_env(&env, &ui_dir, &[ROOT], &[]);
    env.apply_post_load_workarounds();
    settle_headless_startup(&env);

    event_log::install(&env);
    click_solve_button(&env);

    assert_artifact_progress_cleared(&env);
    assert_completion_event_delivered(&env);
}

fn assert_artifact_progress_cleared(env: &WowLuaEnv) {
    let state = env.state();
    let sim = state.borrow();
    let selected = sim
        .archaeology
        .selected
        .as_ref()
        .expect("solving must keep the selected artifact slot");
    assert_eq!(
        selected.base_progress, 0,
        "`SolveArtifact` must clear base progress after the SOLVE button click"
    );
    assert_eq!(
        selected.adjust_progress, 0,
        "`SolveArtifact` must clear adjusted progress after the SOLVE button click"
    );
}

fn seed_solvable_artifact(env: &WowLuaEnv) {
    let state = env.state();
    let mut sim = state.borrow_mut();
    sim.archaeology.races = vec![ArchaeologyRace {
        branch_id: 1,
        currency_max: 200,
        name: "Dwarf".to_string(),
        texture: 460983,
        race_item_id: 0,
        currency_amount: 40,
        project_amount: 35,
        artifacts: vec![ArchaeologyArtifact::default()],
    }];
    sim.archaeology.selected = Some(SelectedArtifact {
        race_id: 1,
        artifact_id: None,
        name: ARTIFACT_NAME.to_string(),
        description: "An ornate belt buckle.".to_string(),
        rarity: 0,
        icon: 134419,
        spell_description: "Solving rewards 50g.".to_string(),
        num_sockets: 0,
        base_progress: 30,
        adjust_progress: 5,
        total_cost: 35,
        can_solve: true,
        ..SelectedArtifact::default()
    });
}

fn click_solve_button(env: &WowLuaEnv) {
    env.exec(
        r#"
        ArchaeologyFrame_ShowArtifact(1)
        assert(ArchaeologyFrame.artifactPage.solveFrame.solveButton:IsEnabled())
        ArchaeologyFrame.artifactPage.solveFrame.solveButton:Click()
        "#,
    )
    .expect("artifact-page SOLVE button click must run cleanly");
}

fn assert_completion_event_delivered(env: &WowLuaEnv) {
    env.process_timers().expect("deliver the solve reply");
    let delivered = event_log::take(env);
    let completions: Vec<_> = delivered
        .iter()
        .filter(|line| line.starts_with("RESEARCH_ARTIFACT_COMPLETE|"))
        .collect();
    assert_eq!(
        completions,
        [&format!("RESEARCH_ARTIFACT_COMPLETE|{ARTIFACT_NAME}")],
        "SOLVE button click must deliver the solved artifact name once"
    );
}
