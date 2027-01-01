#[cfg(feature = "client-wrath")]
use sim_data_profile::gem_enchantments::ENCHANTMENT_GEMS;

#[cfg(feature = "client-wrath")]
pub fn gem_item_from_field(field: u32) -> u32 {
    ENCHANTMENT_GEMS
        .binary_search_by_key(&field, |pair| pair.0)
        .map_or(0, |index| ENCHANTMENT_GEMS[index].1)
}

#[cfg(not(feature = "client-wrath"))]
pub fn gem_item_from_field(field: u32) -> u32 {
    field
}
