//! Profile/epoch selection stays above the feature-neutral event crate.
use crate::client_profile::ACTIVE;
use crate::client_profile::ClientProfile;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::event::valid_events::callback_eligible;
pub use sim_base::event::valid_events::is_callback_event;
pub use sim_base::event::valid_events::is_registerable_event;

/// The answer of `C_EventUtils.IsEventValid`. VERIFIED on Retail, PTR, Forever and Mists
/// (clean-room 413): the letter case has no effect, and a name that only the callback functions
/// know gives false.
pub fn is_frame_event(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    let both = matches!(
        name.as_str(),
        "COMBAT_LOG_EVENT" | "COMBAT_LOG_EVENT_UNFILTERED" | "ENCOUNTER_STATE_CHANGED"
    );
    let callback_only = ACTIVE != ClientProfile::Wrath && is_callback_event(&name);
    both || (!callback_only && is_registerable_event(&name))
}
