#[cfg(feature = "casc")]
pub(super) use sim_loading::blizzard_ui_sync::pinned::sync_retail_to;
#[cfg(not(feature = "casc"))]
pub(super) use sim_loading::blizzard_ui_sync::pinned::sync_retail_to;
#[cfg(feature = "casc")]
pub(super) use sim_loading::blizzard_ui_sync::pinned::sync_to;
#[cfg(not(feature = "casc"))]
pub(super) use sim_loading::blizzard_ui_sync::pinned::sync_to;
