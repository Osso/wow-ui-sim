//! Restored rilua API surface for item, spell, tooltip, and small legacy globals.

#[cfg(test)]
use sim_base::lua_api::globals::missing_surface::LINE_TYPE_ITEM_BINDING;
#[cfg(test)]
use sim_base::lua_api::globals::missing_surface::LINE_TYPE_ITEM_NAME;
use sim_base::lua_api::globals::missing_surface::LINE_TYPE_SPELL_DESCRIPTION;
use sim_base::lua_api::globals::missing_surface::TOOLTIP_TYPE_ITEM;
use sim_base::lua_api::globals::missing_surface::TOOLTIP_TYPE_SPELL;
pub(super) use sim_base::lua_api::globals::missing_surface::ensure_namespace;
pub(super) use sim_base::lua_api::globals::missing_surface::get_spell_link_global;
pub(super) use sim_base::lua_api::globals::missing_surface::set_table_array;
use sim_system::lua_api::globals::missing_surface::TOOLTIP_TYPE_UNIT_AURA;
use sim_system::lua_api::globals::missing_surface::get_mouse_button_clicked;
use sim_system::lua_api::globals::missing_surface::register_audio_and_utility_globals;
use sim_system::lua_api::globals::missing_surface::register_scene_and_ui_globals;
pub(crate) use sim_system::lua_api::globals::missing_surface::register_secure_environment_base_globals;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_system::lua_api::globals::missing_surface::set_admin_tutorial_flag;
mod account_store;
pub(crate) mod achievement_info;
mod anima_diversion;
mod auction_house;
mod character_select;
mod club_finder;
mod creature_info;
mod delves_ui;
pub(crate) mod encoding_util;
mod encounter_events;
pub(crate) mod encounter_journal;
mod encounter_warnings;
pub(crate) mod friend_list;
#[cfg(modern_retail_api)]
mod garrison;
mod gossip_info;
mod heirloom;
pub(crate) mod item_socket_info;
mod item_spell;
mod player_info;
pub(crate) mod professions;
mod quest_choice;
mod quest_log;
pub(crate) use quest_log::get_num_quest_log_entries;
mod recruit_a_friend;
mod scenario_info;
mod small_namespaces;
mod small_probes;
pub(crate) mod tooltip_info;
pub(crate) mod traits;
mod transmog;
pub(crate) mod transmog_collection;
pub(crate) mod tutorial;
mod voice_chat;
mod warband_scene;
mod zone_ability;

use crate::c_api;
use crate::lua_api::methods::create_string;
use crate::lua_bridge::FromStack;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_legacy_global_shims(lua)?;
    let state = lua.state_mut();
    #[cfg(not(feature = "client-wrath"))]
    c_api::scripted_animations::register(state)?;
    register_item_trait_surfaces(state)?;
    c_api::combat_log_history::register(state)?;
    register_world_namespace_surfaces(state)?;
    register_social_namespace_surfaces(state)?;
    register_group_activity_surfaces(state)?;
    #[cfg(not(feature = "client-wrath"))]
    c_api::c_lobby_matchmaker_info::register(state)?;
    c_api::external_event_url::register(state)?;
    c_api::forever_startup::register(state)
}

fn register_legacy_global_shims(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetTutorialsEnabled", tutorial::get_tutorials_enabled)?;
    #[cfg(not(feature = "client-wrath"))]
    LuaApiMut::register_function(lua, "ClearTutorials", tutorial::clear_tutorials)?;
    // Wrath registers its tutorial flags with its other option panel functions.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        LuaApiMut::register_function(lua, "IsTutorialFlagged", tutorial::is_tutorial_flagged)?;
        LuaApiMut::register_function(lua, "FlagTutorial", tutorial::flag_tutorial)?;
        LuaApiMut::register_function(lua, "ResetTutorials", tutorial::reset_tutorials)?;
        LuaApiMut::register_function(lua, "CanResetTutorials", tutorial::can_reset_tutorials)?;
    }
    register_audio_and_utility_globals(lua)?;
    register_item_spell_globals(lua)?;
    register_scene_and_ui_globals(lua)?;
    register_spellbook_globals(lua)?;
    encounter_journal::register_ej_globals(lua)
}

fn register_item_spell_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetSpellLink", get_spell_link_global)?;
    if crate::client_profile::ACTIVE.has_legacy_item_globals() {
        LuaApiMut::register_function(lua, "GetItemInfo", item_spell::c_item_get_item_info)?;
        LuaApiMut::register_function(lua, "GetItemClassInfo", get_item_class_info_global)?;
    }
    Ok(())
}

fn register_spellbook_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(
        lua,
        "FindSpellBookSlotBySpellID",
        find_spell_book_slot_by_spell_id,
    )?;
    LuaApiMut::register_function(lua, "GetMouseButtonClicked", get_mouse_button_clicked)?;
    Ok(())
}

