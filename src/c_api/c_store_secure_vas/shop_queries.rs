//! Three store lookups and one request that more clients than Retail have (clean room answer 434).
//!
//! `GetVASGuildFollowInfoForCharacterByGUID` and `RequestCharacterGuildFollowInfo`: Retail, PTR and
//! Forever; Mists does not have them. The arguments of the request on Forever are VERIFIED (usage
//! text, answer 424); that it only submits, without an event, is INFERRED from Retail.
//! `HasProductType` and `IsVASEligibleCharacterGUID`: also Mists. The publication in both
//! environments is VERIFIED for Retail, Forever and Mists, and INFERRED for PTR. There is no
//! evidence for Wrath, Era and Anniversary.
//!
//! A tainted call of a lookup gives no values and does not check the arguments. The client then
//! runs a report routine; its visible effect is UNKNOWN, so there is none here.

use super::lookups::{guid_matches, set_bool, set_optional_text};
use super::requests::request_character_guild_follow_info;
use crate::c_api::c_store_glue::{self, Member, publish_namespace};
use crate::c_api::helpers::{bad_argument, lua_text_bytes, require_untainted_value};
use crate::c_api::number_argument::{NumberKind, number_or_reason};
use crate::c_api::store_guid::Outcome;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::stdlib_arguments::usage_error;
use crate::lua_api::methods::{borrow_state, create_table};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const FOLLOW_USAGE: &str =
    "Usage: local guildFollowInfo = C_StoreSecure.GetVASGuildFollowInfoForCharacterByGUID(guid)";
const PRODUCT_TYPE_USAGE: &str =
    "Usage: local isInShop = C_StoreSecure.HasProductType(productTypeID)";
const ELIGIBLE_USAGE: &str =
    "Usage: local isEligible = C_StoreSecure.IsVASEligibleCharacterGUID(guid)";

const GUILD_FOLLOW_MEMBERS: &[Member] = &[
    (
        "GetVASGuildFollowInfoForCharacterByGUID",
        get_guild_follow_info,
    ),
    (
        "RequestCharacterGuildFollowInfo",
        request_character_guild_follow_info,
    ),
];
const MEMBERS: &[Member] = &[
    ("HasProductType", has_product_type),
    ("IsVASEligibleCharacterGUID", is_eligible_character),
];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let has_follow_info = ACTIVE.shares_retail_12_api();
    if has_follow_info {
        publish_namespace(state, "C_StoreSecure", GUILD_FOLLOW_MEMBERS)?;
    }
    if has_follow_info || ACTIVE == ClientProfile::Mists {
        publish_namespace(state, "C_StoreSecure", MEMBERS)?;
    }
    Ok(())
}

fn get_guild_follow_info(state: &mut LuaState) -> LuaResult<u32> {
    if !rilua::api::state_is_secure(state) {
        return Ok(0);
    }
    // The client names no function in this error and gives no position.
    let guid = read_guid(state, FOLLOW_USAGE).map_err(|reason| bad_argument(1, "?", &reason))?;
    let info = borrow_state(state)?
        .store_glue
        .store_secure
        .vas
        .guild_follow_info
        .iter()
        .find(|entry| guid_matches(&guid, &entry.guid))
        .cloned();
    let Some(info) = info else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let table = create_table(state);
    state.push(table);
    set_optional_text(
        state,
        table,
        "transferredRealm",
        info.transferred_realm.as_deref(),
    );
    set_bool(state, table, "factionChanged", info.faction_changed);
    Ok(1)
}

fn has_product_type(state: &mut LuaState) -> LuaResult<u32> {
    if !rilua::api::state_is_secure(state) {
        return Ok(0);
    }
    let product_type = number_or_reason(state, 1, NumberKind::Int32, PRODUCT_TYPE_USAGE)
        .map_err(|reason| usage_error(state, 1, &reason))?;
    let found = borrow_state(state)?
        .store_glue
        .store_secure
        .has_product_type(product_type.trunc() as i64);
    state.push(Val::Bool(found));
    Ok(1)
}

fn is_eligible_character(state: &mut LuaState) -> LuaResult<u32> {
    if !rilua::api::state_is_secure(state) {
        return Ok(0);
    }
    let guid = read_guid(state, ELIGIBLE_USAGE).map_err(|reason| usage_error(state, 1, &reason))?;
    let eligible = borrow_state(state)?
        .store_glue
        .store_secure
        .vas
        .eligible_character_guids
        .iter()
        .any(|entry| guid_matches(&guid, entry));
    state.push(Val::Bool(eligible));
    Ok(1)
}

/// The GUID of argument 1, or the text of its argument error. The client can have its own error
/// for a text that is no GUID (INFERRED, text UNKNOWN); here such a text matches no entry.
fn read_guid(state: &LuaState, usage: &str) -> Result<Outcome, String> {
    let (value, _) = require_untainted_value(state, 1, usage)?;
    let bytes = lua_text_bytes(state, value).ok_or_else(|| usage.to_owned())?;
    let sim = borrow_state(state).map_err(|error| error.to_string())?;
    Ok(sim.store_glue.resolve_guid(&bytes))
}
