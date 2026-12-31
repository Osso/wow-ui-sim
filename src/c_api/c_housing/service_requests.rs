//! Requests of the housing windows to the housing service, and their local refusals.
//!
//! Evidence: clean-room answer 508, A1 to A7. The host is the service: it reads
//! `HousingServiceState::requests` and supplies the state that a reply shows.

use super::catalog::HousingCatalogEntryVariantID;
use super::current_house::encode_house_info;
use super::dye_preview::{self, SavedDyes};
use super::layout_rooms::{self, RoomChange};
use super::neighborhood_invites;
use super::neighborhood_roster::{self, RosterChange};
use super::placement;
use super::plot_purchase::{self, PlotDeal};
use super::preview;
use super::room_requests::{self, RoomRequest};
use crate::c_api::c_player_interaction_manager::clear_interaction_type;
use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::lua_api::SimState;
use crate::lua_api::globals::combat_verbs::execute_spell_on_optional_unit;
use crate::lua_api::globals::state_backed_queries::{
    dispatch_event_now, dispatch_named_game_error,
};
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};

/// `Enum.PlayerInteractionType`: CreateGuildNeighborhood, NeighborhoodCharter and
/// OpenNeighborhoodCharterConfirmation.
const CREATE_GUILD_NEIGHBORHOOD: i32 = 74;
const NEIGHBORHOOD_CHARTER: i32 = 75;
const CHARTER_CONFIRMATION: i32 = 77;
/// The client copies at most this many bytes of a name.
const NAME_BYTES: usize = 200;
const NAME_LENGTH: std::ops::RangeInclusive<usize> = 3..=50;
const RETURN_AFTER_VISIT_SPELL: u32 = 1_270_311;
/// `Enum.HousingResult.Success`.
pub(super) const SUCCESS: u8 = 0;
/// `Enum.InvalidPlotScreenshotReason`.
const SCREENSHOT_ALLOWED: f64 = 0.0;
const NO_NEIGHBORHOOD_FOUND: f64 = 3.0;
const NO_ACTIVE_PLAYER: f64 = 4.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HousingRequest {
    CreateGuildNeighborhood(String),
    CreateCharter(String),
    EditCharter(String),
    RenameNeighborhood(String),
    ConfirmCharter,
    /// The target is empty without a different player as target.
    RequestSignature(String),
    SignCharter(String),
    AcceptOwnership(String),
    DeclineOwnership(String),
    DeclineInvitation,
    Travel {
        home: bool,
        neighborhood: String,
        house: String,
        plot: i32,
    },
    LeaveHouse,
    RelinquishHouse(String),
    OwnedHouses {
        player: Option<String>,
        friend: Option<i32>,
        guild_member: bool,
    },
    FriendNeighborhoods(i32),
    InvitePlayer(String),
    CancelInvite(String),
    /// The neighborhood of the open cornerstone.
    PurchasePlot(String),
    MoveHouse {
        neighborhood: String,
        plot: i32,
    },
    /// The plot of the resident.
    EvictPlayer(i32),
    PromoteToManager(String),
    DemoteToResident(String),
    TransferOwnership(String),
    ThemeOfRoom {
        room: String,
        theme: i32,
    },
    WallpaperOfRoom {
        room: String,
        texture: i32,
    },
    DoorType {
        room: String,
        component: i32,
        door_type: i32,
    },
}

#[derive(Clone, Debug)]
pub(super) enum Reply {
    CurrentHouse,
    Characters,
    Invited,
    InviteCancelled(String),
    OpenInvites,
    DyesSaved(SavedDyes),
    DecorPlaced {
        guid: String,
        variant: HousingCatalogEntryVariantID,
    },
    PreviewPromoted(HousingCatalogEntryVariantID),
    Plot(PlotDeal),
    Roster(RosterChange),
    Room(RoomChange),
    RoomComponents(RoomRequest),
}