fn register_item_trait_surfaces(state: &mut LuaState) -> LuaResult<()> {
    register_item_profession_surfaces(state)?;
    register_collection_surfaces(state)?;
    register_artifact_surfaces(state)?;
    register_interaction_surfaces(state)
}

fn register_item_profession_surfaces(state: &mut LuaState) -> LuaResult<()> {
    item_spell::register_item_and_spell_surfaces(state)?;
    encoding_util::register_encoding_util_surface(state)?;
    item_socket_info::register_item_socket_info_surface(state)?;
    professions::register_profession_surface(state)?;
    traits::register_trait_surfaces(state)?;
    tooltip_info::register_tooltip_surface(state)?;
    Ok(())
}

fn register_collection_surfaces(state: &mut LuaState) -> LuaResult<()> {
    transmog_collection::register_transmog_collection_surface(state)?;
    transmog::register_transmog_surface(state)?;
    tutorial::register_tutorial_surface(state)?;
    heirloom::register_heirloom_surface(state)?;
    Ok(())
}

fn register_artifact_surfaces(state: &mut LuaState) -> LuaResult<()> {
    register_spell_and_widget_surfaces(state)?;
    register_item_power_surfaces(state)?;
    register_character_progression_surfaces(state)?;
    Ok(())
}

fn register_spell_and_widget_surfaces(state: &mut LuaState) -> LuaResult<()> {
    c_api::register_spell_and_widget_tables(state)
}

fn register_item_power_surfaces(state: &mut LuaState) -> LuaResult<()> {
    c_api::register_item_power_tables(state)
}

fn register_character_progression_surfaces(state: &mut LuaState) -> LuaResult<()> {
    c_api::register_character_progression_tables(state)
}

fn register_interaction_surfaces(state: &mut LuaState) -> LuaResult<()> {
    c_api::register_interaction_tables(state)
}

fn register_world_namespace_surfaces(state: &mut LuaState) -> LuaResult<()> {
    register_map_and_encounter_surfaces(state)?;
    register_world_activity_surfaces(state)
}

fn register_map_and_encounter_surfaces(state: &mut LuaState) -> LuaResult<()> {
    c_api::register_map_prefix_tables(state)?;
    achievement_info::register_achievement_info_surface(state)?;
    c_api::c_area_poi_info::register_area_poi_surface(state)?;
    auction_house::register_auction_house_surface(state)?;
    encounter_events::register_encounter_events_surface(state)?;
    encounter_warnings::register_encounter_warnings_surface(state)?;
    creature_info::register_creature_info_surface(state)?;
    delves_ui::register_delves_ui_surface(state)?;
    encounter_journal::register_encounter_journal_surface(state)?;
    c_api::c_instance_encounter::register_c_instance_encounter_surface(state)?;
    c_api::c_quest_hub::register_c_quest_hub_surface(state)?;
    c_api::register_map_environment_tables(state)?;
    gossip_info::register_gossip_info_surface(state)?;
    Ok(())
}

fn register_world_activity_surfaces(state: &mut LuaState) -> LuaResult<()> {
    c_api::c_catalog_shop::register_c_catalog_shop_surface(state)?;
    c_api::c_catalog_shop_products::register_c_catalog_shop_products(state)?;
    c_api::c_chromie_time::register_c_chromie_time_surface(state)?;
    c_api::c_mythic_plus::register_mythic_plus_surface(state)?;
    if cfg!(feature = "client-mists") {
        quest_choice::register_quest_choice_surface(state)?;
    }
    scenario_info::register_scenario_info_surface(state)?;
    c_api::challenge_run::register(state)?;
    warband_scene::register_warband_scene_surface(state)?;
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    c_api::c_player_choice::register_c_player_choice_surface(state)?;
    c_api::register_nameplate_tables(state)?;
    c_api::c_housing::register_c_housing_surface(state)?;
    c_api::c_housing_bundles::register_c_housing_bundles(state)?;
    c_api::c_settings_util::register_c_settings_util_surface(state)?;
    c_api::ui_widget_manager::queries::register(state)?;
    c_api::ui_widget_manager::button_header::register(state)?;
    anima_diversion::register_anima_diversion_surface(state)?;
    #[cfg(modern_retail_api)]
    garrison::register_garrison_talent_surface(state)?;
    Ok(())
}

