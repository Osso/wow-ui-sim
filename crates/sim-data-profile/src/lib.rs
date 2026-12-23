//! Profile-selected generated catalogs. Selection is forwarded by wow-ui-sim.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CvarProfile {
    pub default: Option<&'static str>,
    pub flags: u8,
}

#[cfg_attr(feature = "client-wowforever", path = "../data/atlas_wowforever.rs")]
#[cfg_attr(not(feature = "client-wowforever"), path = "../data/atlas.rs")]
pub mod atlas_data;
#[cfg_attr(
    feature = "client-wowforever",
    path = "../data/atlas_elements_wowforever.rs"
)]
#[cfg_attr(not(feature = "client-wowforever"), path = "../data/atlas_elements.rs")]
pub mod atlas_elements;
#[cfg_attr(
    feature = "client-wowforever",
    path = "../data/global_strings_wowforever.rs"
)]
#[cfg_attr(feature = "client-mists", path = "../data/global_strings_mists.rs")]
#[cfg_attr(feature = "client-ptr", path = "../data/global_strings_ptr.rs")]
#[cfg_attr(
    all(feature = "retail-12-1-5", not(feature = "client-ptr")),
    path = "../data/global_strings_retail.rs"
)]
#[cfg_attr(
    any(feature = "client-era", feature = "client-anniversary"),
    path = "../data/global_strings_classic.rs"
)]
#[cfg_attr(
    not(any(
        feature = "client-wowforever",
        feature = "client-mists",
        feature = "retail-12-1-5",
        feature = "client-ptr",
        feature = "client-era",
        feature = "client-anniversary"
    )),
    path = "../data/global_strings.rs"
)]
pub mod global_strings;

#[cfg(all(feature = "retail-12-1-5", not(feature = "client-ptr")))]
#[path = "../data/global_strings_flags_retail.rs"]
pub mod global_string_flags_retail;

#[cfg_attr(feature = "profile-retail", path = "../data/cvar_info_retail.rs")]
#[cfg_attr(feature = "client-ptr", path = "../data/cvar_info_ptr.rs")]
#[cfg_attr(
    feature = "client-wowforever",
    path = "../data/cvar_info_wowforever.rs"
)]
pub mod cvar_info;

#[cfg_attr(feature = "profile-retail", path = "../data/cvar_profile_retail.rs")]
#[cfg_attr(feature = "client-ptr", path = "../data/cvar_profile_ptr.rs")]
#[cfg_attr(
    feature = "client-wowforever",
    path = "../data/cvar_profile_wowforever.rs"
)]
pub mod cvar_profile;

#[cfg_attr(feature = "profile-retail", path = "../data/api_profile_retail.rs")]
#[cfg_attr(feature = "client-ptr", path = "../data/api_profile_ptr.rs")]
#[cfg_attr(
    feature = "client-wowforever",
    path = "../data/api_profile_wowforever.rs"
)]
pub mod api_profile;
#[rustfmt::skip]
#[cfg_attr(feature = "profile-retail", path = "../data/item_effects_retail.rs")]
#[cfg_attr(feature = "client-ptr", path = "../data/item_effects_ptr.rs")]
#[cfg_attr(feature = "client-wrath", path = "../data/item_effects_wrath.rs")]
#[cfg_attr(feature = "client-mists", path = "../data/item_effects_mists.rs")]
#[cfg_attr(feature = "client-era", path = "../data/item_effects_era.rs")]
#[cfg_attr(
    feature = "client-anniversary",
    path = "../data/item_effects_anniversary.rs"
)]
#[cfg_attr(
    feature = "client-wowforever",
    path = "../data/item_effects_wowforever.rs"
)]
pub mod item_effects;

#[cfg(all(feature = "profile-retail", not(feature = "client-ptr")))]
#[path = "../data/scripted_animation_effects_retail.rs"]
pub mod scripted_animation_effects;

#[rustfmt::skip]
#[cfg(all(feature = "profile-retail", feature = "retail-12-1-5"))]
#[path = "../data/ui_map_assignments_retail.rs"]
pub mod ui_map_assignments;

#[path = "../data/area_table_retail.rs"]
pub mod area_table_retail;

#[cfg(feature = "profile-retail")]
#[path = "../data/area_names_retail.rs"]
pub mod area_names_retail;

#[path = "../data/global_colors_retail.rs"]
pub mod global_colors_retail;

#[cfg(feature = "aura-containers")]
#[path = "../data/spell_aura_secrecy.rs"]
pub mod spell_aura_secrecy;

// PTR compiles the Retail models. No PTR export is known to equal these Retail
// DB2 rows, so PTR reads empty tables.
#[cfg(feature = "client-ptr")]
#[path = "ptr_empty/achievement_summary.rs"]
pub mod achievement_summary_retail;
#[cfg(feature = "client-ptr")]
#[path = "ptr_empty/area_names.rs"]
pub mod area_names_retail;
#[cfg(feature = "client-ptr")]
#[path = "ptr_empty/scripted_animation_effects.rs"]
pub mod scripted_animation_effects;
#[cfg(feature = "client-ptr")]
#[path = "ptr_empty/ui_map_assignments.rs"]
pub mod ui_map_assignments;

#[cfg(test)]
mod cvar_info_tests;
#[cfg(test)]
mod item_effect_tests;

#[cfg(feature = "profile-retail")]
#[rustfmt::skip]
#[path = "../data/achievement_summary_retail.rs"]
pub mod achievement_summary_retail;

#[cfg(feature = "client-wowforever")]
#[rustfmt::skip]
#[path = "../data/achievement_catalog_wowforever.rs"]
pub mod achievement_catalog_wowforever;
