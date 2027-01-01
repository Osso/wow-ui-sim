/// The number of casts that the supplied reagents of a spell permit; `None` for a spell without
/// reagents. No client table of the simulator has the reagents of a spell, and only these clients
/// have an input for them.
#[cfg(modern_retail_api)]
pub(crate) use super::c_spell_counts::reagent_casts;
pub(crate) use sim_base::c_api::item_count::action_item_count;
#[cfg(not(modern_retail_api))]
pub(crate) use sim_base::c_api::item_count::reagent_casts;
pub(crate) use sim_base::c_api::item_count::stacks;
