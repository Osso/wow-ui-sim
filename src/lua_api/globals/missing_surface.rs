//! Restored rilua API surface for item, spell, tooltip, and small legacy globals.

mod account_store;
mod achievement_info;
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
use crate::lua_api::globals::real::stdlib_arguments::usage_error;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_bridge::{FromStack, stack_val};

use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

const TOOLTIP_TYPE_ITEM: f64 = 0.0;
const TOOLTIP_TYPE_SPELL: f64 = 1.0;
const TOOLTIP_TYPE_UNIT: f64 = 2.0;
const TOOLTIP_TYPE_CURRENCY: f64 = 5.0;
const TOOLTIP_TYPE_UNIT_AURA: f64 = 7.0;
const TOOLTIP_TYPE_COMPANION_PET: f64 = 9.0;
const TOOLTIP_TYPE_MINIMAP_MOUSEOVER: f64 = 21.0;

const LINE_TYPE_UNIT_NAME: f64 = 2.0;
const LINE_TYPE_SPELL_NAME: f64 = 13.0;
const LINE_TYPE_ITEM_BINDING: f64 = 20.0;
const LINE_TYPE_EQUIP_SLOT: f64 = 21.0;
const LINE_TYPE_ITEM_NAME: f64 = 22.0;
const LINE_TYPE_ITEM_LEVEL: f64 = 31.0;
const LINE_TYPE_SPELL_PASSIVE: f64 = 33.0;
const LINE_TYPE_SPELL_DESCRIPTION: f64 = 34.0;

pub(crate) fn register_secure_environment_base_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_string_globals(lua)?;
    super::real::lua_time::register_all(lua)?;
    install_date_alias(lua)
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_legacy_global_shims(lua)?;
    let state = lua.state_mut();
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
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

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn set_admin_tutorial_flag(state: &mut LuaState) -> LuaResult<u32> {
    tutorial::set_tutorial_flag(state)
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

fn register_audio_and_utility_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    #[cfg(feature = "client-wrath")]
    LuaApiMut::register_function(lua, "PlaySound", super::real::legacy_sound::play_sound)?;
    #[cfg(not(feature = "client-wrath"))]
    LuaApiMut::register_function(lua, "PlaySound", c_api::c_sound::play_sound)?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        let count = c_api::c_sound::get_sound_entry_count;
        LuaApiMut::register_function(lua, "GetSoundEntryCount", count)?;
    }
    LuaApiMut::register_function(lua, "PlaySoundFile", play_sound_file)?;
    #[cfg(not(feature = "client-wrath"))]
    for (name, handler) in [
        ("MuteSoundFile", mute_sound_file as rilua::RustFn),
        ("UnmuteSoundFile", unmute_sound_file),
    ] {
        LuaApiMut::register_function(lua, name, handler)?;
    }
    LuaApiMut::register_function(lua, "StopSound", stop_sound)?;
    LuaApiMut::register_function(lua, "LaunchURL", launch_url)?;
    LuaApiMut::register_function(lua, "CopyToClipboard", copy_to_clipboard)?;
    Ok(())
}

fn register_item_spell_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetSpellLink", get_spell_link_global)?;
    if crate::client_profile::ACTIVE.has_legacy_item_globals() {
        LuaApiMut::register_function(lua, "GetItemInfo", item_spell::c_item_get_item_info)?;
        LuaApiMut::register_function(lua, "GetItemClassInfo", get_item_class_info_global)?;
    }
    Ok(())
}

fn register_scene_and_ui_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(
        lua,
        "MapSceneCharacterHighlightStart",
        map_scene_character_highlight_start,
    )?;
    LuaApiMut::register_function(
        lua,
        "MapSceneCharacterHighlightEnd",
        map_scene_character_highlight_end,
    )?;
    LuaApiMut::register_function(lua, "CreateAtlasMarkup", create_atlas_markup)?;
    LuaApiMut::register_function(lua, "InGlue", in_glue)?;
    LuaApiMut::register_function(
        lua,
        "CanHearthAndResurrectFromArea",
        can_hearth_and_resurrect_from_area,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetMaxLevelForLatestExpansion",
        get_max_level_for_latest_expansion,
    )?;
    LuaApiMut::register_function(lua, "SetActionUIButton", set_action_ui_button)?;
    Ok(())
}