#[derive(Clone, Debug, Default)]
pub struct HousingServiceState {
    pub requests: Vec<HousingRequest>,
    /// The neighborhood whose ownership another player offers to this one.
    pub ownership_offer: Option<String>,
    /// The players with an open invitation to the neighborhood.
    pub open_invites: Vec<String>,
    /// `Enum.HousingResult` of the replies to plot, roster and room requests; 0 accepts them.
    pub result: u8,
    replies: Vec<Reply>,
}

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

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetHousingServiceResult", supply_result)
}

fn supply_result(state: &mut LuaState) -> LuaResult<u32> {
    let result = i32::from_stack(state, 1)?;
    let result = u8::try_from(result)
        .map_err(|_| runtime_error("SetHousingServiceResult: expected Enum.HousingResult"))?;
    borrow_state_mut(state)?.housing.service.result = result;
    Ok(0)
}

pub(super) fn send(state: &LuaState, request: HousingRequest) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .housing
        .service
        .requests
        .push(request);
    Ok(0)
}

fn name_is_allowed(name: &str) -> bool {
    let copied = &name.as_bytes()[..name.len().min(NAME_BYTES)];
    NAME_LENGTH.contains(&String::from_utf8_lossy(copied).chars().count())
}

fn publish_name_result(state: &mut LuaState, approved: bool) -> LuaResult<()> {
    dispatch_event_now(state, "NEIGHBORHOOD_NAME_VALIDATED", &[Val::Bool(approved)])
}

fn validate_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    publish_name_result(state, name_is_allowed(&name))?;
    Ok(0)
}

fn validate_guild_size(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED: the answer starts as true. UNKNOWN: the rule that can change it.
    let approved = [Val::Bool(true)];
    dispatch_event_now(state, "NEIGHBORHOOD_GUILD_SIZE_VALIDATED", &approved)?;
    Ok(0)
}

fn send_name(state: &mut LuaState, request: fn(String) -> HousingRequest) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    if name_is_allowed(&name) {
        return send(state, request(name));
    }
    publish_name_result(state, false)?;
    Ok(0)
}

pub(super) fn interaction_is_open(state: &LuaState, interaction: i32) -> LuaResult<bool> {
    Ok(borrow_state(state)?
        .active_player_interactions
        .contains(&interaction))
}

/// VERIFIED: creation needs a charter state. INFERRED: it is the open window of that kind.
fn create_guild_neighborhood(state: &mut LuaState) -> LuaResult<u32> {
    if !interaction_is_open(state, CREATE_GUILD_NEIGHBORHOOD)? {
        return Ok(0);
    }
    send_name(state, HousingRequest::CreateGuildNeighborhood)
}

fn create_charter(state: &mut LuaState) -> LuaResult<u32> {
    if !interaction_is_open(state, NEIGHBORHOOD_CHARTER)? {
        return Ok(0);
    }
    send_name(state, HousingRequest::CreateCharter)
}

fn edit_charter(state: &mut LuaState) -> LuaResult<u32> {
    send_name(state, HousingRequest::EditCharter)
}

fn rename_neighborhood(state: &mut LuaState) -> LuaResult<u32> {
    send_name(state, HousingRequest::RenameNeighborhood)
}

fn close_guild_creation(state: &mut LuaState) -> LuaResult<u32> {
    clear_interaction_type(state, CREATE_GUILD_NEIGHBORHOOD)?;
    Ok(0)
}

fn close_charter_creation(state: &mut LuaState) -> LuaResult<u32> {
    clear_interaction_type(state, NEIGHBORHOOD_CHARTER)?;
    Ok(0)
}

fn close_confirmation(state: &mut LuaState) -> LuaResult<u32> {
    clear_interaction_type(state, CHARTER_CONFIRMATION)?;
    Ok(0)
}

fn player_is_present(state: &LuaState) -> LuaResult<bool> {
    Ok(borrow_state(state)?.player.present)
}

fn accept_confirmation(state: &mut LuaState) -> LuaResult<u32> {
    if !player_is_present(state)? {
        return Ok(0);
    }
    send(state, HousingRequest::ConfirmCharter)
}

