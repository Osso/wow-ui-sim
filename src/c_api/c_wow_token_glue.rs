use crate::c_api::c_wow_token_public::TOKEN_RESULT_SUCCESS;
use crate::lua_api::WowLuaEnv;
use rilua::Val;
pub(crate) use sim_social::c_api::c_wow_token_glue::update_screen_registration;

/// The server's answer to `CheckVeteranTokenEligibility`. The gold amount is stored for
/// each result, and both values are set before the event.
pub fn answer_veteran_eligibility(
    env: &WowLuaEnv,
    result: i32,
    remaining_gold: u64,
) -> crate::Result<()> {
    let result = f64::from(result);
    {
        let token = &mut env.state().borrow_mut().wow_token;
        token.can_veteran_buy = result == TOKEN_RESULT_SUCCESS;
        token.account_remaining_gold = remaining_gold;
    }
    env.fire_event_with_args("TOKEN_CAN_VETERAN_BUY_UPDATE", &[Val::Num(result)])
}
