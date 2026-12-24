#[cfg(feature = "fullscreen-browser-close")]
use super::permanent_shims::c_browser;
use super::permanent_shims::{c_fog_of_war, c_nameplate};
use super::{
    c_allied_races, c_ardenweald_gardening, c_arrow_callout_manager, c_artifact_relic_forge_ui,
    c_artifact_ui, c_azerite_empowered_item, c_azerite_essence, c_azerite_item, c_barber_shop,
    c_cursor, c_major_factions, c_map, c_map_exploration_info, c_paper_doll_info,
    c_player_interaction_manager, c_spell, c_spell_diminish, c_widget,
};

use rilua::LuaResult;
use rilua::vm::state::LuaState;

fn register_profile_spell_tables(state: &mut LuaState) -> LuaResult<()> {
    super::voice_provider_enum::register(state);
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        super::c_input_interface_style::register(state)?;
    }
    #[cfg(feature = "client-wowforever")]
    super::c_gamepad_ui::register(state)?;
    register_gamepad_tables(state)?;
    #[cfg(any(feature = "client-wowforever", feature = "client-ptr"))]
    super::c_edit_mode::register(state)?;
    register_edit_mode_cache(state)?;
    #[cfg(any(feature = "client-wowforever", feature = "client-ptr"))]
    super::gamepad_action_bar_constants::register(state);
    #[cfg(feature = "client-wowforever")]
    register_forever_profile_tables(state)?;
    super::reincarnation::register(state)?;
    Ok(())
}

/// Shipped declarations/consumers support the 11 cache members on
/// Retail, PTR, Forever, Mists, Era and Anniversary. Wrath has no Edit
/// Mode entry or Edit Mode declarations, so it publishes none. No
/// `__LoadCache` is published (VERIFIED Q1).
fn register_edit_mode_cache(state: &mut LuaState) -> LuaResult<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
            | crate::client_profile::ClientProfile::Mists
            | crate::client_profile::ClientProfile::Era
            | crate::client_profile::ClientProfile::Anniversary
    ) {
        super::c_edit_mode_cache::register(state)?;
    }
    Ok(())
}

#[cfg(feature = "client-wowforever")]
fn register_forever_profile_tables(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE != ClientProfile::WowForever {
        return Ok(());
    }
    super::forever_finite_constants::register(state);
    super::forever_tutorial_and_names::register(state)
}

fn register_gamepad_tables(state: &mut LuaState) -> LuaResult<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
        super::c_game_pad_retail::register(state)?;
    }
    #[cfg(any(feature = "client-wowforever", feature = "client-ptr"))]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        super::c_game_pad::register(state)?;
    }
    Ok(())
}

pub(crate) fn register_spell_and_widget_tables(state: &mut LuaState) -> LuaResult<()> {
    register_profile_spell_tables(state)?;
    #[cfg(feature = "client-wowforever")]
    super::c_swing_timer::register(state)?;
    #[cfg(feature = "client-wowforever")]
    super::c_flyout::register(state)?;
    c_spell::register_c_spell_surface(state)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    super::c_spell_deadly_debuff::register(state)?;
    super::target_spell::register(state)?;
    // INFERRED: R88ah's 70631 behavior applies to the 70268 declarations and enum.
    #[cfg(classic_client_api)]
    super::mists_r88ah::register_spell_visibility(state)?;
    // Forever 70707 MountJournalDocumentation.lua:234,249. INFERRED shared identity lookup.
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    super::c_mount_spell_lookup::register(state)?;
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    super::c_mount_item::register(state)?;
    c_spell_diminish::register_c_spell_diminish_surface(state)?;
    c_widget::register_c_widget_surface(state)
}

pub(crate) fn register_item_power_tables(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    super::c_loot_journal::register(state)?;
    super::c_tooltip_comparison::register(state)?;
    super::c_garrison_currency::register(state)?;
    super::c_garrison_follower_xp::register(state)?;
    super::c_garrison_combat_log_spell::register(state)?;
    super::c_scrapping_machine::register(state)?;
    super::c_perks_categories::register(state)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    super::c_perks_program::register(state)?;
    super::perks_activities::register(state)?;
    super::c_legendary_crafting::register(state)?;
    super::c_transmog_latest::register(state)?;
    super::transmog_custom_set_import::register(state)?;
    super::weapon_enchants::register(state)?;
    c_paper_doll_info::register_c_paper_doll_info_surface(state)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    super::ranged_slot::register(state)?;
    c_artifact_ui::register_c_artifact_ui_surface(state)?;
    c_artifact_relic_forge_ui::register_c_artifact_relic_forge_ui_surface(state)?;
    c_azerite_item::register_c_azerite_item_surface(state)?;
    c_azerite_essence::register_c_azerite_essence_surface(state)?;
    c_azerite_empowered_item::register_c_azerite_empowered_item_surface(state)
}