fn other_player_target(sim: &SimState) -> Option<String> {
    let target = existing_guid_for_unit(sim, "target")?;
    let is_other =
        target.starts_with("Player-") && existing_guid_for_unit(sim, "player")? != target;
    is_other.then_some(target)
}

fn request_signature(state: &mut LuaState) -> LuaResult<u32> {
    if !player_is_present(state)? {
        return Ok(0);
    }
    let target = other_player_target(&*borrow_state(state)?).unwrap_or_default();
    send(state, HousingRequest::RequestSignature(target))
}

fn sign_charter(state: &mut LuaState) -> LuaResult<u32> {
    let owner = String::from_stack(state, 1)?;
    send(state, HousingRequest::SignCharter(owner))
}

fn answer_offer(state: &LuaState, answer: fn(String) -> HousingRequest) -> LuaResult<u32> {
    let offer = borrow_state(state)?.housing.service.ownership_offer.clone();
    match offer {
        Some(neighborhood) => send(state, answer(neighborhood)),
        None => Ok(0),
    }
}

fn accept_ownership(state: &mut LuaState) -> LuaResult<u32> {
    answer_offer(state, HousingRequest::AcceptOwnership)
}

fn decline_ownership(state: &mut LuaState) -> LuaResult<u32> {
    answer_offer(state, HousingRequest::DeclineOwnership)
}

fn decline_invitation(state: &mut LuaState) -> LuaResult<u32> {
    send(state, HousingRequest::DeclineInvitation)
}

fn teleport_home(state: &mut LuaState) -> LuaResult<u32> {
    travel(state, true)
}

fn visit_house(state: &mut LuaState) -> LuaResult<u32> {
    travel(state, false)
}

fn travel(state: &mut LuaState, home: bool) -> LuaResult<u32> {
    let request = HousingRequest::Travel {
        home,
        neighborhood: String::from_stack(state, 1)?,
        house: String::from_stack(state, 2)?,
        plot: i32::from_stack(state, 3)?,
    };
    let refusal = travel_refusal(&*borrow_state(state)?);
    if let Some((number, text)) = refusal {
        dispatch_named_game_error(state, number, text)?;
        return Ok(0);
    }
    send(state, request)
}

fn travel_refusal(sim: &SimState) -> Option<(&'static str, &'static str)> {
    if !sim.player.present {
        Some((
            "LE_GAME_ERR_CANT_DO_THAT_RIGHT_NOW",
            "ERR_CANT_DO_THAT_RIGHT_NOW",
        ))
    } else if sim.player.movement.mounted {
        Some(("LE_GAME_ERR_NOT_WHILE_MOUNTED", "ERR_NOT_WHILE_MOUNTED"))
    } else {
        None
    }
}

fn return_after_visit(state: &mut LuaState) -> LuaResult<u32> {
    execute_spell_on_optional_unit(state, RETURN_AFTER_VISIT_SPELL, None)?;
    Ok(0)
}

fn leave_house(state: &mut LuaState) -> LuaResult<u32> {
    let inside = {
        let sim = borrow_state(state)?;
        sim.housing.inside_owned_house
            || sim.housing.current_housing_area == Some(super::HousingArea::HouseInterior)
    };
    if inside {
        send(state, HousingRequest::LeaveHouse)?;
    }
    Ok(0)
}

pub(super) fn request_reply(state: &LuaState, reply: Reply) -> LuaResult<u32> {
    borrow_state_mut(state)?.housing.service.replies.push(reply);
    Ok(0)
}

fn request_current_house(state: &mut LuaState) -> LuaResult<u32> {
    request_reply(state, Reply::CurrentHouse)
}

