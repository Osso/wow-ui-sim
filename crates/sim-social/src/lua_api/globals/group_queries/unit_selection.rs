//! `UnitSelectionType` and `UnitSelectionColor`. See `docs/specs/unit-reaction.md`.

use super::relationships::is_unit_dead;
use super::visible_party_member;
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::group_queries::is_pvp_unit;
use sim_base::lua_api::globals::targeting_verbs::unit_record;
use sim_base::lua_api::globals::unit_api::canonical_unit;
use sim_base::lua_api::globals::unit_reaction::{HOSTILE, NEUTRAL, relation_to_player};

/// The numbers of the client (clean room answer 719).
#[derive(Clone, Copy)]
enum SelectionType {
    Hostile = 0,
    Unfriendly = 1,
    Neutral = 2,
    Friendly = 3,
    Player = 4,
    PlayerExtended = 5,
    Group = 6,
    GroupPvp = 7,
    Dead = 9,
    Own = 12,
}

impl SelectionType {
    /// The start color of the record of the table `HighlightColor`, the same one on Retail, PTR and Forever.
    fn color(self) -> [u8; 3] {
        match self {
            Self::Hostile => [255, 0, 0],
            Self::Unfriendly => [255, 129, 0],
            Self::Neutral => [255, 255, 0],
            Self::Friendly => [0, 255, 0],
            Self::Player => [0, 0, 255],
            Self::PlayerExtended => [96, 96, 255],
            Self::Group => [170, 170, 255],
            Self::GroupPvp => [170, 255, 170],
            Self::Dead => [128, 128, 128],
            Self::Own => [255, 255, 139],
        }
    }
}

fn selection_type(sim: &SimState, unit: &str, is_extended: bool) -> SelectionType {
    let player = if is_extended {
        SelectionType::PlayerExtended
    } else {
        SelectionType::Player
    };
    let Some(relation) = relation_to_player(sim, unit) else {
        return player;
    };
    if canonical_unit(sim, unit) == "player" {
        return SelectionType::Own;
    }
    let is_player = unit_record(sim, unit).is_some_and(|record| record.is_player);
    if is_extended && !is_player && is_unit_dead(sim, unit) {
        return SelectionType::Dead;
    }
    match relation.reaction {
        ..=HOSTILE => SelectionType::Hostile,
        3 => SelectionType::Unfriendly,
        NEUTRAL => SelectionType::Neutral,
        _ if !is_player => SelectionType::Friendly,
        _ => friendly_player_type(sim, unit, is_extended, player),
    }
}

fn friendly_player_type(
    sim: &SimState,
    unit: &str,
    is_extended: bool,
    player: SelectionType,
) -> SelectionType {
    let is_member = is_extended && visible_party_member(sim, unit).is_some();
    match (is_member, is_pvp_unit(sim, unit)) {
        (true, true) => SelectionType::GroupPvp,
        (true, false) => SelectionType::Group,
        (false, true) => SelectionType::Friendly,
        (false, false) => player,
    }
}

/// The type of the unit in the first argument; the second one asks for the extended types.
fn selection_argument(state: &LuaState) -> LuaResult<SelectionType> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let is_extended = !matches!(stack_val(state, 2), Val::Nil | Val::Bool(false));
    Ok(selection_type(&*borrow_state(state)?, &unit, is_extended))
}

pub(super) fn unit_selection_type(state: &mut LuaState) -> LuaResult<u32> {
    let selection = selection_argument(state)?;
    state.push(Val::Num(f64::from(selection as u8)));
    Ok(1)
}

pub(super) fn unit_selection_color(state: &mut LuaState) -> LuaResult<u32> {
    for part in selection_argument(state)?.color() {
        state.push(Val::Num(f64::from(part) / 255.0));
    }
    state.push(Val::Num(1.0));
    Ok(4)
}