pub(crate) fn register_character_progression_tables(state: &mut LuaState) -> LuaResult<()> {
    super::trait_group_display::register(state)?;
    super::trait_group_currency::register(state)?;
    super::quest_difficulty::register(state)?;
    super::c_pet_talent_tree::register(state)?;
    #[cfg(ptr_forever_api)]
    super::c_pet_forever::register(state)?;
    super::c_prof_specs_reminders::register(state)?;
    super::c_prof_specs_skill_lines::register(state)?;
    #[cfg(feature = "client-wowforever")]
    super::c_skill_info::register(state)?;
    super::c_prof_specs_tab_state::register(state)?;
    #[cfg(feature = "profession-spec-paths")]
    super::c_prof_specs_get_children_for_path::register(state)?;
    #[cfg(feature = "profession-spec-paths")]
    super::c_prof_specs_path_queries::register(state)?;
    super::c_player_info_name_policy::register(state)?;
    super::c_player_info_guid::register(state)?;
    super::c_player_inventory_visibility::register(state)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    super::c_wow_survey::register_c_wow_survey_surface(state)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    super::c_expansion_trial::register_c_expansion_trial_surface(state)?;
    c_barber_shop::register_c_barber_shop_surface(state)?;
    c_cursor::register_c_cursor_surface(state)?;
    c_major_factions::register_c_major_factions_surface(state)?;
    super::c_lfg_list_roles::register(state)?;
    super::c_lfg_list_members::register_retail(state)?;
    c_allied_races::register_c_allied_races_surface(state)
}

pub(crate) fn register_interaction_tables(state: &mut LuaState) -> LuaResult<()> {
    super::combat_audio_spec_setting_enum::register(state);
    register_interaction_store_voice(state)?;
    register_interaction_combat(state)?;
    register_interaction_crafting(state)?;
    register_interaction_social_log(state)?;
    register_interaction_appearance(state)
}

fn register_interaction_store_voice(state: &mut LuaState) -> LuaResult<()> {
    super::c_account_info::register(state)?;
    super::c_dungeon_score_rarity::register(state)?;
    super::c_quest_offer::register(state)?;
    super::c_store_secure::register(state)?;
    super::c_store_glue::register(state)?;
    super::store_public_eligibility::register(state)?;
    super::c_shared_character_services::register(state)?;
    super::c_trophy::register(state)?;
    #[cfg(feature = "client-wowforever")]
    {
        super::ensure_namespace(state, "C_TalkingHead")?;
        super::ensure_namespace(state, "C_Trophy")?;
    }
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    super::c_end_of_match_ui::register(state)?;
    super::c_voice_chat_login::register(state)?;
    super::c_voice_chat_activity::register(state)?;
    super::c_voice_chat_settings::register(state)?;
    super::c_voice_chat_devices::register(state)?;
    #[cfg(feature = "client-wowforever")]
    super::c_voice_chat_volume::register(state)?;
    Ok(())
}

fn register_interaction_combat(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(feature = "retail-12-0-0")]
    super::c_voice_chat_volume::register(state)?;
    #[cfg(feature = "retail-12-0-0")]
    register_retirement_successors(state)?;
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    register_addon_chat_senders(state)?;
    #[cfg(feature = "client-retail")]
    super::c_talking_head::register(state)?;
    #[cfg(feature = "client-wowforever")]
    super::c_combat_log::register_publication(state)?;
    #[cfg(feature = "rest-policy-flags")]
    {
        super::c_combat_log::register_restriction(state)?;
        super::c_limited_input::register(state)?;
    }
    super::combat_audio_enabled::register(state)?;
    #[cfg(classic_client_api)]
    register_classic_combat_audio_alerts(state)?;
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    super::c_combat_audio_alert::register(state)?;
    #[cfg(feature = "retail-12-0-0")]
    super::c_combat_text::register(state)?;
    #[cfg(feature = "encounter-warning-settings")]
    super::c_encounter_warnings::register_settings(state)?;
    Ok(())
}

#[cfg(classic_client_api)]
fn register_classic_combat_audio_alerts(state: &mut LuaState) -> LuaResult<()> {
    // INFERRED: Era and Anniversary behave as Mists; their manager and API
    // declarations are byte-identical to the Mists cache.
    // INFERRED: R88ah's 70631 behavior applies to the 70268 Mists cache.
    super::mists_r88ah::register_combat_audio_alert(state)?;
    // INFERRED: R88ai's 70631 spec-setting behavior applies to the 70268 Mists
    // cache, whose declarations, enums and default constants match.
    super::mists_r88ai::register(state)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn register_addon_chat_senders(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(feature = "client-wowforever")]
    super::addon_messages::register_chat(state)?;
    #[cfg(feature = "retail-12-0-0")]
    {
        super::addon_messages::register_retail_chat(state)?;
        super::addon_messages::register_chat_logged(state)?;
    }
    super::addon_messages::register_commentator_chat(state)
}