fn request_characters(state: &mut LuaState) -> LuaResult<u32> {
    request_reply(state, Reply::Characters)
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
            Reply::DecorPlaced { guid, variant } => placement::complete(state, &guid, &variant)?,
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

/// UNKNOWN: the reply without a current house; the simulator sends none.
fn publish_current_house(state: &mut LuaState) -> LuaResult<()> {
    let info = borrow_state(state)?.housing.current_house_info.clone();
    let Some(info) = info else {
        return Ok(());
    };
    let row = encode_house_info(state, info);
    dispatch_event_now(state, "CURRENT_HOUSE_INFO_RECIEVED", &[row])
}

/// INFERRED: the account has only the current character, and it owns the house.
fn publish_characters(state: &mut LuaState) -> LuaResult<()> {
    let (name, class_id, guid) = {
        let sim = borrow_state(state)?;
        let guid = existing_guid_for_unit(&sim, "player").unwrap_or_default();
        (sim.player.name.clone(), sim.player.class_index, guid)
    };
    let saved_top = state.top;
    let list = create_table(state);
    state.push(list);
    let row = create_table(state);
    set_table_array(state, list, 1, row);
    let name = create_string(state, &name);
    table_set(state, row, "characterName", name);
    table_set(state, row, "classID", Val::Num(f64::from(class_id)));
    // `Enum.HouseOwnerError.None`.
    table_set(state, row, "error", Val::Num(0.0));
    let guid = create_string(state, &guid);
    table_set(state, row, "playerGUID", guid);
    let payload = [list, Val::Num(1.0)];
    let result = dispatch_event_now(state, "PLAYER_CHARACTER_LIST_UPDATED", &payload);
    state.top = saved_top;
    result
}

fn request_houses_of_others(state: &mut LuaState) -> LuaResult<u32> {
    let request = HousingRequest::OwnedHouses {
        player: Option::<String>::from_stack(state, 1)?,
        friend: Option::<i32>::from_stack(state, 2)?,
        guild_member: bool::from_stack(state, 3)?,
    };
    send(state, request)
}

/// VERIFIED: zero without a current house and for a player with one house.
/// INFERRED: the plot value is the plot cost of the house.
fn refund_amount(state: &mut LuaState) -> LuaResult<u32> {
    let amount = {
        let sim = borrow_state(state)?;
        let house = sim.housing.current_house_info.as_ref();
        house
            .filter(|_| sim.housing.owned_houses.len() > 1)
            .and_then(|house| house.plot_cost)
            .unwrap_or(0.0)
    };
    state.push(Val::Num(amount));
    Ok(1)
}

/// The simulator has no camera, so the reasons OutOfBounds and Facing do not occur.
fn screenshot_reason(state: &mut LuaState) -> LuaResult<u32> {
    let plot = i32::from_stack(state, 1)?;
    let reason = {
        let sim = borrow_state(state)?;
        if !sim.player.present {
            NO_ACTIVE_PLAYER
        } else if sim.housing.neighborhood.has_plot(plot) {
            SCREENSHOT_ALLOWED
        } else {
            NO_NEIGHBORHOOD_FOUND
        }
    };
    state.push(Val::Num(reason));
    Ok(1)
}

fn search_friend_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let friend = borrow_state(state)?
        .bnet_friends
        .iter()
        .find(|friend| {
            friend.battle_tag.eq_ignore_ascii_case(&name)
                || friend.account_name.eq_ignore_ascii_case(&name)
        })
        .map(|friend| friend.bnet_account_id);
    push_friend_search(state, friend)
}

fn search_friend_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let friend = borrow_state(state)?
        .bnet_friends
        .iter()
        .find(|friend| friend.bnet_account_id == id)
        .map(|friend| friend.bnet_account_id);
    push_friend_search(state, friend)
}

fn push_friend_search(state: &mut LuaState, friend: Option<i32>) -> LuaResult<u32> {
    if let Some(id) = friend {
        send(state, HousingRequest::FriendNeighborhoods(id))?;
    }
    state.push(Val::Bool(friend.is_some()));
    Ok(1)
}

fn relinquish_house(state: &mut LuaState) -> LuaResult<u32> {
    let house = String::from_stack(state, 1)?;
    send(state, HousingRequest::RelinquishHouse(house))
}
