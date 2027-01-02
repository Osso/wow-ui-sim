//! Local registrar quote and receipt of a named, owned charter.
use crate::c_api::item_location::ItemSlot;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::guild_verbs::found_guild;
use crate::lua_api::globals::real::interaction_dialogs::petition::{Petition, show_petition};
#[cfg(feature = "client-wrath")]
use crate::lua_api::globals::real::wrath_arena_teams::charter;
use crate::lua_api::globals::state_backed_queries::{
    dispatch_event_now, dispatch_named_game_error,
};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, val_to_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::channel_verbs::publish_system_line;
use sim_inventory::BagItem;

// INFERRED for both current profiles from the Blizzard game manuals:
// Retail Game Manual p.140, Classic Game Manual p.147. Current native quote UNKNOWN.
const CHARTER_COST_COPPER: i64 = 1000;
// INFERRED for the pinned profiles from the historical Guild Charter item 5863.
// See docs/specs/retail-visible-ui-17.md for evidence and limits.
const CHARTER_ITEM_ID: u32 = 5863;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "GetGuildCharterCost", quote)?;
    table_set_rust_fn_static(state, state.global, "BuyGuildCharter", purchase)
}

/// VERIFIED (clean-room answer 458): the client looks for a charter in the bags and needs no open
/// registrar. INFERRED: the answer of the server to the request. A charter that the host put in the
/// bags has no name, and its request has no answer.
pub(crate) fn turn_in(state: &mut LuaState) -> LuaResult<u32> {
    let (place, name, refusal) = {
        let sim = borrow_state(state)?;
        let place = carried_item(&sim, CHARTER_ITEM_ID);
        (place, sim.world.guild_charter_name.clone(), refusal(&sim))
    };
    let Some(place) = place else {
        return refuse(
            state,
            ["LE_GAME_ERR_NO_GUILD_CHARTER", "ERR_NO_GUILD_CHARTER"],
        );
    };
    let Some(name) = name else { return Ok(0) };
    if let Some(error) = refusal {
        return refuse(state, error);
    }
    let signers = take_charter(&mut *borrow_state_mut(state)?, place);
    super::new_items::publish_bag_receipt(state, place.0)?;
    publish_system_line(state, "ERR_GUILD_CREATE_S", Some(&name))?;
    found_guild(state, name, signers)?;
    Ok(0)
}

fn refuse(state: &mut LuaState, [number, text]: [&str; 2]) -> LuaResult<u32> {
    dispatch_named_game_error(state, number, text)?;
    Ok(0)
}

/// The names of the error number and of its text.
fn refusal(sim: &SimState) -> Option<[&'static str; 2]> {
    if sim.world.guild_name.is_some() {
        return Some(["LE_GAME_ERR_ALREADY_IN_GUILD", "ERR_ALREADY_IN_GUILD"]);
    }
    let count = sim.world.guild_charter_signers.len();
    (count < needed_signatures(ACTIVE) as usize).then_some([
        "LE_GAME_ERR_PETITION_NOT_ENOUGH_SIGNATURES",
        "ERR_PETITION_NOT_ENOUGH_SIGNATURES",
    ])
}

/// The server takes the charter; the names of its signers stay.
fn take_charter(sim: &mut SimState, place: (i32, i32)) -> Vec<String> {
    sim.inventory_mut().remove_bag_item(place);
    sim.world.guild_charter_name = None;
    std::mem::take(&mut sim.world.guild_charter_signers)
}

/// `A_Admin.SignGuildCharter(name)`: another player signs the charter that the player bought. An open
/// window shows the signature at once (INFERRED).
pub fn sign(state: &mut LuaState) -> LuaResult<u32> {
    const API: &str = "A_Admin.SignGuildCharter";
    let signer = String::from_stack(state, 1)?;
    let open = {
        let mut sim = borrow_state_mut(state)?;
        let sim = &mut *sim;
        let world = &mut sim.world;
        let is_open = world.guild_charter_name.is_some()
            && world.guild_charter_signers.len() < needed_signatures(ACTIVE) as usize;
        if !is_open {
            return Err(rilua::runtime_error(format!("{API}: no charter is open")));
        }
        if signer == sim.player.name || world.guild_charter_signers.contains(&signer) {
            return Err(rilua::runtime_error(format!("{API}: {signer} cannot sign")));
        }
        world.guild_charter_signers.push(signer.clone());
        let shown = sim.interaction_dialogs.petition.as_ref();
        let is_shown =
            |petition: &&Petition| petition.petition_type == "guild" && petition.is_originator;
        shown.filter(is_shown).map(|petition| Petition {
            signatures: world.guild_charter_signers.clone(),
            ..petition.clone()
        })
    };
    publish_system_line(state, "ERR_PETITION_SIGNED_S", Some(&signer))?;
    if let Some(petition) = open {
        show_petition(state, petition)?;
    }
    Ok(0)
}