fn register_string_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "strsub", strsub)?;
    LuaApiMut::register_function(lua, "strconcat", strconcat)?;
    LuaApiMut::register_function(lua, "strlenutf8", strlenutf8)?;
    LuaApiMut::register_function(lua, "strcmputf8i", strcmputf8i)?;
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

fn install_date_alias(lua: &mut rilua::Lua) -> LuaResult<()> {
    let existing = LuaApiMut::get_global_val(lua, "date");
    if matches!(existing, Val::Function(_)) {
        return Ok(());
    }

    // WoW's date passes the format to strftime and raises when it writes nothing
    // (3.3.5a Script_date; Retail 12.1.5 observation in Meorawr/elune#15).
    lua.exec(
        r#"
if os ~= nil and type(os.date) == "function" then
  local os_date = os.date
  function date(format, ...)
    if format == "" then
      error("'date' format too long", 0)
    end
    return os_date(format, ...)
  end
end
"#,
    )
    .map_err(|e| runtime_error(format!("date install: {e}")))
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

fn can_hearth_and_resurrect_from_area(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = hearth_and_resurrect_allowed(&*borrow_state(state)?);
    state.push(Val::Bool(allowed));
    Ok(1)
}

pub(super) fn hearth_and_resurrect_allowed(sim: &crate::lua_api::SimState) -> bool {
    sim.pending_resurrect.is_some() && sim.can_teleport && sim.has_hearthstone
}

pub(super) fn get_spell_link_global(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    match item_spell::spell_link_for_id(spell_id) {
        Some(link) => {
            let link = create_string(state, &link);
            state.push(link);
        }
        None => return push_missing_spell_link(state),
    }
    Ok(1)
}

/// VERIFIED for Mists: the first value is an empty text (clean-room answer 294); INFERRED for
/// Era, Anniversary and Wrath. The native clients with the Retail 12 API have no such global.
fn push_missing_spell_link(state: &mut LuaState) -> LuaResult<u32> {
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        return Ok(0);
    }
    let empty = create_string(state, "");
    state.push(empty);
    Ok(1)
}

fn get_item_class_info_global(state: &mut LuaState) -> LuaResult<u32> {
    let class_id = i32::from_stack(state, 1)?;
    let name = create_string(state, item_spell::item_class_name(class_id));
    state.push(name);
    Ok(1)
}

fn play_sound_file(state: &mut LuaState) -> LuaResult<u32> {
    let path = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    let mut sim = borrow_state_mut(state)?;
    sim.last_sound_file_requested = Some(path.clone());
    if sound_file_key(&path).is_some_and(|file| sim.muted_sound_files.contains(&file)) {
        return Ok(0);
    }
    if let Some(manager) = sim.sound_manager.as_mut() {
        let _ = manager.play_sound_file(&path);
    }
    Ok(0)
}

