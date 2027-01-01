//! Raid Finder service availability supplied by the simulator environment.

use crate::client_profile::{ACTIVE, ClientProfile};

/// INFERRED stock service availability, not a native observation.
pub(crate) fn stock_lfr_availability() -> Option<bool> {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Mists => Some(true),
        ClientProfile::WowForever | ClientProfile::Era | ClientProfile::Anniversary => Some(false),
        ClientProfile::Wrath => None,
    }
}