/// Shows the petition window for a used charter. Returns false for another item.
pub fn open_used_charter(state: &mut LuaState, place: ItemSlot) -> LuaResult<bool> {
    let petition = used_petition(&mut *borrow_state_mut(state)?, place);
    let Some(petition) = petition else {
        return Ok(false);
    };
    show_petition(state, petition)?;
    Ok(true)
}

fn used_petition(sim: &mut SimState, place: ItemSlot) -> Option<Petition> {
    #[cfg(feature = "client-wrath")]
    if let Some(petition) = charter::charter_petition(sim, place) {
        return Some(petition);
    }
    if place.item_id(sim)? != CHARTER_ITEM_ID {
        return None;
    }
    let name = sim.world.guild_charter_name.clone()?;
    let needed = needed_signatures(ACTIVE);
    Some(Petition {
        signatures: sim.world.guild_charter_signers.clone(),
        ..Petition::own_charter(sim, place, "guild", name, needed)
    })
}

/// The other players that must sign. INFERRED from player reports: 4 since patch 4.0.1
/// (https://www.wowhead.com/mop-classic/item=5863/guild-charter), 9 before
/// (https://us.forums.blizzard.com/en/wow/t/guild-creation-signatures-and-cost/244954).
fn needed_signatures(client: ClientProfile) -> u32 {
    if client.has_vanilla_world() || client == ClientProfile::Wrath {
        9
    } else {
        4
    }
}

fn quote(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(CHARTER_COST_COPPER as f64));
    Ok(1)
}

fn purchase(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let label = super::global_val(state, "GUILD_CHARTER");
    let label = val_to_string(state, label)
        .ok_or_else(|| rilua::runtime_error("BuyGuildCharter: guild charter label unavailable"))?;
    let bag = receive_charter(&mut *borrow_state_mut(state)?, name, label);
    if let Some(bag) = bag {
        super::new_items::publish_bag_receipt(state, bag)?;
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    }
    Ok(0)
}

fn receive_charter(sim: &mut SimState, name: String, label: String) -> Option<i32> {
    if name.trim().is_empty() || sim.world.guild_name.is_some() {
        return None;
    }
    let bag = receive_charter_item(sim, CHARTER_ITEM_ID, CHARTER_COST_COPPER, &label)?;
    sim.world.guild_charter_name = Some(name);
    sim.world.guild_charter_signers.clear();
    Some(bag)
}

/// Pays for a charter and puts it in a bag. Nothing happens without the money, without space, or with a
/// second charter of the same kind.
pub(crate) fn receive_charter_item(
    sim: &mut SimState,
    item_id: u32,
    cost: i64,
    label: &str,
) -> Option<i32> {
    if sim.player.money < cost || owns_item(sim, item_id) {
        return None;
    }
    let receipt = BagItem {
        owned_identity: None,
        item_id,
        stack_count: 1,
        hyperlink: Some(format!("|Hitem:{item_id}|h[{label}]|h")),
        durability: None,
        applied_transmog: None,
    };
    let bag = sim.inventory_mut().receive_bag_item(receipt)?;
    sim.player.money -= cost;
    Some(bag)
}

/// The slot of an item in the backpack or an equipped bag.
pub(crate) fn carried_item(sim: &SimState, item_id: u32) -> Option<(i32, i32)> {
    sim.bag_items
        .iter()
        .find(|((bag, _), item)| (0..=4).contains(bag) && item.item_id == item_id)
        .map(|(slot, _)| *slot)
}

fn owns_item(sim: &SimState, item_id: u32) -> bool {
    sim.bag_items.values().any(|item| item.item_id == item_id)
}
