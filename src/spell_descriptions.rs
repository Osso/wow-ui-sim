//! Profile-aware spell description lookup.
pub fn get_spell_description(id: u32) -> Option<&'static str> {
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
    sim_data::spell_descriptions::get_spell_description(id)
}
