//! `UnitIsPlayer` + related unit-identity probes, resolved against SimState.
//!
//! Real WoW resolves unit tokens (`"player"`, `"target"`, `"partyN"`, ...)
//! through a unit map that answers "who is this token pointing at right now?".
//! The sim doesn't have a combat/grouping engine, but it does have enough
//! state to answer the common token set correctly — player character always
//! exists, party members are modelled in `SimState.party_members`, and the
//! current target/focus carry an `is_player` flag.
//!
//! Tokens the sim resolves:
//!
//! | Token                  | Resolution                                           |
//! |------------------------|------------------------------------------------------|
//! | `player` / `self`      | always true (sim has a player character)             |
//! | `target`               | `sim.current_target.is_player`                       |
//! | `focus`                | `sim.current_focus.is_player`                        |
//! | `partyN`, `raidN`      | true iff the group has this member (PartyMembers are |
//! |                        | player-characters by definition)                     |
//! | `mouseover`            | the unit of the unit frame under the pointer         |
//! | `pet` / `npcN`, etc.   | no sim state → false                                 |
//!
//! Caller-visible signatures:
//!
//! - `UnitIsPlayer(unit: string) -> boolean`
//! - `UnitIsHumanPlayer(unit: string) -> boolean`
//!
//! Returns `false` for non-string args (matches WoW's "nil → false"
//! behaviour). The sim does not model non-human player controllers yet, so
//! `UnitIsHumanPlayer` follows the same token resolution as `UnitIsPlayer`.

use crate::lua_api::globals::unit_api::{active_group_member_index, canonical_unit};
use crate::lua_api::state::SimState;

pub fn resolve_unit_is_player(sim: &SimState, token: &str) -> bool {
    match canonical_unit(sim, token) {
        "player" | "self" => true,
        "target" => sim.current_target.as_ref().is_some_and(|t| t.is_player),
        "focus" => sim.current_focus.as_ref().is_some_and(|t| t.is_player),
        // Each member of the group is a player character; other tokens (pet, npcN) are not.
        other => active_group_member_index(sim, other).is_some(),
    }
}

/// A player character, or the pet or vehicle of the local player.
pub fn is_player_or_their_pet(sim: &SimState, token: &str) -> bool {
    matches!(canonical_unit(sim, token), "pet" | "vehicle") || resolve_unit_is_player(sim, token)
}
