use crate::item_effect_texts::row;
use crate::lua_api::SimState;
#[cfg(feature = "client-retail")]
pub(crate) use sim_base::spell_requirements::WORN;
#[cfg(feature = "client-ptr")]
pub(crate) use sim_base::spell_requirements::WORN;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_base::spell_requirements::WORN;
#[cfg(feature = "client-mists")]
pub(crate) use sim_base::spell_requirements::WORN;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_base::spell_requirements::WORN;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) use sim_base::spell_requirements::WORN;

/// The names of the item types of which the player must wear one, and whether he does.
pub fn worn_types(sim: &SimState, spell_id: u32) -> Option<(&'static str, bool)> {
    let (types, names) = row(WORN, spell_id)?;
    let (class, mask) = types.split_once(':')?;
    let class: u8 = class.parse().ok()?;
    let mask: u32 = mask.parse().ok()?;
    let fits = |item_id| {
        let item = sim.item_info(item_id)?;
        let bit = 1u32.checked_shl(u32::from(item.item_subclass?))?;
        Some(item.item_class? == class && mask & bit != 0)
    };
    let mut worn = sim.player.equipped_items.values();
    let is_met = worn.any(|item| fits(item.item_id).unwrap_or(false));
    Some((names, is_met))
}

/// The names of the item types that the spell needs, if the player wears none of them.
pub(crate) fn missing_worn_types(sim: &SimState, spell_id: u32) -> Option<&'static str> {
    let (names, is_met) = worn_types(sim, spell_id)?;
    (!is_met).then_some(names)
}
