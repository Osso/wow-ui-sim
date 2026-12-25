#![cfg(feature = "gui")]

//! Tests for quest log, quest blob counts and cursor position.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::quest_poi_blobs::{ELWYNN_FOREST_MAP_ID, EXPEDITION_MAP_ID};

/// Era and Anniversary have no blob frame types.
#[cfg(not(any(feature = "client-era", feature = "client-anniversary")))]
#[path = "globals_legacy_quest_blobs/blob_frames.rs"]
mod blob_frames;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.exec(&format!(
        "EXPEDITION_MAP={EXPEDITION_MAP_ID}; ELWYNN_MAP={ELWYNN_FOREST_MAP_ID}"
    ))
    .unwrap();
    #[cfg(feature = "client-wowforever")]
    crate::quest_scenario::supply(&env);
    env
}

// ============================================================================
// Quest log selection and description text
// ============================================================================

#[test]
fn test_quest_log_set_get_selected() {
    let env = env();
    let (before, after): (i32, i32) = env
        .eval(
            r#"
            local before = C_QuestLog.GetSelectedQuest()
            C_QuestLog.SetSelectedQuest(80000)
            return before, C_QuestLog.GetSelectedQuest()
        "#,
        )
        .unwrap();
    assert_eq!(before, 0, "initially no quest selected");
    assert_eq!(after, 80000, "SetSelectedQuest stores the ID");
}

#[test]
fn test_get_quest_log_quest_text_returns_description() {
    let env = env();
    let (desc, obj): (String, String) = env
        .eval("C_QuestLog.SetSelectedQuest(80000); return GetQuestLogQuestText()")
        .unwrap();
    assert!(
        desc.contains("Ironforge expedition"),
        "description should contain quest text, got: {desc}"
    );
    if cfg!(feature = "retail-12-1-5") {
        assert_eq!(
            obj,
            "Collect what remains and piece together what happened."
        );
        assert_eq!(
            env.eval::<String>("return C_QuestLog.GetQuestObjectives(80000)[1].text")
                .unwrap(),
            "Ironforge Relics collected: 3/5"
        );
    } else {
        assert!(
            obj.contains("Ironforge Relics"),
            "objectives should contain objective text, got: {obj}"
        );
    }
}

#[test]
fn test_get_quest_log_quest_text_no_selection() {
    let env = env();
    let (desc, obj): (String, String) = env
        .eval(
            r#"
            C_QuestLog.SetSelectedQuest(0)
            return GetQuestLogQuestText()
        "#,
        )
        .unwrap();
    assert_eq!(desc, "", "no quest selected → empty description");
    assert_eq!(obj, "", "no quest selected → empty objectives");
}

#[test]
fn test_is_current_quest_failed_tracks_selected_quest() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.quest_log_entries.entries[0].is_failed = true;
    }

    let is_failed: bool = env
        .eval(
            r#"
            C_QuestLog.SetSelectedQuest(80000)
            return IsCurrentQuestFailed()
        "#,
        )
        .unwrap();

    assert!(is_failed, "selected failed quest should report failed");
}

#[test]
fn test_is_current_quest_failed_false_without_selection() {
    let env = env();
    let is_failed: bool = env.eval("return IsCurrentQuestFailed()").unwrap();
    assert!(!is_failed, "no selected quest should not report failed");
}

#[test]
fn test_get_quest_poi_blob_count_known_quest() {
    let env = env();
    let count: i32 = env.eval("return GetQuestPOIBlobCount(80000)").unwrap();
    assert_eq!(count, 1, "Quest 80000 should have 1 blob");
}

#[test]
fn test_get_quest_poi_blob_count_unknown_quest() {
    let env = env();
    let count: i32 = env.eval("return GetQuestPOIBlobCount(99999)").unwrap();
    assert_eq!(count, 0, "Unknown quest should have 0 blobs");
}

#[test]
fn test_get_cursor_position_reads_mouse_state() {
    let env = env();
    env.set_screen_size(1600.0, 1200.0);

    env.state().borrow_mut().mouse_position = Some((200.0, 300.0));

    let (x, y): (f64, f64) = env.eval("return GetCursorPosition()").unwrap();
    assert!((x - 200.0).abs() < 0.1, "x should be 200, got {x}");
    assert!((y - 900.0).abs() < 0.1, "y should be 900, got {y}");
}

#[test]
fn test_get_cursor_position_default_when_no_mouse() {
    let env = env();

    // mouse_position is None by default
    let (x, y): (f64, f64) = env.eval("return GetCursorPosition()").unwrap();
    assert!((x - 0.0).abs() < 0.1, "default x should be 0, got {x}");
    assert!((y - 0.0).abs() < 0.1, "default y should be 0, got {y}");
}

#[test]
fn test_get_cursor_position_updates_dynamically() {
    let env = env();

    env.state().borrow_mut().mouse_position = Some((100.0, 50.0));
    let (x1, _): (f64, f64) = env.eval("return GetCursorPosition()").unwrap();

    env.state().borrow_mut().mouse_position = Some((700.0, 500.0));
    let (x2, _): (f64, f64) = env.eval("return GetCursorPosition()").unwrap();

    assert!((x1 - 100.0).abs() < 0.1);
    assert!((x2 - 700.0).abs() < 0.1, "Should reflect updated position");
}
