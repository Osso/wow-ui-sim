//! R88n.6 (Retail 70688): ordinary descriptor/object readers and result shape.
//! The original callback route is declared; native dispatch timing is inferred.

use sim_base::c_api::c_tooltip_comparison::ItemIdentity;
pub mod bag_partner;
pub mod model;
pub(crate) use model::supported_slots;
