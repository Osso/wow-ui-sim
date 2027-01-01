pub mod action_macros;
pub mod c_cursor;
#[cfg(any(
    feature = "nameplate-configuration",
    feature = "nameplate-hit-test-insets"
))]
pub mod c_nameplate_manager;
pub mod c_pet_journal;
pub mod c_reforge;
pub mod c_roleset;
pub mod c_texture;
pub mod c_tooltip_info_totem;
pub mod classic_bag_slots;
#[cfg(not(modern_retail_api))]
pub mod classic_tracking;
pub mod forever_talents;
pub mod item_descriptor;
pub mod mount_filters;
pub mod pet_orders;
pub mod quest_objectives;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod scenario_observations;
#[cfg(not(feature = "client-wrath"))]
pub mod scripted_animations;
pub mod spell_overrides;
pub mod talent_spell;
pub mod tooltip_data;
pub mod ui_widget_manager;
pub use talent_spell::spell_id_for_talent;
pub mod c_toy_box_info;
pub mod c_ui_color;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod classic_professions;
pub mod container_inventory;
pub mod cursor_hold;
pub mod cursor_return;
pub mod helpers;
pub mod item_location;
pub mod item_spell;
pub mod item_upgrade_eligibility;
pub mod item_upgrade_preview;
#[cfg(feature = "client-mists")]
pub mod mists_glyphs;
pub mod number_argument;
pub mod on_update_modes;
pub mod permanent_shims;
pub mod private_aura_anchors;
pub mod private_aura_data;
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
pub mod profession_catalog;
pub mod tooltip_getter_args;
pub mod unit_aura_access;
pub mod url_texture_inputs;
pub(crate) use helpers::ensure_namespace;
pub(crate) use helpers::parse_numeric_string;
