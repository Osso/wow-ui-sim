//! Profile-aware spell lookup.
pub use sim_data::spells::{SPELL_DB, SpellInfo};

pub fn get_spell(id: u32) -> Option<&'static SpellInfo> {
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    if let Some(spell) = crate::c_api::classic_class_trainer::spell_info(id) {
        return Some(spell);
    }
    #[cfg(feature = "client-wowforever")]
    if let Some(spell) = crate::forever_starter_spells::spell(id) {
        return Some(spell);
    }
    #[cfg(feature = "client-wowforever")]
    if let Some(spell) = crate::c_api::forever_talents::spell_catalog::SPELLS.get(&id) {
        return Some(spell);
    }
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    if let Some(spell) = crate::class_spellbook::record(id) {
        return Some(spell);
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        if let Some(spell) = crate::forever_spell_runtime::spell(id) {
            return Some(spell);
        }
    }
    // After the supplied Forever cache, before the Retail data.
    #[cfg(feature = "client-wowforever")]
    if let Some(spell) = crate::class_spellbook::record(id) {
        return Some(spell);
    }
    let spell = sim_data::spells::get_spell(id);
    #[cfg(feature = "retail-12-1-5")]
    let spell = spell.or_else(|| crate::lua_api::globals::spellbook_data::class_spell_record(id));
    spell
}
