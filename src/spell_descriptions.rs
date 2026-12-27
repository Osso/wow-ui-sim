//! Profile-aware spell description lookup.
use crate::item_effect_texts;

/// The description of the spell; the shared Retail extract is the last source.
pub fn get_spell_description(id: u32) -> Option<&'static str> {
    client_spell_description(id).or_else(|| shared_spell_description(id))
}

/// The description in the shared Retail extract.
pub fn shared_spell_description(id: u32) -> Option<&'static str> {
    sim_data::spell_descriptions::get_spell_description(id)
}

/// The description in the data of this client.
pub fn client_spell_description(id: u32) -> Option<&'static str> {
    #[cfg(feature = "client-wowforever")]
    if let Some(description) = forever_text(id) {
        return Some(description);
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

/// The texts of Forever whose text in the client has a part that the resolver does not know.
#[cfg(feature = "client-wowforever")]
fn forever_text(id: u32) -> Option<&'static str> {
    Some(match id {
        // Forever 70707 item spells. Only the unconditional part of 1248384
        // is supported: the final 1243969 reference needs player condition 142418.
        3591 => "Blessing from the Holy Spring of Stranglethorn Vale.",
        1248384 => {
            "$@spelldesc434 If you spend at least 10 sec eating, you will become well fed \
                 and gain $s2 Strength for $1248422d."
        }
        // The text of the client has the variable `$<frostdamage>` with conditions on talents, which
        // the resolver does not know. This text has the same amounts without the talents.
        116 => {
            "Launches a bolt of frost at the enemy, causing $s2 Frost damage and slowing \
                 movement speed by $s1% for $d."
        }
        // VERIFIED: `Spell` of 1.60.1.70532.
        589 => "A word of darkness that causes $o1 Shadow damage over $d.",
        20473 => {
            "Blasts the target with Holy energy, causing $25912s1 Holy damage to an enemy, \
                 or $25914s1 healing to an ally."
        }
        _ => return None,
    })
}
