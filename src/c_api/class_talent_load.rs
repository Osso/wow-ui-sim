pub(crate) use sim_combat::c_api::class_talent_load::publish_applied_load;
pub(crate) use sim_combat::c_api::class_talent_load::roll_back;
#[cfg(all(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "retail-12-1-5"
))]
pub(crate) use sim_combat::c_api::class_talent_load::send_whole_tree;
