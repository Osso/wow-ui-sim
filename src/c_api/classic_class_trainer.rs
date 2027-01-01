use crate::lua_api::state::SimState;
use crate::spell_description_resolver::resolve_spell_description;
pub use sim_items::c_api::classic_class_trainer::ClassSpell;
#[cfg(all(any(feature = "client-era", feature = "client-anniversary"), test))]
pub(super) use sim_items::c_api::classic_class_trainer::SPELLS;
pub use sim_items::c_api::classic_class_trainer::cost;
pub use sim_items::c_api::classic_class_trainer::first_available;
pub use sim_items::c_api::classic_class_trainer::knows;
pub use sim_items::c_api::classic_class_trainer::learn;
pub use sim_items::c_api::classic_class_trainer::service_type;
pub use sim_items::c_api::classic_class_trainer::services_list;
pub use sim_items::c_api::classic_class_trainer::spell;

/// The spell text with the amounts of the character.
pub fn description(sim: &SimState, entry: &ClassSpell) -> String {
    match entry.text {
        Some(text) => text.replace("\\n", "\n"),
        None => resolve_spell_description(sim, entry.spell),
    }
}