fn register_interaction_crafting(state: &mut LuaState) -> LuaResult<()> {
    register_trade_skill_tables(state)?;
    register_crafting_adjacent_tables(state)
}

fn register_trade_skill_tables(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(feature = "client-retail")]
    super::c_obliterum::register(state)?;
    super::c_trade_skill_cooldown::register(state)?;
    super::c_trade_skill_crafting_ui::register(state)?;
    super::c_trade_skill_favorites::register(state)?;
    super::c_trade_skill_profession_info::register(state)?;
    super::c_trade_skill_first_craft::register(state)?;
    super::c_trade_skill_quality::register(state)?;
    super::c_trade_skill_source::register(state)?;
    super::crafting_tables::trade_skill_modifications::register(state)?;
    super::crafting_tables::trade_skill_targeting::register(state)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    {
        super::crafting_tables::trade_skill_operations::register(state)?;
        super::crafting_tables::trade_skill_submissions::register(state)?;
    }
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    super::c_crafting_orders::register(state)?;
    super::c_customer_order_favorites::register(state)?;
    Ok(())
}

fn register_crafting_adjacent_tables(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    super::c_prey::register(state)?;
    super::c_weekly_rewards::register(state)?;
    // Forever 70707 KeyBindingsDocumentation.lua declares the same context API.
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    super::c_key_bindings::register(state)?;
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    super::c_dye_color::register(state)?;
    super::c_item_interaction::register(state)?;
    super::c_cooldown_viewer::register(state)?;
    super::c_content_tracking::register(state)?;
    super::c_neighborhood_initiative::register(state)?;
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    super::c_trade_info::register(state)?;
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    super::secure_transfer::register(state)?;
    super::c_roleset::register(state)?;
    Ok(())
}

fn register_interaction_social_log(state: &mut LuaState) -> LuaResult<()> {
    if cfg!(all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    )) || crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
    {
        super::c_recent_allies::register(state)?;
    }
    register_classic_combat_tables(state)?;
    super::c_log::register_classic(state)?;
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        super::c_log::register_error_sink(state)?;
    }
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    super::c_scenario_info::register(state)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    super::c_scenario_bonus::register(state)?;
    Ok(())
}

fn register_interaction_appearance(state: &mut LuaState) -> LuaResult<()> {
    super::c_transmog_sets::register(state)?;
    #[cfg(any(
        feature = "retail-12-0-0",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ))]
    super::c_transmog_outfit_info::register(state)?;
    super::transmog_availability::register(state)?;
    super::c_spectating_ui::register(state)?;
    super::c_commentator::register(state)?;
    #[cfg(feature = "client-wowforever")]
    super::forever_outfits::register(state)?;
    c_ardenweald_gardening::register_c_ardenweald_gardening_surface(state)?;
    c_arrow_callout_manager::register_c_arrow_callout_manager_surface(state)?;
    #[cfg(feature = "fullscreen-browser-close")]
    c_browser::register_c_browser_surface(state)?;
    super::c_sound::register(state)?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        super::c_mac_options::register(state)?;
    }
    super::generic_widget_display::register(state)?;
    c_player_interaction_manager::register_c_player_interaction_manager_surface(state)
}

fn register_classic_combat_tables(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(
        ACTIVE,
        ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
            | ClientProfile::WowForever
    ) {
        super::c_combat_text::register(state)?;
        super::c_spell_activation_overlay::register(state)?;
    }
    if ACTIVE == ClientProfile::Wrath {
        super::c_combat_text::register_wrath_global(state)?;
    }
    Ok(())
}

#[cfg(feature = "retail-12-0-0")]
fn register_retirement_successors(state: &mut LuaState) -> LuaResult<()> {
    super::c_challenge_mode::register(state)?;
    super::c_log::register(state)?;
    super::c_spell_activation_overlay::register(state)
}

pub(crate) fn register_map_prefix_tables(state: &mut LuaState) -> LuaResult<()> {
    c_map::register_c_map_surface(state)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        super::c_contribution_collector::register(state)?;
    }
    super::c_taxi_map::register(state)?;
    super::vignette_info::register(state)?;
    Ok(())
}

pub(crate) fn register_map_environment_tables(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    super::c_encounter_journal_map::register(state)?;
    super::modified_instance::register(state)?;
    c_fog_of_war::register_fog_of_war_surface(state)?;
    c_map_exploration_info::register_c_map_exploration_info_surface(state)
}

pub(crate) fn register_nameplate_tables(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(feature = "nameplate-hit-test-insets")]
    super::c_nameplate_manager::register(state)?;
    c_nameplate::register_c_nameplate(state)?;
    #[cfg(feature = "nameplate-configuration")]
    super::c_nameplate_manager::register_configuration(state)?;
    Ok(())
}
