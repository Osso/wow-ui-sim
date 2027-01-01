#[cfg(feature = "client-retail")]
pub(crate) use sim_base::item_effect_texts::LEARN;
#[cfg(feature = "client-ptr")]
pub(crate) use sim_base::item_effect_texts::LEARN;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_base::item_effect_texts::LEARN;
#[cfg(feature = "client-mists")]
pub(crate) use sim_base::item_effect_texts::LEARN;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_base::item_effect_texts::LEARN;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) use sim_base::item_effect_texts::LEARN;
#[cfg(feature = "client-retail")]
pub(crate) use sim_base::item_effect_texts::SPELLS;
#[cfg(feature = "client-ptr")]
pub(crate) use sim_base::item_effect_texts::SPELLS;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_base::item_effect_texts::SPELLS;
#[cfg(feature = "client-mists")]
pub(crate) use sim_base::item_effect_texts::SPELLS;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_base::item_effect_texts::SPELLS;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) use sim_base::item_effect_texts::SPELLS;
pub(crate) use sim_base::item_effect_texts::row;
/// Whether the spell hides its total cooldown (attribute 6 bit 0).
pub fn hides_total_cooldown(spell_id: u32) -> bool {
    row(SPELLS, spell_id).is_some_and(|(flag, _)| flag == "h")
}

/// The description of an item that teaches a spell, and whether that spell creates an item.
pub fn learn_description(item_id: u32) -> Option<(&'static str, bool)> {
    row(LEARN, item_id).map(|(flag, text)| (text, flag == "c"))
}
