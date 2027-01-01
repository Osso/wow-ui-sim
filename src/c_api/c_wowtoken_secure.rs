//! C_WowTokenSecure — token purchase and redemption.

use sim_social::c_api::c_wowtoken_secure::WOWTOKEN_SECURE_FUNCTIONS;
use sim_social::c_api::c_wowtoken_secure::valid_redemption_types;
use sim_social::c_api::c_wowtoken_secure::wowtoken_state_table;
mod retail;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

use crate::c_api::ensure_global_table;
pub use crate::lua_api::state_types::wow_token::{
    TokenAuctionDecision, TokenAuctionQuote, TokenAuctionSide,
};

pub fn register_c_wowtoken_secure(state: &mut LuaState) -> LuaResult<()> {
    wowtoken_state_table(state);
    let t = ensure_global_table(state, "C_WowTokenSecure");
    let Val::Table(t_ref) = t else {
        unreachable!("C_WowTokenSecure must be a table");
    };
    let retail = crate::client_profile::is_active_retail_12_1_5();
    for (name, func) in WOWTOKEN_SECURE_FUNCTIONS {
        if !retail || !retail::models_member(name) {
            table_set_rust_fn_static(state, t_ref, name, *func)?;
        }
    }
    if retail {
        return retail::register(state);
    }
    // wowless lists no such name for Wrath.
    if ACTIVE != ClientProfile::Wrath {
        table_set_rust_fn_static(
            state,
            t_ref,
            "GetValidRedemptionTypes",
            valid_redemption_types,
        )?;
    }
    Ok(())
}
