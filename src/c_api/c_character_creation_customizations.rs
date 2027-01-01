//! R79 publisher for host-supplied or DB2-backed customization records.
pub use sim_base::c_api::c_character_creation_customizations::Category;
pub use sim_base::c_api::c_character_creation_customizations::Choice;
pub use sim_base::c_api::c_character_creation_customizations::Icon;
pub use sim_base::c_api::c_character_creation_customizations::OptionRecord;
pub use sim_base::c_api::c_character_creation_customizations::PublishedValue;
pub(crate) mod barber;
mod memory;
mod rules;

pub use memory::ChoiceMemory;
pub use rules::Selection;
