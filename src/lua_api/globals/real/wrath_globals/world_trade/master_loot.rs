//! The Wrath form of the master loot functions; the later clients use `real/group_loot.rs`.
//!
//! Consumer: Wrath `LootFrame.lua` (`GroupLootDropDown`), `StaticPopup.lua:480`.

use super::loot::{close_empty_window, slot_index};
use crate::c_api::c_loot::{claim_slot, give_slot_away};
use crate::lua_api::globals::real::group_loot::is_master_loot;
use crate::lua_api::globals::unit_api::is_raid_group;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const RAID_GROUP_SIZE: usize = 5;

/// Party: the player, then the members. Raid: five places per raid group, because the
/// stock menu reads group `ceil(index / 5)`.
fn candidate(sim: &SimState, index: usize) -> Option<String> {
    let place = index.checked_sub(1)?;
    if !sim.party_group_active {
        return None;
    }
    let player = (sim.player.name.as_str(), sim.player_raid_subgroup);
    let members = sim.party_members.iter();
    let mut roster = std::iter::once(player)
        .chain(members.map(|member| (member.name.as_str(), member.raid_subgroup)));
    if !is_raid_group(sim) {
        return roster.nth(place).map(|(name, _)| name.to_owned());
    }
    let in_group = |(position, (name, subgroup)): (usize, (&str, Option<u8>))| {
        let group = subgroup.map_or(position / RAID_GROUP_SIZE, |group| {
            usize::from(group).saturating_sub(1)
        });
        (group == place / RAID_GROUP_SIZE).then(|| name.to_owned())
    };
    let mut group = roster.enumerate().filter_map(in_group);
    group.nth(place % RAID_GROUP_SIZE)
}

/// `GetMasterLootCandidate(index)`: the name, or nil for an empty place.
pub(super) fn get_master_loot_candidate(state: &mut LuaState) -> LuaResult<u32> {
    let index = usize::try_from(i32::from_stack(state, 1)?).unwrap_or(0);
    let name = candidate(&*borrow_state(state)?, index);
    let name = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(name);
    Ok(1)
}

/// `GiveMasterLoot(slot, candidate)`. Another member's item leaves the simulator.
pub(super) fn give_master_loot(state: &mut LuaState) -> LuaResult<u32> {
    let index = usize::try_from(i32::from_stack(state, 2)?).unwrap_or(0);
    let Some(slot) = slot_index(state)? else {
        return Ok(0);
    };
    let to_player = {
        let sim = borrow_state(state)?;
        let allowed = is_master_loot(&sim, slot);
        let Some(name) = candidate(&sim, index).filter(|_| allowed) else {
            return Ok(0);
        };
        name == sim.player.name
    };
    if to_player {
        claim_slot(state, slot)?;
    } else {
        give_slot_away(state, slot)?;
    }
    close_empty_window(state)
}
