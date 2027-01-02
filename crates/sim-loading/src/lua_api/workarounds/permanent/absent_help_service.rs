//! Old globals of the help tickets and the ticket survey, on Retail, PTR and Forever.
//!
//! Evidence: clean-room answer 651a. The simulator has no help service: every feature flag is off
//! and no survey is there, so nothing can read a stored rank or comment. The calls only check their
//! arguments. The usage texts are INFERRED, except that of `GMRequestPlayerInfo`.

use crate::c_api::helpers::{checked, push_false, usage_number, usage_text};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val, runtime_error};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

const SURVEY_QUESTIONS: std::ops::RangeInclusive<f64> = 1.0..=15.0;

const FUNCTIONS: &[(&str, RustFn)] = &[
    ("DeleteGMTicket", checked::<()>),
    ("GMResponseResolve", checked::<()>),
    ("GetGMTicket", checked::<()>),
    ("GMEuropaBugsEnabled", push_false::<()>),
    ("GMEuropaComplaintsEnabled", push_false::<()>),
    ("GMEuropaSuggestionsEnabled", push_false::<()>),
    ("GMEuropaTicketsEnabled", push_false::<()>),
    ("GMItemRestorationButtonEnabled", push_false::<()>),
    ("GMQuickTicketSystemEnabled", push_false::<()>),
    ("GMQuickTicketSystemThrottled", push_false::<()>),
    ("GMReportLag", report_lag),
    ("GMRequestPlayerInfo", request_player_info),
    ("GMSurveyAnswer", survey_answer),
    ("GMSurveyAnswerSubmit", submit_survey_answer),
    ("GMSurveyCommentSubmit", submit_survey_comment),
    ("GMSurveyNumAnswers", survey_answer_count),
    ("GMSurveyQuestion", survey_question),
    ("GMSurveySubmit", checked::<()>),
];

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    FUNCTIONS
        .iter()
        .try_for_each(|&(name, function)| LuaApiMut::register_function(lua, name, function))
}

fn report_lag(state: &mut LuaState) -> LuaResult<u32> {
    usage_number(state, 1, "Usage: GMReportLag(lagType)")?;
    Ok(0)
}

/// Only a game master may ask.
fn request_player_info(state: &mut LuaState) -> LuaResult<u32> {
    String::from_stack(state, 1)
        .map_err(|_| plain_usage_error(state, "Usage: GMRequestPlayerInfo(playerName)"))?;
    Err(runtime_error("Access Denied"))
}

fn survey_question(state: &mut LuaState) -> LuaResult<u32> {
    usage_number(state, 1, "Usage: GMSurveyQuestion(questionIndex)")?;
    state.push(Val::Nil);
    Ok(1)
}

fn survey_answer(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: GMSurveyAnswer(questionIndex, answerIndex)";
    usage_number(state, 1, USAGE)?;
    usage_number(state, 2, USAGE)?;
    state.push(Val::Nil);
    Ok(1)
}

fn survey_answer_count(state: &mut LuaState) -> LuaResult<u32> {
    usage_number(state, 1, "Usage: GMSurveyNumAnswers(questionIndex)")?;
    state.push(Val::Num(0.0));
    Ok(1)
}

fn submit_survey_answer(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: GMSurveyAnswerSubmit(question, rank, comment)";
    let question = usage_number(state, 1, USAGE)?;
    usage_number(state, 2, USAGE)?;
    usage_text(state, 3, USAGE)?;
    if !SURVEY_QUESTIONS.contains(&question) {
        return Err(runtime_error("GMSurveyAnswerSubmit: question out of range"));
    }
    Ok(0)
}

fn submit_survey_comment(state: &mut LuaState) -> LuaResult<u32> {
    usage_text(state, 1, "Usage: GMSurveyCommentSubmit(comment)")?;
    Ok(0)
}
