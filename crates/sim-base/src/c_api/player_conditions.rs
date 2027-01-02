//! The player condition sets that several `C_*` namespaces test.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;

pub const COOLDOWN_VIEWER: u32 = 34;
pub const ASSISTED_COMBAT: u32 = 35;
pub const DAMAGE_METER: u32 = 36;

/// The answer of a set of the client and the text of its failed condition. VERIFIED (answers 675b and 677): a set
/// without a row passes for a present player. VERIFIED rows: Retail and PTR need level 10; Forever has only set 35,
/// an expression that is always false. INFERRED: the identifier of a failed condition without a text.
pub fn player_condition_set(sim: &SimState, set: u32) -> (bool, &'static str) {
    if !sim.player.present {
        return (false, "");
    }
    match (ACTIVE, set) {
        (ClientProfile::Retail | ClientProfile::Ptr, COOLDOWN_VIEWER..=DAMAGE_METER)
            if sim.player.level < 10 =>
        {
            (false, "Requires level 10")
        }
        (ClientProfile::WowForever, ASSISTED_COMBAT) => (false, "INVALID_PLAYER_CONDITION"),
        _ => (true, ""),
    }
}
