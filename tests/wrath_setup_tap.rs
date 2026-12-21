//! Wrath's original faction consumer reflects supplied unit tap facts.
#![cfg(feature = "client-wrath")]

#[path = "common/wrath_full_ui.rs"]
mod wrath_full_ui;

use wow_ui_sim::lua_api::state::WrathUnitTapState;

#[test]
fn original_target_frame_tracks_tap_ownership() {
    let env = wrath_full_ui::load_original_wrath_startup();
    env.exec("A_Admin.SetTarget('Creature', 20, 1, true); TargetFrame.unit = 'target'")
        .unwrap();
    let guid = env
        .state()
        .borrow()
        .current_target
        .as_ref()
        .unwrap()
        .guid
        .clone();
    for (tap, red) in TAP_COLOR_CASES {
        env.state()
            .borrow_mut()
            .wrath_unit_tap_states
            .insert(guid.clone(), tap);
        env.exec(&format!(
            r#"
            TargetFrame_CheckFaction(TargetFrame)
            local r, g, b = TargetFrame.portrait:GetVertexColor()
            assert(r == {red} and g == {red} and b == {red}, 'tap portrait color')
        "#
        ))
        .expect("original Wrath faction consumer must project tap state");
    }
}

// The supplied fade is 0.5; Texture:GetVertexColor returns decoded byte 128.
const DIMMED_VERTEX_CHANNEL: f64 = 0.501960813999176;

const TAP_COLOR_CASES: [(WrathUnitTapState, f64); 5] = [
    (tap_state(true, false, false), DIMMED_VERTEX_CHANNEL),
    (tap_state(false, false, false), 1.0),
    (tap_state(true, true, false), 1.0),
    (tap_state(true, false, true), 1.0),
    (tap_state(true, false, false), DIMMED_VERTEX_CHANNEL),
];

const fn tap_state(tapped: bool, by_player: bool, by_all_threat_list: bool) -> WrathUnitTapState {
    WrathUnitTapState {
        tapped,
        by_player,
        by_all_threat_list,
    }
}
