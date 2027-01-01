//! StoreSecure VAS lookups and operations, VERIFIED on Retail.

mod completion;
mod lookups;
mod purchase;
mod requests;
pub(super) mod shop_queries;

use super::c_store_glue::{Member, publish_namespace};
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::borrow_state_mut;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};

pub(super) const INVALID_ARGUMENT: &str = "invalid argument";

const MEMBERS: &[Member] = &[
    ("GetRealmList", lookups::get_realm_list),
    ("GetVASRealmList", lookups::get_vas_realm_list),
    ("GetCharactersForRealm", lookups::get_characters_for_realm),
    (
        "GetCharacterInfoByGUID",
        lookups::get_character_info_by_guid,
    ),
    (
        "GetWoWAccountGUIDFromName",
        lookups::get_wow_account_guid_from_name,
    ),
    ("GetBnetTransferInfo", lookups::get_bnet_transfer_info),
    (
        "GetEligibleRacesForVASService",
        lookups::get_eligible_races_for_vas_service,
    ),
    ("GetVasServiceType", lookups::get_vas_service_type),
    ("ValidateBnetTransfer", requests::validate_bnet_transfer),
    ("GetConfirmationInfo", purchase::get_confirmation_info),
    ("GetUnrevokedBoostInfo", purchase::get_unrevoked_boost_info),
    ("PurchaseProduct", purchase::purchase_product),
    ("PurchaseProductConfirm", purchase::purchase_product_confirm),
    ("PurchaseVASProduct", purchase::purchase_vas_product),
    ("GetVASCompletionInfo", completion::get_completion_info),
    ("GetFailureInfo", completion::get_failure_info),
    ("AckFailure", completion::ack_failure),
];

/// Absent on Mists (VERIFIED, answer 148).
const MODERN_MEMBERS: &[Member] = &[
    (
        "GetVASGuildMasterInfoForCharacterByGUID",
        lookups::get_guild_master_info_for_character,
    ),
    (
        "RequestRealmGuildMasterInfo",
        requests::request_realm_guild_master_info,
    ),
    ("OpenNydusLink", purchase::open_nydus_link),
    (
        "ClearPreGeneratedExternalTransactionID",
        completion::clear_external_transaction_id,
    ),
];

/// Only the Classic clients have these (VERIFIED Mists, answer 148).
const CLASSIC_MEMBERS: &[Member] = &[
    (
        "GetCurrentRealmCategory",
        lookups::get_current_realm_category,
    ),
    (
        "GetCurrentRealmContentSet",
        lookups::get_current_realm_content_set,
    ),
];

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    publish_namespace(state, "C_StoreSecure", MEMBERS)?;
    let own = if ACTIVE.shares_retail_12_api() {
        MODERN_MEMBERS
    } else {
        CLASSIC_MEMBERS
    };
    publish_namespace(state, "C_StoreSecure", own)
}

pub(super) fn pending_error(state: &mut LuaState, method: &str) -> LuaResult<()> {
    let message = borrow_state_mut(state)?.store_glue.pending_error.take();
    if let Some(message) = message {
        return Err(runtime_error(format!("{method}(): {message}")));
    }
    Ok(())
}