/// UNKNOWN: the native results. `true` for both functions is the kept simulator answer.
/// Clean-room answer 642, VERIFIED on Retail, Forever and Mists: no value for a file with an ID,
/// an error for ID zero.
#[cfg(not(feature = "client-wrath"))]
fn mute_sound_file(state: &mut LuaState) -> LuaResult<u32> {
    let file = sound_file_argument(state)?;
    borrow_state_mut(state)?.muted_sound_files.insert(file);
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
fn unmute_sound_file(state: &mut LuaState) -> LuaResult<u32> {
    let file = sound_file_argument(state)?;
    borrow_state_mut(state)?.muted_sound_files.remove(&file);
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
fn sound_file_argument(state: &LuaState) -> LuaResult<String> {
    val_to_string(state, stack_val(state, 1))
        .and_then(|file| sound_file_key(&file))
        .ok_or_else(|| runtime_error("Invalid fileDataID for sound"))
}

/// The file ID as text; none for ID zero. The bundled listfile holds only a part of the files, so
/// a name that it does not have stays a name.
fn sound_file_key(file: &str) -> Option<String> {
    if let Ok(number) = file.trim().parse::<f64>() {
        let id = number as u32;
        return (id != 0).then(|| id.to_string());
    }
    let key = crate::limited_listfile::lookup_path(file).map_or_else(
        || file.to_ascii_lowercase().replace('\\', "/"),
        |id| id.to_string(),
    );
    (!key.is_empty()).then_some(key)
}

fn stop_sound(state: &mut LuaState) -> LuaResult<u32> {
    let handle = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.last_stopped_sound_handle = Some(handle);
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    sim.headless_playback.stop(handle);
    if let Some(manager) = sim.sound_manager.as_mut() {
        manager.stop_sound(handle);
    }
    Ok(0)
}

fn launch_url(state: &mut LuaState) -> LuaResult<u32> {
    let url = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    borrow_state_mut(state)?.last_launched_url = Some(url);
    Ok(0)
}

const COPY_TO_CLIPBOARD_USAGE: &str =
    "Usage: local length = CopyToClipboard(text [, removeMarkup])";

/// Returns the number of bytes of the copied text, which ends at the first zero byte
/// (clean-room 429). Any true value, also 0, removes the markup.
fn copy_to_clipboard(state: &mut LuaState) -> LuaResult<u32> {
    let Some(raw) = super::real::stdlib_arguments::text_argument(state, 1) else {
        return Err(usage_error(state, 1, COPY_TO_CLIPBOARD_USAGE));
    };
    let raw = raw.split('\0').next().unwrap_or_default();
    let remove_markup = !matches!(stack_val(state, 2), Val::Nil | Val::Bool(false));
    let stored = if remove_markup {
        crate::render::strip_clipboard_markup(raw)
    } else {
        raw.to_owned()
    };
    let length = stored.len();
    let mut sim = borrow_state_mut(state)?;
    sim.clipboard.last_text = Some(stored);
    sim.clipboard.last_remove_markup = remove_markup;
    drop(sim);
    state.push(Val::Num(length as f64));
    Ok(1)
}

/// `None` for a type that the client refuses. Bytes that are not UTF-8 are replaced: the simulator
/// stores the clipboard as UTF-8.
fn get_max_level_for_latest_expansion(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(f64::from(
        crate::client_profile::DEFAULT_MAX_PLAYER_LEVEL,
    )));
    Ok(1)
}

fn set_action_ui_button(state: &mut LuaState) -> LuaResult<u32> {
    let button = stack_val(state, 1);
    let action = u32::from_stack(state, 2)?;
    let Some(button_id) = crate::lua_api::methods::extract_frame_id(state, button) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    sim.action_ui_buttons.retain(|(id, _)| *id != button_id);
    sim.action_ui_buttons.push((button_id, action));
    Ok(0)
}

fn map_scene_character_highlight_start(state: &mut LuaState) -> LuaResult<u32> {
    let guid = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    borrow_state_mut(state)?.highlighted_map_scene_character_guid = Some(guid);
    Ok(0)
}

fn map_scene_character_highlight_end(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.highlighted_map_scene_character_guid = None;
    Ok(0)
}

fn create_atlas_markup(state: &mut LuaState) -> LuaResult<u32> {
    let atlas_name = match stack_val(state, 1) {
        Val::Str(_) => val_to_string(state, stack_val(state, 1)).unwrap_or_default(),
        _ => String::new(),
    };
    let text = if atlas_name.is_empty() {
        String::new()
    } else {
        format!("|A:{atlas_name}:0:0|a")
    };
    let value = create_string(state, &text);
    state.push(value);
    Ok(1)
}

fn in_glue(state: &mut LuaState) -> LuaResult<u32> {
    let is_glue = crate::lua_api::methods::borrow_state(state)
        .map(|sim| sim.screen_kind.is_glue())
        .unwrap_or(false);
    state.push(Val::Bool(is_glue));
    Ok(1)
}

fn strsub(state: &mut LuaState) -> LuaResult<u32> {
    let Some(text) = val_to_string(state, stack_val(state, 1)) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let start = i32::from_stack(state, 2).unwrap_or(1);
    let end = i32::from_stack(state, 3).unwrap_or(-1);
    let len = text.chars().count() as i32;
    let normalize = |index: i32| {
        if index < 0 {
            (len + index + 1).max(1)
        } else {
            index.max(1)
        }
    };
    let start = normalize(start);
    let end = normalize(end).min(len);
    let result = if start > end || start > len {
        String::new()
    } else {
        text.chars()
            .skip((start - 1) as usize)
            .take((end - start + 1) as usize)
            .collect::<String>()
    };
    let value = create_string(state, &result);
    state.push(value);
    Ok(1)
}

pub(crate) fn strconcat(state: &mut LuaState) -> LuaResult<u32> {
    let nargs = state.top.saturating_sub(state.base);
    let mut result = String::new();
    for index in 0..nargs {
        if let Some(text) = val_to_string(state, state.stack_get(state.base + index)) {
            result.push_str(&text);
        }
    }
    let value = create_string(state, &result);
    state.push(value);
    Ok(1)
}

fn strlenutf8(state: &mut LuaState) -> LuaResult<u32> {
    let text = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    state.push(Val::Num(text.chars().count() as f64));
    Ok(1)
}

fn strcmputf8i(state: &mut LuaState) -> LuaResult<u32> {
    let left = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    let right = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    let ordering = left.to_lowercase().cmp(&right.to_lowercase());
    let result = match ordering {
        std::cmp::Ordering::Less => -1.0,
        std::cmp::Ordering::Equal => 0.0,
        std::cmp::Ordering::Greater => 1.0,
    };
    state.push(Val::Num(result));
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

fn get_mouse_button_clicked(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    Ok(1)
}

/// `name` must be a `&'static str` (typically a literal like `"C_Container"`)
/// so the pointer-keyed static intern cache short-circuits on repeat calls.
/// Every current caller passes a compile-time literal; `resolve_global_path`
/// exists as a separate entry point for the parse-time / addon-author case.
pub(super) fn ensure_namespace(
    state: &mut LuaState,
    name: &'static str,
) -> LuaResult<GcRef<Table>> {
    let key_ref = state.gc.intern_string_static(name.as_bytes());
    let current = state
        .gc
        .tables
        .get(state.global)
        .map(|globals| globals.get_str(key_ref, &state.gc.string_arena))
        .unwrap_or(Val::Nil);
    let table_ref = match current {
        Val::Table(table_ref) => table_ref,
        _ => {
            let table_ref = state.gc.alloc_table(Table::new());
            let global = state.global;
            if let Some(globals) = state.gc.tables.get_mut(global) {
                let _ = globals.raw_set(
                    Val::Str(key_ref),
                    Val::Table(table_ref),
                    &state.gc.string_arena,
                );
            }
            state.gc.barrier_back(global);
            table_ref
        }
    };
    Ok(table_ref)
}

pub(super) fn set_table_array(state: &mut LuaState, table: Val, index: i64, value: Val) {
    let Val::Table(table_ref) = table else { return };
    if let Some(table) = state.gc.tables.get_mut(table_ref) {
        let _ = table.raw_set(Val::Num(index as f64), value, &state.gc.string_arena);
    }
    state.gc.barrier_back(table_ref);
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
