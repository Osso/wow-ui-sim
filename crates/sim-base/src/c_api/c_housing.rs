//! `C_Housing` and `C_HousingBlueprint` probes backed by `SimState.housing`.
//!
//! The simulator does not model the full War Within housing service yet, but it
//! already keeps house-favor display state. These 12.1 probes expose a small,
//! deterministic local contract: tests or future service glue may mark the
//! player as being inside an owned house and/or plot, `ResetHouse` clears local
//! housing/favor state, and blueprint import/export calls produce simulator
//! share codes that can be round-tripped in tests.

/// Supplied spatial housing state, independent of ownership.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HousingArea {
    HouseInterior,
    PlotExterior,
}
pub mod catalog;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod decor_instance;
#[cfg(modern_retail_api)]
pub mod dye_preview;
#[cfg(modern_retail_api)]
pub mod editing_input;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod editor;
#[cfg(modern_retail_api)]
pub(crate) mod editor_observations;
pub mod exterior;
#[cfg(feature = "housing-inspect-mode")]
pub mod inspect_mode;
#[cfg(feature = "housing-room-queries")]
pub mod layout;
#[cfg(modern_retail_api)]
pub mod layout_rooms;
#[cfg(feature = "housing-host-state")]
pub mod location;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod neighborhood;
#[cfg(modern_retail_api)]
pub mod neighborhood_roster;
#[cfg(modern_retail_api)]
pub mod plot_purchase;
#[cfg(modern_retail_api)]
pub mod room_requests;
#[cfg(modern_retail_api)]
pub mod service_requests;

pub mod current_house;
#[cfg(not(feature = "client-wrath"))]
pub mod house_finder;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod house_settings;
#[cfg(modern_retail_api)]
pub mod room_customization;
