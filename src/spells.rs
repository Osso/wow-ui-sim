//! Profile-aware spell lookup.
pub use sim_data::spells::{SPELL_DB, SpellInfo};

// Retail pinned 12.1.5.70688 SpellName, SpellMisc (581), SpellEffect (810).
#[cfg(feature = "client-retail")]
static MINING_JOURNAL: SpellInfo = SpellInfo {
    name: "Mining Journal",
    subtext: "",
    icon_file_data_id: 4625105,
    school_mask: 1,
    implicit_target: 0,
    attributes_9: Some(0),
};

pub fn get_spell(id: u32) -> Option<&'static SpellInfo> {
    #[cfg(feature = "client-retail")]
    if id == 2656 {
        return Some(&MINING_JOURNAL);
    }
    #[cfg(feature = "client-wowforever")]
    if let Some(spell) = crate::forever_starter_spells::spell(id) {
        return Some(spell);
    }
    #[cfg(feature = "client-wowforever")]
    if let Some(spell) = crate::c_api::forever_talents::spell_catalog::SPELLS.get(&id) {
        return Some(spell);
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        if let Some(spell) = crate::forever_spell_runtime::spell(id) {
            return Some(spell);
        }
    }
    sim_data::spells::get_spell(id)
}
