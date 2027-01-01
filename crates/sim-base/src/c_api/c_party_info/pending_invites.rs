use serde::Deserialize;

#[derive(Clone, Debug, Default)]
pub struct PendingInviteConfirmations {
    pub invites: Vec<PendingInviteConfirmation>,
    #[cfg(any(modern_retail_api, classic_client_api))]
    pub outgoing: Option<super::outgoing_invites::OutgoingInvite>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingInviteConfirmation {
    pub id: String,
    #[serde(default)]
    pub confirmation_type: i32,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub guid: String,
    #[cfg(modern_retail_api)]
    #[serde(default)]
    pub roles_invalid: bool,
    /// Role tokens the applicant selected: TANK, HEALER, DAMAGER.
    #[cfg(classic_client_api)]
    #[serde(default)]
    pub roles: Vec<String>,
    #[serde(default)]
    pub will_convert_to_raid: bool,
    pub level: Option<i32>,
    pub spec: Option<i32>,
    pub item_level: Option<f64>,
    #[serde(default)]
    pub is_cross_faction: bool,
    pub player_faction_group: Option<String>,
    pub localized_faction: Option<String>,
    #[serde(default)]
    pub invalid_queues: Vec<InvalidQueueInfo>,
    #[serde(default)]
    pub referral: InviteReferralInfo,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvalidQueueInfo {
    pub queue_type: Option<String>,
    pub map_name: Option<String>,
    pub battlefield_type: Option<String>,
    pub team_size: Option<i32>,
    pub is_brawl: Option<bool>,
    #[serde(default)]
    pub lfg_ids: Vec<i32>,
    pub lfg_list_id: Option<i64>,
    pub activity_id: Option<i64>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InviteReferralInfo {
    pub guid: Option<String>,
    pub name: Option<String>,
    pub relationship: Option<i32>,
    #[serde(default)]
    pub is_quick_join: bool,
    pub club_id: Option<i64>,
}
