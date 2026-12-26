//! Profile-aware spell description lookup.
use crate::item_effect_texts;

/// The description of the spell; the shared Retail extract is the last source.
pub fn get_spell_description(id: u32) -> Option<&'static str> {
    client_spell_description(id).or_else(|| sim_data::spell_descriptions::get_spell_description(id))
}

/// The description in the data of this client.
pub fn client_spell_description(id: u32) -> Option<&'static str> {
    #[cfg(feature = "client-wowforever")]
    match id {
        // Forever 70707 item spells. Only the unconditional part of 1248384
        // is supported: the final 1243969 reference needs player condition 142418.
        3591 => return Some("Blessing from the Holy Spring of Stranglethorn Vale."),
        1248384 => {
            return Some(concat!(
                "$@spelldesc434 If you spend at least 10 sec eating, you will become well fed ",
                "and gain $s2 Strength for $1248422d."
            ));
        }
        _ => {}
    }
    #[cfg(feature = "client-wowforever")]
    if let Some(description) = crate::forever_starter_spells::description(id) {
        return Some(description);
    }
    #[cfg(feature = "client-wowforever")]
    if let Some(description) = crate::c_api::forever_talents::spell_catalog::DESCRIPTIONS.get(&id) {
        return Some(description);
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        if let Some(description) = crate::forever_spell_runtime::description(id) {
            return Some(description);
        }
    }
    item_effect_texts::spell_description(id)
}
