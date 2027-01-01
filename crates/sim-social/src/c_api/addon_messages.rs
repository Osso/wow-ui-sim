//! Outbound intent records of addon messages. Acceptance is local simulator policy, not
//! network delivery or native throttling. See docs/specs/addon-messages.md.

#[cfg(modern_retail_api)]
use sim_base::c_api::addon_messages::CHAT_BYTE_LIMIT;
#[cfg(modern_retail_api)]
use sim_base::c_api::addon_messages::INVALID_MESSAGE;
#[cfg(modern_retail_api)]
use sim_base::c_api::addon_messages::INVALID_PREFIX;
#[cfg(modern_retail_api)]
use sim_base::c_api::addon_messages::SUCCESS;
#[cfg(modern_retail_api)]
use sim_base::c_api::addon_messages::append_record;
#[cfg(modern_retail_api)]
use sim_base::c_api::addon_messages::push_result;
#[cfg(modern_retail_api)]
use sim_base::c_api::addon_messages::validate_chat_routing;
#[cfg(modern_retail_api)]
pub mod commentator;

#[cfg(modern_retail_api)]
use super::ensure_namespace;
#[cfg(modern_retail_api)]
use crate::lua_api::SimState;
#[cfg(modern_retail_api)]
use crate::lua_api::methods::borrow_state;
#[cfg(modern_retail_api)]
use crate::lua_bridge::stack_val;
#[cfg(modern_retail_api)]
use crate::lua_bridge::table_set_rust_fn_static;
#[cfg(modern_retail_api)]
use rilua::LuaResult;
#[cfg(modern_retail_api)]
use rilua::Val;
#[cfg(modern_retail_api)]
use rilua::vm::state::LuaState;
