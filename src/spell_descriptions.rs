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
        // An item spell of Forever 70707.
        3591 => "Blessing from the Holy Spring of Stranglethorn Vale.",
        // VERIFIED: `Spell` of 1.60.1.70532.
        589 => "A word of darkness that causes $o1 Shadow damage over $d.",
        20473 => {
            "Blasts the target with Holy energy, causing $25912s1 Holy damage to an enemy, \
                 or $25914s1 healing to an ally."
        }
        _ => return None,
    })
}

#[cfg(all(test, any(feature = "client-mists", feature = "client-wowforever")))]
mod tests {
    use crate::lua_api::SimState;
    use crate::spell_description_resolver::resolve_spell_description_or_empty;

    fn shown(spell_id: u32) -> String {
        resolve_spell_description_or_empty(&SimState::default(), spell_id)
    }

    #[cfg(feature = "client-mists")]
    #[test]
    fn a_text_has_the_words_of_the_client() {
        assert_eq!(
            shown(99),
            "Invokes the spirit of Ursol to roar, disorienting all enemies within 10 yards for 3 sec.  \
             Any damage caused will remove the effect.  Useable in all shapeshift forms."
        );
        let sheep = "Transforms the enemy into a sheep, forcing it to wander around for up to 50 sec.  \r\n\r\n\
                     While wandering, the sheep cannot attack";
        assert!(shown(118).starts_with(sheep), "{}", shown(118));
        // The text of the client is the shared one, so it has no row.
        assert_eq!(super::client_spell_description(475), None);
        assert!(shown(475).starts_with("Removes all Curses"));
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn a_text_has_the_words_of_the_client() {
        assert_eq!(
            shown(5502),
            "Shows the location of all nearby undead on the minimap until cancelled.   \
             Only one type of tracking can be used at a time."
        );
    }

    #[test]
    fn a_spell_without_a_text_in_the_client_shows_nothing() {
        let spells: &[u32] = if cfg!(feature = "client-mists") {
            &[33757, 52172, 115869, 127850]
        } else {
            &[6603, 16191]
        };
        for spell in spells {
            assert!(super::shared_spell_description(*spell).is_some(), "{spell}");
            assert_eq!(shown(*spell), "", "{spell}");
        }
    }
}
