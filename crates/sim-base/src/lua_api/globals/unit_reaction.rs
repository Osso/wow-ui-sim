//! The relation of two units. See `docs/specs/unit-reaction.md`.

use super::group_queries::{unit_exists_in_state, visible_party_member};
use super::targeting_verbs::unit_record;
use super::unit_api::canonical_unit;
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub const HOSTILE: i32 = 2;
pub const NEUTRAL: i32 = 4;
const FRIENDLY: i32 = 5;

/// How a unit stands to another one. GAP: the client has a relation for each direction, and the state has one standing.
#[derive(Clone, Copy)]
pub struct Relation {
    /// 1 to 8, as the standing of a faction.
    pub reaction: i32,
    pub can_attack: bool,
}

impl Relation {
    fn of_reaction(reaction: i32) -> Self {
        let can_attack = reaction < NEUTRAL;
        Self {
            reaction,
            can_attack,
        }
    }

    pub fn is_enemy(self) -> bool {
        self.reaction <= HOSTILE
    }

    pub fn is_friend(self) -> bool {
        self.reaction > NEUTRAL
    }

    pub fn can_assist(self) -> bool {
        self.is_friend() && !self.can_attack
    }
}

/// The relation of the two units that the caller names.
pub fn relation_argument(state: &LuaState) -> LuaResult<Option<Relation>> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let other = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    Ok(relation(&*borrow_state(state)?, &unit, &other))
}

/// `None` if one of the units does not exist. The state has only the standing of each unit to the
/// player. INFERRED: a friend of the player has the relations of the player, and two other units are
/// friends of each other.
fn relation(sim: &SimState, unit: &str, other: &str) -> Option<Relation> {
    let unit = relation_to_player(sim, unit)?;
    let other = relation_to_player(sim, other)?;
    Some(match (unit.is_friend(), other.is_friend()) {
        (true, true) if unit.reaction > other.reaction => unit,
        (true, _) => other,
        (false, true) => unit,
        (false, false) => Relation::of_reaction(FRIENDLY),
    })
}

pub fn relation_to_player(sim: &SimState, unit: &str) -> Option<Relation> {
    if !unit_exists_in_state(sim, unit) {
        return None;
    }
    let token = canonical_unit(sim, unit);
    let is_own = matches!(token, "player" | "pet" | "vehicle" | "npc" | "questnpc");
    if is_own || visible_party_member(sim, token).is_some() {
        return Some(Relation::of_reaction(FRIENDLY));
    }
    if sim.arena_opponents.contains_key(token) {
        return Some(Relation::of_reaction(HOSTILE));
    }
    let Some(record) = unit_record(sim, token) else {
        return Some(Relation::of_reaction(NEUTRAL));
    };
    let standing = Relation::of_reaction(record.reaction);
    Some(Relation {
        can_attack: standing.can_attack || record.is_enemy,
        ..standing
    })
}
