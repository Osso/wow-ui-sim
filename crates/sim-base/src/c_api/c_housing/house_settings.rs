#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HouseSettingsRequest {
    pub cosmetic_owner_guid: String,
    pub access_flags: u32,
}

#[derive(Clone, Debug, Default)]
pub struct HouseSettingsState {
    // Clean-room 2026-12-20 item 16: starts at zero. No inbound commit is modeled.
    pub access_flags: u32,
    pub outbound_requests: Vec<HouseSettingsRequest>,
}
