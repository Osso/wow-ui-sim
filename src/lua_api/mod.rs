//! Lua API bindings implementing WoW's addon API.

pub(crate) mod addon_modules;
mod addon_scan;
pub mod animation;
mod builtin_frames;
pub mod cast_completion;
#[cfg(feature = "retail-12-0-5")]
mod cast_success;
pub(crate) mod channeling;
pub mod chat_init;
pub(crate) mod client_events;
mod diagnostics;
pub(crate) mod editbox_update;
mod env;
mod env_convert;
mod env_events;
mod env_init;
mod env_lifecycle;
mod env_rilua;
mod env_runtime;
pub(crate) mod event_callback_lists;
pub(crate) use env_runtime::set_display_size_from_lua;
pub(crate) mod execution_budget;
pub(crate) mod frame;
pub(crate) mod frame_substates;
pub(crate) mod game_data;
pub(crate) mod global_colors;
pub(crate) mod global_slots;
pub mod globals;
pub(crate) mod handler_timing;
#[cfg(feature = "retail-12-0-7")]
mod host_chat_events;
#[cfg(feature = "retail-12-0-7")]
pub mod host_chat_inputs;
#[cfg(feature = "retail-12-0-7")]
mod host_url_texture_events;
pub mod hot_literals;
mod key_dispatch;
mod layout;
pub(crate) mod loader_env;
pub(crate) mod manual_clock;
mod manual_timers;
pub mod message_frame;
pub(crate) mod methods;
pub(crate) mod mouseover;
pub(crate) mod on_update;
#[cfg(any(
    feature = "retail-12-0-7",
    feature = "client-wowforever",
    classic_client_api
))]
pub mod performance_inputs;
#[cfg(feature = "client-wrath")]
mod placed_frames;
pub(crate) mod rect_geometry;
#[cfg(test)]
mod reload_factory_tests;
pub(crate) mod script_helpers;
#[cfg(feature = "forbidden-aspects")]
pub(crate) mod script_object_transfer;
pub(crate) mod sim_substates;
pub mod simple_html;
#[cfg(feature = "retail-12-0-7")]
mod unsupported_unit_inputs;
#[cfg(feature = "retail-12-0-5")]
pub use cast_success::CastSuccess;
pub(crate) mod spellcast_events;
pub(crate) mod start_pools;
pub mod state;
mod state_defaults;
pub(crate) mod state_frame_level;
mod state_hit_grid;
mod state_raise;
pub(crate) mod state_render;
pub(crate) mod state_types;
pub(crate) mod string_format;
pub(crate) mod string_format_legacy;
pub(crate) mod taint;
pub(crate) mod talent_state;
mod timer_dispatch;
pub(crate) mod timer_layout;
mod timer_processing;
pub mod tooltip;
pub(crate) mod tracked_recipes;
pub(crate) mod warnings;
pub mod workarounds;
pub(crate) mod workarounds_editmode;
pub(crate) mod wrath_arguments;

// Re-export public types
pub(crate) use env::WowLuaAppData;
pub use env::WowLuaEnv;
pub use frame::methods::button_anchor_hierarchy::refresh_button_font;
pub use frame::methods::forbidden_aspects::input_propagation_forced;
pub use frame::methods::widgets::set_slider_value_from_drag;
pub use globals::global_frames::hide_runtime_hidden_frames;
pub use globals::real::cursor_picture::{CursorPicture, cursor_picture};
pub use globals::real::screenshot::ScreenshotRequest;
pub use layout::{
    LayoutRect, anchor_position, compute_frame_rect, frame_position_from_anchor, get_parent_depth,
};
pub use loader_env::LoaderEnv;
pub use message_frame::MessageFrameData;
pub use methods::{borrow_state, frame_id_from_stack};
pub use on_update::OnUpdateStageTimings;
pub use script_helpers::call_error_handler_state;
pub use simple_html::SimpleHtmlData;
pub use state::{
    AddonEnableSnapshot, AddonInfo, AdventureMapInset, AdventureMapQuestInfo,
    AdventureMapQuestOffer, AdventureMapQuestPortrait, AdventureMapState, AdventureMapZoneChoice,
    AlliedRaceInfo, AlliedRaceRacialAbility, ArtifactInfo, AzeriteEmpoweredItemState,
    AzeriteEmpoweredPowerText, AzeriteEmpoweredSelectionKey, AzeriteItemState,
    BarberShopAlternateFormRace, BarberShopCategory, BarberShopCharacterData, BarberShopOption,
    BarberShopState, FactionParagonInfo, HousingState, ItemLocationData, LossOfControlInfo,
    MajorFactionData, PendingTimer, ProfessionQualityInfo, RenownLevelInfo, SimState,
    SpellFlyoutInfo, SpellFlyoutSlot, tick_party_health,
};
pub use tooltip::TooltipData;

// Crate-internal re-exports
pub(crate) use env::next_timer_id;
pub use env_runtime::UI_REFERENCE_HEIGHT;
