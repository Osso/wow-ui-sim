//! Observe which item a use reached, through the cast of its use spell.

use wow_ui_sim::lua_api::WowLuaEnv;

/// End the running cast and its global cooldown, so that the next use is free. Returns the bag (none
/// for a worn item) and the slot of the item whose use started the cast. The use spell must have a
/// cast time, as Hearthstone has.
pub fn take_used(env: &WowLuaEnv) -> Option<(Option<i32>, i32)> {
    let mut sim = env.state().borrow_mut();
    sim.gcd = None;
    let identity = Some(sim.casting.take()?.item?.identity?);
    let bag = sim
        .bag_items
        .iter()
        .find(|(_, item)| item.owned_identity == identity);
    if let Some((&(bag, slot), _)) = bag {
        return Some((Some(bag), slot));
    }
    let mut worn = sim.player.equipped_items.iter();
    let (&slot, _) = worn.find(|(_, item)| item.owned_identity == identity)?;
    Some((None, slot))
}
