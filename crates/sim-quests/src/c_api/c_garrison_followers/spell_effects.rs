//! What a spell does to the follower that the player gives it. The server does this, so all of it is
//! INFERRED from the rows of the spells and the names of their items.

use super::identity::{id_text, owned};
use super::model::{FollowerRow, OwnedFollower};
use super::requests::{change, give_xp, list_changed, set_durability};
use crate::c_api::garrison_catalogue;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::create_string;
use crate::server_time::server_time_seconds;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_data::garrison_followers::TargetSpell;

pub(in crate::c_api) const ITEM_LEVEL: u32 = 80;
pub(in crate::c_api) const DURABILITY: u32 = 146;
pub(in crate::c_api) const XP: u32 = 231;
pub(in crate::c_api) const REROLL: u32 = 233;
pub(in crate::c_api) const ABILITY: u32 = 244;
pub(in crate::c_api) const XP_SHARE: u32 = 287;
/// The selectors of the item level effect that add to the item level; the others set it.
const ADDS: std::ops::RangeInclusive<u32> = 10..=15;

/// A follower and its ability that the new one replaces.
#[derive(Clone, Copy)]
pub struct FollowerTarget {
    pub db_id: u64,
    pub ability_id: Option<u32>,
}

pub(in crate::c_api) fn apply(
    state: &mut LuaState,
    spell: &TargetSpell,
    target: FollowerTarget,
) -> LuaResult<()> {
    for (index, &effect) in spell.effects.iter().enumerate() {
        let Some((of, follower)) = owned(state, target.db_id)? else {
            return Ok(());
        };
        let (value, amount) = (spell.values[index], spell.amounts[index]);
        match effect {
            ITEM_LEVEL => set_item_level(state, of, &follower, value, amount)?,
            DURABILITY => {
                let durability = (follower.durability + amount).min(of.row.vitality);
                set_durability(state, of, &follower, durability)?;
            }
            XP => give_xp(state, of, &follower, amount)?,
            ABILITY => give_ability(state, of, target, value)?,
            _ => {}
        }
    }
    Ok(())
}

/// An odd selector is for the weapon, an even one for the armor. The level never falls.
fn set_item_level(
    state: &mut LuaState,
    of: FollowerRow,
    follower: &OwnedFollower,
    selector: u32,
    amount: u32,
) -> LuaResult<()> {
    let types = garrison_catalogue::followers().map(|rows| &rows.follower_types);
    let cap = types.and_then(|types| types.get(&of.row.follower_type));
    let cap = cap.map_or(u32::MAX, |row| row.item_level_cap);
    let raised = |level: u32| {
        let wanted = if ADDS.contains(&selector) {
            level + amount
        } else {
            amount
        };
        wanted.min(cap).max(level)
    };
    change(state, follower.db_id, |own| {
        if selector % 2 == 1 {
            own.weapon_item_level = raised(own.weapon_item_level);
        } else {
            own.armor_item_level = raised(own.armor_item_level);
        }
    })?;
    announce_upgrade(state, of, follower.db_id)
}

fn give_ability(
    state: &mut LuaState,
    of: FollowerRow,
    target: FollowerTarget,
    ability_id: u32,
) -> LuaResult<()> {
    change(state, target.db_id, |own| {
        let mut places = own.abilities.iter_mut();
        match places.find(|id| Some(**id) == target.ability_id) {
            Some(place) => *place = ability_id,
            None => own.abilities.push(ability_id),
        }
        own.gained.push((ability_id, server_time_seconds() as i64));
    })?;
    announce_upgrade(state, of, target.db_id)
}

fn announce_upgrade(state: &mut LuaState, of: FollowerRow, db_id: u64) -> LuaResult<()> {
    let args = [create_string(state, &id_text(db_id))];
    dispatch_event_now(state, "GARRISON_FOLLOWER_UPGRADED", &args)?;
    list_changed(state, of.row.follower_type)
}
