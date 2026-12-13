//! `C_WowSurvey` — documented in `WowSurveyDocumentation.lua`
//! (Namespace `C_WowSurvey`, Environment "All").
//!
//! Consumers: `Blizzard_ProfessionsFrame.lua:489` calls
//! `TriggerSurveyServe(Enum.SurveyDeliveryMoment.ProfessionTable)` from
//! `ProfessionsMixin:OnHide`, and the `WOW_SURVEY` popup's first button calls
//! `OpenSurvey()` (`Blizzard_WowSurveyUI.lua:12`).
//!
//! INFERRED (retail-ui86): every serve attempt records its delivery moment
//! in sim state. VERIFIED (clean-room retail-ui87 Q1): retained native text
//! shows no client-side `SURVEY_DELIVERED` dispatch — only a conditional
//! packet submit behind limit/connection/value guards — so delivery is
//! modeled as a host-pended queue (`A_Admin.SetSurveyPending`) drained by
//! `OpenSurvey`, never fired synchronously from `TriggerSurveyServe`.
//! Synchronous delivery timing remains UNKNOWN.

use crate::c_api::ensure_namespace;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register_c_wow_survey_surface(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_WowSurvey")?;
    table_set_rust_fn_static(state, namespace, "OpenSurvey", open_survey)?;
    table_set_rust_fn_static(state, namespace, "TriggerSurveyServe", trigger_survey_serve)?;
    Ok(())
}

fn open_survey(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (clean-room retail-ui87 Q1c): the unrestricted arm clears any
    // buffered pending survey text in the admitted bytes (INFERRED here as
    // consuming the host-pended queue) and raises only a pre-existing
    // pending Lua error. Normal-path return is UNKNOWN; zero results here.
    let deliver = {
        let mut sim = borrow_state_mut(state)?;
        sim.wow_survey_opens += 1;
        let pending = sim.wow_survey_pending;
        sim.wow_survey_pending = false;
        pending
    };
    if deliver {
        dispatch_event_now(state, "SURVEY_DELIVERED", &[])?;
    }
    Ok(0)
}

fn trigger_survey_serve(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (clean-room retail-ui87 Q1a/b): retained text shows the
    // throttle/count state update and a conditional packet submit only —
    // no `SURVEY_DELIVERED` dispatch, synchronous or otherwise decided.
    // UNKNOWN: nil-argument behavior (the reader helper contract is
    // UNKNOWN); this keeps the strict required-integer read, which errors
    // on nil, as a labeled guess. Serve values above seven skip native
    // submission (VERIFIED guard); the moment is still recorded here.
    let moment = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?.wow_survey_last_moment = Some(moment);
    Ok(0)
}
