//! Vehicle seat and seat-indicator model. Retail/Forever UnitDocumentation declare
//! byte-identical blocks, and the classic captures list the same names; the original consumer is
//! Blizzard_UIPanels_Game/Shared/VehicleSeatIndicator.lua (SetupVehicle, Update, OnClick).
//! Host inputs: `A_Admin.SetVehicleUIIndicator` (indicator art/layout) and
//! `A_Admin.EnterVehicle` (seats, the player's seat and the UNIT_ENTERED_VEHICLE payload).
//! INFERRED: seat switches and ejections apply locally (server-response stand-ins)
//! and notify VEHICLE_PASSENGERS_CHANGED, the event the indicator refreshes on (R9-5).

pub use sim_base::lua_api::globals::real::vehicle_seats::VehicleIndicator;
pub use sim_base::lua_api::globals::real::vehicle_seats::VehiclePitch;
pub use sim_base::lua_api::globals::real::vehicle_seats::VehicleSeat;
pub use sim_base::lua_api::globals::real::vehicle_seats::VehicleSeatState;
pub(crate) use sim_combat::lua_api::globals::real::vehicle_seats::register_all;
mod inputs;
pub(crate) mod pitch;

pub(crate) use inputs::{admin_enter_vehicle, admin_set_vehicle_ui_indicator};
