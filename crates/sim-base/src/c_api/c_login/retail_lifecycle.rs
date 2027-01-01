use crate::c_api::c_character_creation::classic_glue::LIST_EVENT;

use super::LoginState;

/// The last event of a list retrieval.
pub const LIST_RESULT_EVENT: &str = "CHARACTER_LIST_RETRIEVAL_RESULT";

#[derive(Debug, Default)]
pub struct RetailGlueState {
    pub login_cancellation_recorded: bool,
    pub disconnect_state_is_authoritative: bool,
    pub login_error: Option<String>,
    /// Empty offline state. R88aa proves the 0/1 transitions, not startup timing.
    pub character_list_completion_state: i32,
    /// A list request is out and its result is not handled yet (answer 465).
    pub character_list_requested: bool,
}

pub fn mark_character_list_pending(login: &mut LoginState) {
    login.retail_glue.character_list_completion_state = 0;
}

/// The request goes out, before `CHARACTER_LIST_RETRIEVING`.
pub fn send_character_list_request(login: &mut LoginState) {
    login.retail_glue.character_list_requested = true;
}

/// The state change that comes before each event of a list result: the list is complete before
/// `CHARACTER_LIST_UPDATE`, and the request ends after it, before the result event
/// (VERIFIED PTR; order VERIFIED Retail and Forever; INFERRED Classic; answers 370 and 465).
pub fn apply_list_event(login: &mut LoginState, event: &str) {
    match event {
        LIST_EVENT => complete_character_list(login),
        LIST_RESULT_EVENT => login.retail_glue.character_list_requested = false,
        _ => {}
    }
}

fn complete_character_list(login: &mut LoginState) {
    login.retail_glue.character_list_completion_state = 0;
    login.retail_glue.character_list_completion_state = 1;
}
