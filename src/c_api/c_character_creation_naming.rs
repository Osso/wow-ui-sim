pub(crate) use sim_housing::c_api::c_character_creation_naming::register;
pub(super) use sim_housing::c_api::c_character_creation_naming::update_validation_registration;
mod validator;
pub use validator::NameListMatch;
