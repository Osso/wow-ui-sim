pub mod admin_fields;
pub mod ambiguate;
pub mod arena_season;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub mod battle_net_account;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub mod battle_net_friends;
pub mod bnet_blocked_list;
#[cfg(not(feature = "client-wrath"))]
pub mod bnet_friend_index;
pub mod channel_invites;
#[cfg(not(feature = "client-wrath"))]
pub mod chat_old_commands;
pub mod chat_type_index;
pub mod classic_character_select;
#[cfg(classic_client_api)]
pub mod classic_inspect_pvp;
pub mod cursor_model;
pub mod display_channels;
#[cfg(not(feature = "client-wrath"))]
pub mod exception_report;
pub mod glue_background;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub mod glue_character_season;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub mod glue_connection;
pub(crate) mod glue_enter_world;
pub(crate) mod glue_save_character_order;
pub(crate) mod glue_select_character;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod glue_selection;
pub mod glue_state;
pub mod glue_vas_lock;
#[cfg(not(feature = "client-wrath"))]
pub mod group_finder_old_queries;
pub(crate) mod group_role_counts;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod guild_invites;
pub mod guild_logo;
pub mod guild_membership;
#[cfg(not(feature = "client-wrath"))]
pub mod guild_old_queries;
#[cfg(community_api)]
pub mod guild_rewards;
pub mod guild_tabard;
#[cfg(feature = "interaction-dialogs")]
pub mod interaction_dialogs;
pub mod legacy_guild_roster;
pub mod lfd_deserter;
pub mod lfd_role_restrictions;
#[cfg(group_finder_api)]
pub mod lfd_role_shortage;
#[cfg(group_finder_api)]
pub mod lfg_completion;
pub mod lfg_ready_check;
pub mod lfg_role_check;
#[cfg(feature = "client-mists")]
pub mod mists_pvp_queues;
pub mod mouse_probes;
#[cfg(feature = "retail-12-0-5")]
pub mod nameplate_display;
pub mod party_ai;
pub mod protected_globals;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod pvp_talent_info;
#[cfg(not(feature = "client-wrath"))]
pub mod raid_profiles;
#[cfg(feature = "raid-target-removal")]
pub mod raid_targets;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub mod recent_allies_location;
#[cfg(feature = "client-wrath")]
pub mod recruit_a_friend;
pub mod stdlib_arguments;
pub mod texture_result;
pub mod unit_roles;
pub mod unit_roles_assignment;
pub mod unit_secret_predicates;
pub mod voice_chat_probes;
#[cfg(not(feature = "client-wrath"))]
pub mod war_games;
#[cfg(feature = "client-wrath")]
pub mod wrath_arena_teams;
#[cfg(feature = "client-wrath")]
pub mod wrath_autocomplete;
#[cfg(feature = "client-wrath")]
pub mod wrath_calendar;
#[cfg(feature = "client-wrath")]
pub mod wrath_friends;
#[cfg(feature = "client-wrath")]
pub mod wrath_globals;
pub mod wrath_guild_info;
#[cfg(feature = "client-wrath")]
pub mod wrath_legacy_lfg;
#[cfg(feature = "client-wrath")]
pub mod wrath_raid_browser;
#[cfg(feature = "client-wrath")]
pub mod wrath_spellbook;
#[cfg(feature = "client-wrath")]
pub mod wrath_voice;

pub mod tabard_vendor;
