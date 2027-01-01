use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::borrow_state;
#[cfg(not(feature = "client-wrath"))]
use rilua::LuaResult;
#[cfg(not(feature = "client-wrath"))]
use rilua::Val;
#[cfg(not(feature = "client-wrath"))]
use rilua::vm::state::LuaState;

#[cfg(not(feature = "client-wrath"))]
pub mod countdown;
#[cfg(any(modern_retail_api, classic_client_api))]
pub mod outgoing_invites;
#[cfg(not(feature = "client-wrath"))]
pub mod pending_invites;
#[cfg(modern_retail_api)]
pub mod raid_list;
#[cfg(feature = "retail-12-0-7")]
pub mod roles_1207;

/// `Enum.LootMethod.Personal`; the methods before it name a looter or a roll.
pub const PERSONAL_LOOT: i32 = 5;

/// `Enum.LootMethodStyles`, game rule 157: Mainline (0) without the rule.
fn loot_method_style(sim: &SimState) -> i64 {
    sim.game_rules.fixed_rule_value(157, "LootMethodStyle")
}

/// VERIFIED on Forever (clean room 403): Vanilla allows methods 0 to 4, Mainline allows Personal,
/// and another style allows none. The other clients keep the seeded set 0 to 4.
pub fn is_loot_method_available(sim: &SimState, method: i32) -> bool {
    let style = match ACTIVE {
        ClientProfile::WowForever => loot_method_style(sim),
        _ => 1,
    };
    match style {
        0 => method == PERSONAL_LOOT,
        1 => (0..PERSONAL_LOOT).contains(&method),
        _ => false,
    }
}

/// Retail/Forever PartyInfoDocumentation.lua:196-201, 219-227, 230-245,
/// 338-344, 378-384, 550-562.
/// INFERRED (R88dt (native evidence pending)): supplied instance-abandon vote inputs.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Default)]
pub struct InstanceAbandonVoteState {
    pub vote_duration: f64,
    pub vote_time_left: f64,
    pub shutdown_duration: f64,
    pub shutdown_time_left: f64,
    pub votes_required: f64,
    pub keystone_owner_vote_weight: f64,
    pub is_keystone_owner: bool,
    pub response: Option<bool>,
    pub group_responses: Vec<bool>,
    pub can_start: bool,
    pub start_requested: bool,
}

/// Supplied party service policy observations, false until the host supplies them.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Default)]
pub struct PartyPolicyFlags {
    pub to_raid: bool,
    pub to_party: bool,
    pub in_jailers_tower: bool,
    pub walk_in: bool,
    pub can_form_cross_faction: bool,
}

// Forever 70707 PartyInfoDocumentation.lua:297; LootConstantsDocumentation.lua:22.
#[cfg(not(feature = "client-wrath"))]
pub fn get_loot_method_style(state: &mut LuaState) -> LuaResult<u32> {
    let style = loot_method_style(&*borrow_state(state)?);
    state.push(Val::Num(style as f64));
    Ok(1)
}
