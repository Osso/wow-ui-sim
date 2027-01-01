//! Local-player tabard DTOs from existing guild-logo colors and supplied numeric metadata.
//!
//! Filename-to-fileID/style conversion is not inferred. Until the host supplies
//! both numeric fields, the documented optional query result is unavailable.

#[cfg(modern_retail_api)]
pub mod preferred_play;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuildRequest {
    Demote(String),
    SetLeader(String),
    Disband,
    SetNote {
        guid: String,
        note: String,
        is_public: bool,
    },
    RemoveMember(String),
    #[cfg(community_api)]
    RefreshRewards,
}

#[derive(Debug, Default)]
pub struct GuildRequestInputs {
    pub action_disabled: bool,
    pub transport_available: bool,
    pub submitted: Vec<GuildRequest>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuildTabardMetadata {
    pub emblem_file_id: u32,
    pub emblem_style: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GuildRenameStatus {
    pub is_name_change_enabled: bool,
    pub is_player_guild_master: bool,
    pub refund_eligible_end_time: f64,
    pub next_rename_time: f64,
    pub rename_price: f64,
    pub refund_amount: f64,
    pub current_guild_money: f64,
    pub result: f64,
    pub old_guild_name: String,
    pub reserved_name: String,
    pub reserved_name_expiration_time: f64,
}

pub type GuildRecipeQuery = (i32, i32, Option<i32>);

// GuildNews.xml uses the ordered, one-based filter IDs through 9.
pub const NEWS_FILTER_COUNT: usize = 9;
