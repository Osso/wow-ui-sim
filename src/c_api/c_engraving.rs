//! `C_Engraving` of Mists, Era and Anniversary over `SimState::engraving`.
//! Declarations: EngravingInfoDocumentation.lua.
pub(crate) use sim_items::c_api::c_engraving::register;
mod admin;

pub(crate) use admin::register_admin;
