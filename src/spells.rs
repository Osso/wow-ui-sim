//! The record of a spell. Whether a spell exists is a question for `spell_lookup::spell_exists`.
pub use sim_data::spells::SpellInfo;

/// The row of the client table. See `docs/specs/client-spell-table.md`.
#[cfg(feature = "retail-12-1-5")]
pub fn get_spell(id: u32) -> Option<SpellInfo> {
    let row = sim_data_profile::spell_table::client_table().row(id)?;
    Some(SpellInfo {
        name: row.name,
        subtext: row.subtext,
        icon_file_data_id: row.icon,
        school_mask: row.school_mask.into(),
        implicit_target: row.implicit_target,
        // Without a reader: the attributes come from the flags of the tables.
        attributes_9: None,
    })
}

#[cfg(not(feature = "retail-12-1-5"))]
pub fn get_spell(id: u32) -> Option<SpellInfo> {
    simulator_record(id).copied()
}

#[cfg(not(feature = "retail-12-1-5"))]
fn simulator_record(id: u32) -> Option<&'static SpellInfo> {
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
    sim_data::spells::get_spell(id)
}
