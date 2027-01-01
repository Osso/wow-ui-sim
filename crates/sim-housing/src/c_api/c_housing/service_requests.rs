use super::current_house::encode_house_info;
use crate::c_api::c_player_interaction_manager::clear_interaction_type;
use crate::c_api::helpers::set_table_array;
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::{
    dispatch_event_now, dispatch_named_game_error,
};
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::FromStack;
use crate::lua_bridge::TableBuilder;
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::state::LuaState;
pub use sim_base::c_api::c_housing::service_requests::HousingRequest;
pub(super) use sim_base::c_api::c_housing::service_requests::Reply;

/// `Enum.PlayerInteractionType`: CreateGuildNeighborhood, NeighborhoodCharter and
/// OpenNeighborhoodCharterConfirmation.
const CREATE_GUILD_NEIGHBORHOOD: i32 = 74;
const NEIGHBORHOOD_CHARTER: i32 = 75;
const CHARTER_CONFIRMATION: i32 = 77;
/// The client copies at most this many bytes of a name.
const NAME_BYTES: usize = 200;
const NAME_LENGTH: std::ops::RangeInclusive<usize> = 3..=50;
pub const RETURN_AFTER_VISIT_SPELL: u32 = 1_270_311;
/// `Enum.HousingResult.Success`.
pub const SUCCESS: u8 = 0;
/// `Enum.InvalidPlotScreenshotReason`.
const SCREENSHOT_ALLOWED: f64 = 0.0;
const NO_NEIGHBORHOOD_FOUND: f64 = 3.0;
const NO_ACTIVE_PLAYER: f64 = 4.0;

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

pub fn validate_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    publish_name_result(state, name_is_allowed(&name))?;
    Ok(0)
}

pub fn validate_guild_size(state: &mut LuaState) -> LuaResult<u32> {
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
pub fn create_guild_neighborhood(state: &mut LuaState) -> LuaResult<u32> {
    if !interaction_is_open(state, CREATE_GUILD_NEIGHBORHOOD)? {
        return Ok(0);
    }
    send_name(state, HousingRequest::CreateGuildNeighborhood)
}

pub fn create_charter(state: &mut LuaState) -> LuaResult<u32> {
    if !interaction_is_open(state, NEIGHBORHOOD_CHARTER)? {
        return Ok(0);
    }
    send_name(state, HousingRequest::CreateCharter)
}

pub fn edit_charter(state: &mut LuaState) -> LuaResult<u32> {
    send_name(state, HousingRequest::EditCharter)
}

pub fn rename_neighborhood(state: &mut LuaState) -> LuaResult<u32> {
    send_name(state, HousingRequest::RenameNeighborhood)
}

pub fn close_guild_creation(state: &mut LuaState) -> LuaResult<u32> {
    clear_interaction_type(state, CREATE_GUILD_NEIGHBORHOOD)?;
    Ok(0)
}

pub fn close_charter_creation(state: &mut LuaState) -> LuaResult<u32> {
    clear_interaction_type(state, NEIGHBORHOOD_CHARTER)?;
    Ok(0)
}

pub fn close_confirmation(state: &mut LuaState) -> LuaResult<u32> {
    clear_interaction_type(state, CHARTER_CONFIRMATION)?;
    Ok(0)
}

fn player_is_present(state: &LuaState) -> LuaResult<bool> {
    Ok(borrow_state(state)?.player.present)
}

pub fn accept_confirmation(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn request_signature(state: &mut LuaState) -> LuaResult<u32> {
    if !player_is_present(state)? {
        return Ok(0);
    }
    let target = other_player_target(&*borrow_state(state)?).unwrap_or_default();
    send(state, HousingRequest::RequestSignature(target))
}

pub fn sign_charter(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn accept_ownership(state: &mut LuaState) -> LuaResult<u32> {
    answer_offer(state, HousingRequest::AcceptOwnership)
}

pub fn decline_ownership(state: &mut LuaState) -> LuaResult<u32> {
    answer_offer(state, HousingRequest::DeclineOwnership)
}

pub fn decline_invitation(state: &mut LuaState) -> LuaResult<u32> {
    send(state, HousingRequest::DeclineInvitation)
}

pub fn teleport_home(state: &mut LuaState) -> LuaResult<u32> {
    travel(state, true)
}

pub fn visit_house(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn leave_house(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn request_current_house(state: &mut LuaState) -> LuaResult<u32> {
    request_reply(state, Reply::CurrentHouse)
}

pub fn request_characters(state: &mut LuaState) -> LuaResult<u32> {
    request_reply(state, Reply::Characters)
}

/// UNKNOWN: the reply without a current house; the simulator sends none.
pub fn publish_current_house(state: &mut LuaState) -> LuaResult<()> {
    let info = borrow_state(state)?.housing.current_house_info.clone();
    let Some(info) = info else {
        return Ok(());
    };
    let row = encode_house_info(state, info);
    dispatch_event_now(state, "CURRENT_HOUSE_INFO_RECIEVED", &[row])
}

/// INFERRED: the account has only the current character, and it owns the house.
pub fn publish_characters(state: &mut LuaState) -> LuaResult<()> {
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

pub fn request_houses_of_others(state: &mut LuaState) -> LuaResult<u32> {
    let request = HousingRequest::OwnedHouses {
        player: Option::<String>::from_stack(state, 1)?,
        friend: Option::<i32>::from_stack(state, 2)?,
        guild_member: bool::from_stack(state, 3)?,
    };
    send(state, request)
}

/// VERIFIED: zero without a current house and for a player with one house.
/// INFERRED: the plot value is the plot cost of the house.
pub fn refund_amount(state: &mut LuaState) -> LuaResult<u32> {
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
pub fn screenshot_reason(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn search_friend_by_name(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn search_friend_by_id(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn relinquish_house(state: &mut LuaState) -> LuaResult<u32> {
    let house = String::from_stack(state, 1)?;
    send(state, HousingRequest::RelinquishHouse(house))
}
