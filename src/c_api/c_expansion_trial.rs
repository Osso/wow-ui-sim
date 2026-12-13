//! `C_ExpansionTrial` — documented in `ExpansionTrialDocumentation.lua`
//! (Namespace `C_ExpansionTrial`, Environment "All").
//!
//! Consumers: the checkpoint dialog button calls
//! `OnTrialLevelUpDialogClicked()` from `OnButtonClick`
//! (`Blizzard_ExpansionTrial.lua:115`), and its level/campaign callbacks call
//! `OnTrialLevelUpDialogShown()` (lines 158/167/175).
//!
//! INFERRED (retail-ui86; native telemetry payloads UNKNOWN pending
//! decompilation evidence): clicks and shown notices are recorded in sim
//! state so host probes can observe the original dialog paths. The
//! documentation declares no return values.

use crate::c_api::ensure_namespace;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register_c_expansion_trial_surface(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_ExpansionTrial")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "OnTrialLevelUpDialogClicked",
        on_trial_level_up_dialog_clicked,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "OnTrialLevelUpDialogShown",
        on_trial_level_up_dialog_shown,
    )?;
    Ok(())
}

fn on_trial_level_up_dialog_clicked(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.expansion_trial_dialog_clicks += 1;
    Ok(0)
}

fn on_trial_level_up_dialog_shown(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.expansion_trial_dialog_shown += 1;
    Ok(0)
}
