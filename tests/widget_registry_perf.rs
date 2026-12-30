#![cfg(feature = "gui")]

use crate::common;
use crate::perf_base_game;
use crate::perf_game_ui;
use crate::perf_widget_registry;

use perf_game_ui::load_timed_game_ui;
use perf_widget_registry::snapshot_widget_registry;
use wow_ui_sim::widget::WidgetType;

/// Forever has 65,603 frames after login: 13,199 are the stock gamepad action bars and input legend,
/// 510 are the `RadialProgress` animations of the gamepad key icons (since 83165c17ba).
const FOREVER: bool = cfg!(feature = "client-wowforever");
const WIDGET_REGISTRY_FRAME_COUNT_BUDGET: usize = if FOREVER { 67_000 } else { 52_000 };
/// The frame list doubles its capacity when it grows past 65,536 frames: about 32 MB more at once.
/// The limit of Forever contains that step.
const WIDGET_REGISTRY_STORAGE_BUDGET_BYTES: usize = if FOREVER { 297_000_000 } else { 215_000_000 };

#[test]
fn settled_game_ui_widget_registry_stays_within_size_budget() {
    perf_test_timeout! {
        let loaded_ui = load_timed_game_ui();
        assert!(
            loaded_ui.startup_elapsed.as_nanos() > 0,
            "shared perf UI startup timing should be captured"
        );

        let snapshot = {
            let state = loaded_ui.env.state().borrow();
            let mut holders = state.widgets.iter_ids().filter_map(|id| state.widgets.get(id));
            let other = holders.find(|frame| {
                frame.cooldown.is_some() && frame.widget_type != WidgetType::Cooldown
            });
            assert!(
                other.is_none(),
                "{:?} holds the values of a Cooldown",
                other.map(|frame| (frame.widget_type, &frame.name))
            );
            snapshot_widget_registry(&state.widgets)
        };
        eprintln!(
            "widget registry baseline: {} frames, {} bytes",
            snapshot.frame_count,
            snapshot.storage_estimate_bytes
        );

        assert!(
            snapshot.frame_count < WIDGET_REGISTRY_FRAME_COUNT_BUDGET,
            "widget registry frame count {} exceeds budget {}",
            snapshot.frame_count,
            WIDGET_REGISTRY_FRAME_COUNT_BUDGET
        );
        assert!(
            snapshot.storage_estimate_bytes < WIDGET_REGISTRY_STORAGE_BUDGET_BYTES,
            "widget registry storage estimate {} exceeds budget {}",
            snapshot.storage_estimate_bytes,
            WIDGET_REGISTRY_STORAGE_BUDGET_BYTES
        );
    }
}
