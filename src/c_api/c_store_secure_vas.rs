//! StoreSecure VAS lookups and operations, VERIFIED on Retail.

use sim_social::c_api::c_store_secure_vas::CLASSIC_MEMBERS;
pub(super) use sim_social::c_api::c_store_secure_vas::pending_error;
mod completion;
mod lookups;
mod purchase;
mod requests;
pub(super) mod shop_queries;

use super::c_store_glue::{Member, publish_namespace};
use crate::client_profile::ACTIVE;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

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

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    publish_namespace(state, "C_StoreSecure", MEMBERS)?;
    let own = if ACTIVE.shares_retail_12_api() {
        MODERN_MEMBERS
    } else {
        CLASSIC_MEMBERS
    };
    publish_namespace(state, "C_StoreSecure", own)
}
