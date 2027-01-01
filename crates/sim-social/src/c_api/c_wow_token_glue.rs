//! `C_WowTokenGlue`: token queries of the glue screens (clean room answer 370).
//!
//! VERIFIED (Retail, PTR, Forever, Mists): four members without arguments, absent in the
//! game, also in the secure environment (INFERRED for PTR). INFERRED for Era and Anniversary: the
//! stock `AccountReactivate.lua` of their glue screens calls the same members. Without a server no event
//! follows a request; the host supplies the answer.

use crate::c_api::c_store_glue::{Member, publish_namespace};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::security::set_secure_env_key_state;
use crate::lua_api::methods::borrow_state;
use crate::screen::ScreenKind;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const NAMESPACE: &str = "C_WowTokenGlue";
const MEMBERS: &[Member] = &[
    ("CanVeteranBuy", can_veteran_buy),
    ("CheckVeteranTokenEligibility", check_veteran_eligibility),
    ("GetAccountRemainingGoldAmount", account_remaining_gold),
    ("GetTokenCount", token_count),
];

pub fn update_screen_registration(state: &mut LuaState, screen: ScreenKind) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    if screen.is_glue() {
        return publish_namespace(state, NAMESPACE, MEMBERS);
    }
    LuaApiMut::set_global_val(state, NAMESPACE, Val::Nil)?;
    set_secure_env_key_state(state, NAMESPACE, Val::Nil)
}

fn can_veteran_buy(state: &mut LuaState) -> LuaResult<u32> {
    let can_buy = borrow_state(state)?.wow_token.can_veteran_buy;
    state.push(Val::Bool(can_buy));
    Ok(1)
}

fn check_veteran_eligibility(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn account_remaining_gold(state: &mut LuaState) -> LuaResult<u32> {
    let gold = borrow_state(state)?.wow_token.account_remaining_gold;
    state.push(Val::Num(gold as f64));
    Ok(1)
}

fn token_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.wow_token.owned_token_count;
    state.push(Val::Num(f64::from(count)));
    Ok(1)
}