fn register_social_namespace_surfaces(state: &mut LuaState) -> LuaResult<()> {
    c_api::c_auto_complete::register_c_auto_complete_surface(state)?;
    c_api::c_battle_net::register_c_battle_net_surface(state)?;
    c_api::c_character_services::register_c_character_services_surface(state)?;
    #[cfg(not(feature = "client-wrath"))]
    c_api::c_class_trial::register(state)?;
    c_api::c_chat_bubbles::register_c_chat_bubbles_surface(state)?;
    club_finder::register_club_finder_surface(state)?;
    c_api::c_club_finder::register(state)?;
    c_api::c_club::register_club_info_surface(state)?;
    friend_list::register_friend_list_surface(state)?;
    // Every cached FriendListDocumentation.lua except Wrath's (which has none)
    // declares GetFriendInfo/SetFriendNotes and no GetFriendInfoByName.
    #[cfg(not(feature = "client-wrath"))]
    c_api::c_friend_list::current::register(state)?;
    {
        c_api::c_friend_list::selected_ignore::register(state)?;
        c_api::c_friend_list_edit::register(state)?;
    }
    recruit_a_friend::register_recruit_a_friend_surface(state)?;
    voice_chat::register_voice_chat_surface(state)?;
    // Forever, Mists, Era and Anniversary VoiceChatDocumentation.lua declare
    // GetChannelForCommunityStream, GetChannelForChannelType and IsTranscribing.
    #[cfg(any(
        feature = "retail-12-0-5",
        feature = "client-wowforever",
        classic_client_api
    ))]
    c_api::c_voice_chat_channels::register(state)?;
    #[cfg(feature = "lfg-endgame-edit-policy")]
    c_api::c_lfg_list_policy::register(state)?;
    #[cfg(not(feature = "client-wrath"))]
    c_api::c_pvp_crowd_control::register(state)?;
    c_api::c_social::register_c_social_surface(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    c_api::c_social_queue::register(state)?;
    c_api::c_summon_info::register_c_summon_info_surface(state)?;
    character_select::register_character_select_surface(state)?;
    Ok(())
}

fn register_group_activity_surfaces(state: &mut LuaState) -> LuaResult<()> {
    c_api::c_death_recap::register_c_death_recap_surface(state)?;
    c_api::c_discord::register_c_discord_surface(state)?;
    c_api::c_party_info::register_c_party_info_surface(state)?;
    c_api::c_guild_info::register(state)?;
    player_info::register_player_info_surface(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    c_api::c_player_info_travelers_log::register(state)?;
    c_api::c_lfg_info::register_c_lfg_info_surface(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    c_api::c_islands_queue::register(state)?;
    #[cfg(black_market_api)]
    c_api::c_black_market::register(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    c_api::c_macro::register(state)?;
    #[cfg(classic_client_api)]
    c_api::c_macro::register_classic(state)?;
    #[cfg(not(feature = "client-wrath"))]
    c_api::c_pet_battles::register(state)?;
    c_api::c_account_services::register_c_account_services_surface(state)?;
    c_api::c_merchant_frame::register_c_merchant_frame_surface(state)?;
    account_store::register_account_store_surface(state)?;
    c_api::c_report_system::register_c_report_system_surface(state)?;
    zone_ability::register_zone_ability_surface(state)?;
    c_api::c_stable_info::register_c_stable_info_surface(state)?;
    c_api::c_minimap_quest_blob::register(state)?;
    small_namespaces::register_small_namespaces(state)?;
    small_probes::register_small_probes_surface(state)?;
    Ok(())
}

/// Register the `C_QuestLog` SimState-backed surface.
///
/// Must be called **after** `quest_surface::register_all` because quest_surface
/// seeds the same C_QuestLog namespace first; calling this second lets our
/// SimState-backed handlers win.
pub fn register_quest_log_overrides(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    quest_log::register_quest_log_surface(state)
}

fn get_item_class_info_global(state: &mut LuaState) -> LuaResult<u32> {
    let class_id = i32::from_stack(state, 1)?;
    let name = create_string(state, item_spell::item_class_name(class_id));
    state.push(name);
    Ok(1)
}

/// VERIFIED (clean room 279, Mists and Retail): an override spell gives the slot of its base spell.
/// VERIFIED (275 B, Mists): a future or hidden spell gives nil. INFERRED: a spell of an off-spec
/// line gives nil too, because the book search of 279 rejects it.
fn find_spell_book_slot_by_spell_id(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    let slot = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        let base = crate::c_api::spell_overrides::overridden_spell(&sim, spell_id);
        crate::lua_api::globals::spellbook_data::held_book_slot(&sim, base.unwrap_or(spell_id))
    };
    state.push(slot.map_or(Val::Nil, |slot| Val::Num(f64::from(slot))));
    Ok(1)
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn date_rejects_an_empty_format() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let result: String = env
            .eval(
                r#"
                local ok, err = pcall(date, "")
                return tostring(ok) .. "|" .. tostring(err) .. "|" .. date("!%Y", 0)
                "#,
            )
            .expect("date probe should run");
        assert_eq!(result, "false|'date' format too long|1970");
    }
}
