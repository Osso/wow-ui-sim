//! EditMode layout workarounds.
//!
//! Patches EditModeManagerFrame to apply preset layout anchors to all 43
//! registered system frames. The real UpdateLayoutInfo crashes partway through
//! due to cascading dependencies, so we manually set up layoutInfo and replay
//! the native initial-anchor phase before per-system updates.

use super::WowLuaEnv;
use std::time::Instant;

const SETUP_LAYOUT_INFO_LUA: &str = include_str!("workarounds/editmode/setup_layout_info.lua");

const APPLY_SYSTEM_ANCHORS_LUA: &str =
    include_str!("workarounds/editmode/apply_system_anchors.lua");

/// Initialize EditMode layout info and apply system anchors.
///
/// EDIT_MODE_LAYOUTS_UPDATED fires during startup but UpdateLayoutInfo
/// crashes partway through (cascading dependencies). This leaves
/// layoutInfo nil. Manually set it up from C_EditMode.GetLayouts() +
/// preset layouts, then replay native initial anchors before the custom
/// per-system pass and post-bootstrap action-bar managed positioning. Also ensures
/// accountSettings is initialized so CanEnterEditMode() returns true.
pub fn init_edit_mode_layout(env: &WowLuaEnv) {
    log_step(env, "setup_layout_info", || {
        setup_layout_info(env);
    });
    log_step(env, "apply_system_anchors", || {
        apply_system_anchors(env);
    });
    log_step(env, "finalize_action_bar_positions", || {
        finalize_action_bar_positions(env);
    });
    log_step(env, "invoke_anchor_changed_hooks", || {
        invoke_anchor_changed_hooks(env);
    });
}

/// Populate layoutInfo from C_EditMode.GetLayouts() + preset layouts.
fn setup_layout_info(env: &WowLuaEnv) {
    let _ = env.exec(SETUP_LAYOUT_INFO_LUA);
}

/// Apply preset layout anchors and settings to all EditMode system frames.
fn apply_system_anchors(env: &WowLuaEnv) {
    let _ = env.exec(APPLY_SYSTEM_ANCHORS_LUA);
}

/// Clear bootstrap layout guard and replay Blizzard's managed action-bar pass.
fn finalize_action_bar_positions(env: &WowLuaEnv) {
    let _ = env.exec(
        r#"
        if EditModeManagerFrame then
            EditModeManagerFrame.layoutApplyInProgress = false
            if EditModeManagerFrame.UpdateActionBarPositions then
                pcall(EditModeManagerFrame.UpdateActionBarPositions, EditModeManagerFrame)
            end
        end
    "#,
    );
}

/// Replay Blizzard's post-apply anchor-changed broadcast.
///
/// Blizzard's layout-apply pass ends with
/// `InvokeOnAnyEditModeSystemAnchorChanged(force)` so systems whose layout
/// depends on their final screen position re-run it. MicroMenu re-anchors
/// itself inside MicroMenuContainer based on which screen quadrant the
/// container's center is in; our workaround applies saved anchors after each
/// system's `UpdateSystem`, so without this broadcast the micro menu keeps
/// the quadrant computed from the container's pre-anchor position and ends
/// up one QueueStatusButton slot away from where Blizzard's layout puts it
/// on the first interactive re-layout.
pub(crate) fn invoke_anchor_changed_hooks(env: &WowLuaEnv) {
    let _ = env.exec(
        r#"
        if EditModeManagerFrame
            and EditModeManagerFrame.InvokeOnAnyEditModeSystemAnchorChanged then
            local force = true
            pcall(
                EditModeManagerFrame.InvokeOnAnyEditModeSystemAnchorChanged,
                EditModeManagerFrame,
                force
            )
        end
    "#,
    );
}

fn log_with_timestamp(env: &WowLuaEnv, message: &str) {
    let start_time = env.state().borrow().start_time;
    eprintln!("{} {}", crate::logging::elapsed_prefix(start_time), message);
}

fn log_step(env: &WowLuaEnv, label: &str, apply_step: impl FnOnce()) {
    log_with_timestamp(env, &format!("[EditMode] starting {label}"));
    let started = Instant::now();
    apply_step();
    log_with_timestamp(
        env,
        &format!("[EditMode] finished {label} in {:.2?}", started.elapsed()),
    );
}

#[cfg(test)]
#[path = "workarounds_editmode_tests.rs"]
mod tests;
