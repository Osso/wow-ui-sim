//! Profile-independent generated catalogs, shared by all client builds.
//!
//! Item catalogs are committed exactly as their generators write them, so
//! `rustfmt::skip` keeps cargo fmt from rewriting them; rustfmt also aborts
//! on `item_spec_inputs.rs` with a terabyte allocation.

#[path = "../data/blizzard/class_talent_trees.rs"]
pub mod class_talent_trees;
#[path = "../data/blizzard/currencies.rs"]
pub mod currencies;
#[path = "../data/blizzard/currency_containers.rs"]
pub mod currency_containers;
#[rustfmt::skip]
#[path = "../data/blizzard/currency_transfer.rs"]
pub mod currency_transfer;
#[rustfmt::skip]
#[path = "../data/blizzard/encounter_events.rs"]
pub mod encounter_events;
#[path = "../data/blizzard/encounter_journal.rs"]
pub mod encounter_journal_data;
#[path = "../data/blizzard/garrison_auto_followers.rs"]
pub mod garrison_auto_followers;
#[path = "../data/blizzard/garrison_auto_spell.rs"]
pub mod garrison_auto_spell;
pub mod garrison_buildings;
#[path = "../data/blizzard/garrison_currency.rs"]
pub mod garrison_currency;
#[path = "../data/blizzard/garrison_follower_xp.rs"]
pub mod garrison_follower_xp;
pub mod garrison_followers;
pub mod garrison_missions;
mod garrison_rows;
pub mod garrison_shipments;
#[rustfmt::skip]
#[path = "../data/blizzard/gem_items.rs"]
pub mod gem_items;
#[rustfmt::skip]
#[path = "../data/blizzard/item_categories.rs"]
pub mod item_categories;
#[rustfmt::skip]
#[path = "../data/blizzard/item_classifiers.rs"]
pub mod item_classifiers;
#[rustfmt::skip]
#[path = "../data/blizzard/item_children.rs"]
pub mod item_children;
#[rustfmt::skip]
#[path = "../data/blizzard/item_cursor_grid.rs"]
pub mod item_cursor_grid;
#[rustfmt::skip]
#[path = "../data/blizzard/item_enchants.rs"]
pub mod item_enchants;
#[rustfmt::skip]
#[path = "../data/blizzard/item_spell_metadata.rs"]
pub mod item_spell_metadata;
#[rustfmt::skip]
#[path = "../data/blizzard/item_spell_ranges.rs"]
pub mod item_spell_ranges;
#[rustfmt::skip]
#[rustfmt::skip]
#[path = "../data/blizzard/item_spec_inputs.rs"]
pub mod item_spec_inputs;
#[rustfmt::skip]
#[path = "../data/blizzard/items.rs"]
pub mod items;
#[path = "../data/blizzard/manifest_interface_data.rs"]
pub mod manifest_interface_data;
#[path = "../data/blizzard/map_art.rs"]
pub mod map_art;
#[path = "../data/blizzard/map_challenge_modes.rs"]
pub mod map_challenge_modes;
#[path = "../data/blizzard/mythic_plus_season_maps.rs"]
pub mod mythic_plus_season_maps;
#[path = "../data/blizzard/perks_categories.rs"]
pub mod perks_categories;
#[path = "../data/blizzard/pet_talent_trees.rs"]
pub mod pet_talent_trees;
#[rustfmt::skip]
#[path = "../data/blizzard/profession_rows.rs"]
pub mod profession_rows;
pub mod profession_item_overrides;
#[path = "../data/blizzard/profession_spec_reminders.rs"]
pub mod profession_spec_reminders;
#[path = "../data/blizzard/quest_ui_map.rs"]
pub mod quest_ui_map;
#[path = "../data/blizzard/spec_display_spells.rs"]
pub mod spec_display_spells;
#[path = "../data/blizzard/specializations.rs"]
pub mod specializations;
#[path = "../data/blizzard/spell_descriptions.rs"]
pub mod spell_descriptions;
#[path = "../data/blizzard/spell_effects.rs"]
pub mod spell_effects;
#[path = "../data/blizzard/traits.rs"]
pub mod traits;
#[path = "../data/blizzard/ui_maps.rs"]
pub mod ui_maps;
#[rustfmt::skip]
#[path = "../data/blizzard/ui_map_help_text_positions.rs"]
pub mod ui_map_help_text_positions;
#[rustfmt::skip]
#[path = "../data/blizzard/ui_map_help_text_positions_forever.rs"]
pub mod ui_map_help_text_positions_forever;
