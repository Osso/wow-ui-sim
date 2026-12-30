//! Master loot of Wrath: the looter opens the candidate list and gives the item away.
//!
//! Consumer: Wrath `LootFrame.lua` (`GroupLootDropDown`), `StaticPopup.lua:480`.

use super::loot;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_api::is_raid_group;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::{LootSlot, SimState};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const RAID_GROUP_SIZE: usize = 5;

/// INFERRED: the player gives away items from the loot threshold on.
pub(super) fn player_distributes(sim: &SimState, slot: &LootSlot) -> bool {
    let LootSlot::Item(item) = slot else {
        return false;
    };
    let method = &sim.loot_method;
    let grouped = sim.party_group_active && !sim.party_members.is_empty();
    // The player is party index 0 and raid index 1.
    let is_master = if is_raid_group(sim) {
        method.raid_master_index == 1
    } else {
        method.party_master_index == 0
    };
    let quality = sim
        .item_info(item.item_id)
        .map_or(0, |info| info.quality as i32);
    grouped && method.method == "master" && is_master && quality >= method.threshold
}

/// Party: the player, then the members. Raid: five places per raid group, because the
/// stock menu reads group `ceil(index / 5)`.
fn candidate(sim: &SimState, index: usize) -> Option<String> {
    let place = index.checked_sub(1)?;
    if !sim.party_group_active {
        return None;
    }
    let player = (sim.player.name.as_str(), sim.player_raid_subgroup);
    let members = sim.party_members.iter();
    let roster = std::iter::once(player)
        .chain(members.map(|member| (member.name.as_str(), member.raid_subgroup)));
    if !is_raid_group(sim) {
        return roster.skip(place).map(|(name, _)| name.to_owned()).next();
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
    let slot = usize::try_from(i32::from_stack(state, 1)?).unwrap_or(0);
    let index = usize::try_from(i32::from_stack(state, 2)?).unwrap_or(0);
    let Some(slot) = slot.checked_sub(1) else {
        return Ok(0);
    };
    let to_player = {
        let sim = borrow_state(state)?;
        let allowed = sim
            .loot_slot_at(slot)
            .is_some_and(|loot| player_distributes(&sim, loot));
        let Some(name) = candidate(&sim, index).filter(|_| allowed) else {
            return Ok(0);
        };
        name == sim.player.name
    };
    if to_player {
        return loot::take_slot(state, slot);
    }
    borrow_state_mut(state)?.clear_loot_slot(slot);
    dispatch_event_now(state, "LOOT_SLOT_CLEARED", &[Val::Num((slot + 1) as f64)])?;
    loot::close_empty_window(state)
}
