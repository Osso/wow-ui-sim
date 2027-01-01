use super::item_equip::identity_at;
use crate::c_api::item_location::ItemSlot;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state::SimState;
use sim_base::c_api::item_spell::item_bound::bonding;
use sim_base::c_api::item_spell::item_bound::item_at;
pub(crate) use sim_base::c_api::item_spell::item_bound::keep_bound;
use sim_data_profile::item_detail_table::item_details;

/// `Enum.ItemBind`.
pub mod bind {
    pub use sim_base::c_api::item_spell::item_bound::bind::NONE;
    pub use sim_base::c_api::item_spell::item_bound::bind::ON_EQUIP;
    pub const ON_ACQUIRE: u8 = 1;
    pub const ON_USE: u8 = 3;
    pub const QUEST: u8 = 4;
    /// Only Mists has a rule for it.
    pub const UNUSED_QUEST: u8 = 5;
}

pub(crate) fn is_quest_binding(bonding: u8) -> bool {
    bonding == bind::QUEST || (bonding == bind::UNUSED_QUEST && ACTIVE == ClientProfile::Mists)
}

/// INFERRED: the server binds an item when the player gets it, or when he equips it. An item that
/// left its slot stays bound.
pub(crate) fn is_bound(
    sim: &SimState,
    item_id: u32,
    identity: Option<u64>,
    is_equipped: bool,
) -> bool {
    let bonding = bonding(sim, item_id);
    match bonding {
        bind::ON_ACQUIRE => true,
        bind::ON_EQUIP => is_equipped || sim.item_equip.was_bound(identity),
        _ => is_quest_binding(bonding),
    }
}

pub(crate) fn is_bound_at(sim: &SimState, place: ItemSlot) -> bool {
    let is_equipped = matches!(place, ItemSlot::Equipment(_));
    item_at(sim, place).is_some_and(|id| is_bound(sim, id, identity_at(sim, place), is_equipped))
}

/// Bound to the account now, and to the character when it is equipped.
pub(crate) fn is_bound_to_account_until_equip(sim: &SimState, place: ItemSlot) -> bool {
    let binds_later = |id| {
        bonding(sim, id) == bind::ON_EQUIP
            && item_details(id).binds_to_account()
            && !is_bound_at(sim, place)
    };
    item_at(sim, place).is_some_and(binds_later)
}
