use super::dye_preview;
use super::layout_rooms;
use super::neighborhood_invites;
use super::neighborhood_roster;
use super::placement;
use super::plot_purchase;
use super::preview;
use super::room_requests;
use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::combat_verbs::execute_spell_on_optional_unit;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::RustFn;
use rilua::vm::state::LuaState;
pub use sim_base::c_api::c_housing::service_requests::HousingRequest;
pub use sim_base::c_api::c_housing::service_requests::HousingServiceState;
pub(super) use sim_base::c_api::c_housing::service_requests::Reply;
use sim_housing::c_api::c_housing::service_requests::RETURN_AFTER_VISIT_SPELL;
pub(super) use sim_housing::c_api::c_housing::service_requests::SUCCESS;
use sim_housing::c_api::c_housing::service_requests::accept_confirmation;
use sim_housing::c_api::c_housing::service_requests::accept_ownership;
use sim_housing::c_api::c_housing::service_requests::close_charter_creation;
use sim_housing::c_api::c_housing::service_requests::close_confirmation;
use sim_housing::c_api::c_housing::service_requests::close_guild_creation;
use sim_housing::c_api::c_housing::service_requests::create_charter;
use sim_housing::c_api::c_housing::service_requests::create_guild_neighborhood;
use sim_housing::c_api::c_housing::service_requests::decline_invitation;
use sim_housing::c_api::c_housing::service_requests::decline_ownership;
use sim_housing::c_api::c_housing::service_requests::edit_charter;
use sim_housing::c_api::c_housing::service_requests::leave_house;
use sim_housing::c_api::c_housing::service_requests::publish_characters;
use sim_housing::c_api::c_housing::service_requests::publish_current_house;
use sim_housing::c_api::c_housing::service_requests::refund_amount;
use sim_housing::c_api::c_housing::service_requests::relinquish_house;
use sim_housing::c_api::c_housing::service_requests::rename_neighborhood;
use sim_housing::c_api::c_housing::service_requests::request_characters;
use sim_housing::c_api::c_housing::service_requests::request_current_house;
use sim_housing::c_api::c_housing::service_requests::request_houses_of_others;
use sim_housing::c_api::c_housing::service_requests::request_signature;
use sim_housing::c_api::c_housing::service_requests::screenshot_reason;
use sim_housing::c_api::c_housing::service_requests::search_friend_by_id;
use sim_housing::c_api::c_housing::service_requests::search_friend_by_name;
use sim_housing::c_api::c_housing::service_requests::sign_charter;
use sim_housing::c_api::c_housing::service_requests::teleport_home;
use sim_housing::c_api::c_housing::service_requests::validate_guild_size;
use sim_housing::c_api::c_housing::service_requests::validate_name;
use sim_housing::c_api::c_housing::service_requests::visit_house;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: &[(&str, RustFn)] = &[
        ("ValidateNeighborhoodName", validate_name),
        ("ValidateCreateGuildNeighborhoodSize", validate_guild_size),
        ("CreateGuildNeighborhood", create_guild_neighborhood),
        ("CreateNeighborhoodCharter", create_charter),
        ("EditNeighborhoodCharter", edit_charter),
        ("TryRenameNeighborhood", rename_neighborhood),
        ("OnCreateGuildNeighborhoodClosed", close_guild_creation),
        ("OnCreateCharterNeighborhoodClosed", close_charter_creation),
        ("OnCharterConfirmationClosed", close_confirmation),
        ("OnCharterConfirmationAccepted", accept_confirmation),
        ("OnRequestSignatureClicked", request_signature),
        ("OnSignCharterClicked", sign_charter),
        ("AcceptNeighborhoodOwnership", accept_ownership),
        ("DeclineNeighborhoodOwnership", decline_ownership),
        (
            "HouseFinderDeclineNeighborhoodInvitation",
            decline_invitation,
        ),
        ("TeleportHome", teleport_home),
        ("VisitHouse", visit_house),
        ("ReturnAfterVisitingHouse", return_after_visit),
        ("LeaveHouse", leave_house),
        ("RequestCurrentHouseInfo", request_current_house),
        ("RequestPlayerCharacterList", request_characters),
        ("GetOthersOwnedHouses", request_houses_of_others),
        ("GetCurrentHouseRefundAmount", refund_amount),
        ("CanTakeReportScreenshot", screenshot_reason),
        ("SearchBNetFriendNeighborhoods", search_friend_by_name),
        ("SearchBNetFriendNeighborhoodsByID", search_friend_by_id),
        ("RelinquishHouse", relinquish_house),
    ];
    let housing = ensure_namespace(state, "C_Housing")?;
    for &(name, function) in functions {
        table_set_rust_fn_static(state, housing, name, function)?;
    }
    Ok(())
}

fn return_after_visit(state: &mut LuaState) -> LuaResult<u32> {
    execute_spell_on_optional_unit(state, RETURN_AFTER_VISIT_SPELL, None)?;
    Ok(0)
}

/// Send the replies to the requests before this call. A request of a listener waits.
pub(crate) fn deliver_replies(state: &mut LuaState) -> LuaResult<()> {
    let (replies, result) = {
        let mut sim = borrow_state_mut(state)?;
        let service = &mut sim.housing.service;
        (std::mem::take(&mut service.replies), service.result)
    };
    let accepted = result == SUCCESS;
    for reply in replies {
        match reply {
            Reply::CurrentHouse => publish_current_house(state)?,
            Reply::Characters => publish_characters(state)?,
            Reply::Invited => neighborhood_invites::publish_invited(state)?,
            Reply::InviteCancelled(name) => neighborhood_invites::publish_cancelled(state, &name)?,
            Reply::OpenInvites => neighborhood_invites::publish_open(state)?,
            Reply::PreviewPromoted(variant) => preview::publish_promotion(state, &variant)?,
            Reply::DecorPlaced(variant) => placement::complete(state, &variant)?,
            Reply::Plot(deal) => plot_purchase::complete(state, deal, accepted)?,
            Reply::Roster(change) if accepted => neighborhood_roster::complete(state, change)?,
            Reply::Room(change) if accepted => layout_rooms::complete(state, change)?,
            Reply::RoomComponents(request) => room_requests::complete(state, request, result)?,
            Reply::Roster(_) | Reply::Room(_) => {}
            Reply::DyesSaved(saved) => dye_preview::complete_save(state, &saved)?,
        }
    }
    Ok(())
}
