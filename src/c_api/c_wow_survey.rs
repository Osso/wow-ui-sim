//! `C_WowSurvey` — documented in `WowSurveyDocumentation.lua`
//! (Namespace `C_WowSurvey`, Environment "All").
//!
//! Consumers: `Blizzard_ProfessionsFrame.lua:489` calls
//! `TriggerSurveyServe(Enum.SurveyDeliveryMoment.ProfessionTable)` from
//! `ProfessionsMixin:OnHide`, and the `WOW_SURVEY` popup's first button calls
//! `OpenSurvey()` (`Blizzard_WowSurveyUI.lua:12`).
//!
//! VERIFIED (clean-room retail-ui87 Q1): retained native text shows no
//! client-side `SURVEY_DELIVERED` dispatch — only a conditional packet submit
//! behind limit/connection/value guards — so neither function fires that
//! event here. `TriggerSurveyServe` records its delivery moment in sim
//! state; `OpenSurvey` records the open. Native delivery timing remains
//! UNKNOWN.

use crate::c_api::ensure_namespace;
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
    // buffered pending survey text in the admitted bytes and raises only a
    // pre-existing pending Lua error; no `SURVEY_DELIVERED` dispatch is
    // shown. Normal-path return is UNKNOWN; zero results here.
    borrow_state_mut(state)?.wow_survey_opens += 1;
    Ok(0)
}

fn trigger_survey_serve(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (clean-room retail-ui87 Q1a/b): retained text shows the
    // throttle/count state update and a conditional packet submit only —
    // no `SURVEY_DELIVERED` dispatch. UNKNOWN: nil-argument behavior (the
    // reader helper contract is UNKNOWN); this keeps the strict
    // required-integer read, which errors on nil, as a labeled guess.
    let moment = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?.wow_survey_last_moment = Some(moment);
    Ok(0)
}
