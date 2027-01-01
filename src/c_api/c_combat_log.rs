//! Combat-log filter records, the object predicate and the restriction query.

#[cfg(feature = "rest-policy-flags")]
pub(crate) use sim_social::c_api::c_combat_log::register_restriction;
pub(crate) mod filter_records;
