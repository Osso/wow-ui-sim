//! Charters at the arena registrar (`ArenaRegistrarFrame.lua`). No native evidence exists (clean-room
//! answer 658); each rule names its source.
use super::commands::{Reply, run};
use super::inputs::own_member;
use super::integer_argument;
use super::model::{ArenaTeam, Banner, Charter, Color, TEAM_SIZES, slot_of_size};
use crate::c_api::guild_charter::{carried_item, receive_charter_item};
use crate::c_api::new_items::publish_bag_receipt;
use crate::lua_api::SimState;
use crate::lua_api::globals::real::texture_result::texture_value;
use crate::lua_api::globals::real::wrath_spellbook::numeric_argument;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// A charter by the place of its team size in `TEAM_SIZES`.
struct Offer {
    item_id: u32,
    name: &'static str,
    cost: i64,
}

/// VERIFIED: `ItemSparse` of 3.4.3.54261 (`Display_lang`, `BuyPrice`).
const OFFERS: [Offer; TEAM_SIZES.len()] = [
    Offer {
        item_id: 23560,
        name: "Arena Team Charter (2v2)",
        cost: 800_000,
    },
    Offer {
        item_id: 23561,
        name: "Arena Team Charter (3v3)",
        cost: 1_200_000,
    },
    Offer {
        item_id: 23562,
        name: "Arena Team Charter (5v5)",
        cost: 2_000_000,
    },
];
/// VERIFIED: `Item` of 3.4.3.54261, `IconFileDataID`.
const CHARTER_ICON: u32 = 133473;
/// https://wowwiki-archive.fandom.com/wiki/Arena_team, "Before Cataclysm".
const FOUNDER_LEVEL: i32 = 80;

pub(super) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetPetitionItemInfo", get_item_info)?;
    LuaApiMut::register_function(lua, "HasFilledPetition", has_filled_petition)?;
    LuaApiMut::register_function(lua, "BuyPetition", buy)?;
    LuaApiMut::register_function(lua, "TurnInArenaPetition", turn_in)
}

pub(super) fn offer_of_item(item_id: u32) -> Option<usize> {
    OFFERS.iter().position(|offer| offer.item_id == item_id)
}

/// The place of a one-based charter number.
fn offer_slot(index: i64) -> Option<usize> {
    let slot = usize::try_from(index).ok()?.checked_sub(1)?;
    (slot < OFFERS.len()).then_some(slot)
}

/// `name, texture, price` (`ArenaRegistrarFrame.lua`, `ArenaRegistrar_UpdatePrice`).
fn get_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = integer_argument(state, 1, "GetPetitionItemInfo(index)")?;
    let Some(slot) = offer_slot(index) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let offer = &OFFERS[slot];
    let name = create_string(state, offer.name);
    let texture = texture_value(state, CHARTER_ICON);
    for value in [name, texture, Val::Num(offer.cost as f64)] {
        state.push(value);
    }
    Ok(3)
}

fn has_filled_petition(state: &mut LuaState) -> LuaResult<u32> {
    let filled = {
        let sim = borrow_state(state)?;
        (0..OFFERS.len()).any(|slot| carries_filled_charter(&sim, slot))
    };
    state.push(if filled { Val::Num(1.0) } else { Val::Nil });
    Ok(1)
}

fn carries_filled_charter(sim: &SimState, slot: usize) -> bool {
    let charter = sim.wrath_legacy.arena_teams.charters[slot].as_ref();
    charter.is_some_and(|it| it.is_filled(TEAM_SIZES[slot]))
        && carried_item(sim, OFFERS[slot].item_id).is_some()
}

