use crate::client_profile::{ACTIVE, ClientProfile};

pub(super) fn supports_profile() -> bool {
    ACTIVE != ClientProfile::Wrath
}