/// `BuyPetition(index, teamName)` (https://warcraft.wiki.gg/wiki/API:BuyPetition).
fn buy(state: &mut LuaState) -> LuaResult<u32> {
    let index = integer_argument(state, 1, "BuyPetition(index, name)")?;
    let team_name = String::from_stack(state, 2)?;
    let Some(slot) = offer_slot(index) else {
        return Ok(0);
    };
    let refusal = purchase_refusal(&*borrow_state(state)?, TEAM_SIZES[slot]);
    if let Some(refusal) = refusal {
        return run(state, |_, _| Err(refusal));
    }
    let bag = receive_charter(&mut *borrow_state_mut(state)?, slot, team_name);
    if let Some(bag) = bag {
        publish_bag_receipt(state, bag)?;
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    }
    Ok(0)
}

/// The lines exist in `GlobalStrings.lua`; that they answer a purchase is INFERRED.
fn purchase_refusal(sim: &SimState, size: u32) -> Option<Reply> {
    if sim.player.level < FOUNDER_LEVEL {
        let level = FOUNDER_LEVEL.to_string();
        return Some(Reply("ERR_ARENA_TEAM_LEVEL_TOO_LOW_I", vec![level]));
    }
    let member = sim.wrath_legacy.arena_teams.of_size(size).is_some();
    member.then(|| Reply("ERR_ALREADY_IN_ARENA_TEAM", Vec::new()))
}

fn receive_charter(sim: &mut SimState, slot: usize, team_name: String) -> Option<i32> {
    if team_name.trim().is_empty() {
        return None;
    }
    let offer = &OFFERS[slot];
    let bag = receive_charter_item(sim, offer.item_id, offer.cost, offer.name)?;
    sim.wrath_legacy.arena_teams.charters[slot] = Some(Charter {
        team_name,
        signers: Vec::new(),
    });
    Some(bag)
}

/// `TurnInArenaPetition(teamSize, background rgb, emblem, emblem rgb, border, border rgb)`: the order of
/// the call in `PVPBannerFrame_SaveBanner`.
fn turn_in(state: &mut LuaState) -> LuaResult<u32> {
    let size = integer_argument(state, 1, "TurnInArenaPetition(teamSize, ...)")?;
    let banner = banner_argument(state);
    let slot = u32::try_from(size).ok().and_then(slot_of_size);
    let Some(slot) = slot else {
        return Ok(0);
    };
    let own_row = own_member(&*borrow_state(state)?);
    let item_slot = carried_item(&*borrow_state(state)?, OFFERS[slot].item_id);
    let size = TEAM_SIZES[slot];
    let mut founded = false;
    run(state, |teams, _| {
        let carried = item_slot.and(teams.charters[slot].as_ref());
        let charter = carried.ok_or(Reply("ERR_NO_ARENA_CHARTER", Vec::new()))?;
        if !charter.is_filled(size) {
            return Err(Reply("ERR_PETITION_NOT_ENOUGH_SIGNATURES", Vec::new()));
        }
        if teams.of_size(size).is_some() {
            return Err(Reply("ERR_ALREADY_IN_ARENA_TEAM", Vec::new()));
        }
        let members = [vec![own_row], charter.signers.clone()].concat();
        let team = ArenaTeam::found(charter.team_name.clone(), banner, members);
        let reply = Reply("ERR_ARENA_TEAM_CREATE_S", vec![team.name.clone()]);
        teams.join(size, team);
        teams.charters[slot] = None;
        founded = true;
        Ok(reply)
    })?;
    if let Some(item_slot) = item_slot.filter(|_| founded) {
        borrow_state_mut(state)?
            .inventory_mut()
            .remove_bag_item(item_slot);
        publish_bag_receipt(state, item_slot.0)?;
    }
    Ok(0)
}

/// A missing number is 0 (INFERRED).
fn banner_argument(state: &LuaState) -> Banner {
    let number = |position| numeric_argument(state, position).unwrap_or(0.0);
    let color = |first: i32| Color {
        r: number(first),
        g: number(first + 1),
        b: number(first + 2),
    };
    Banner {
        background: color(2),
        emblem: number(5) as i32,
        emblem_color: color(6),
        border: number(9) as i32,
        border_color: color(10),
    }
}
