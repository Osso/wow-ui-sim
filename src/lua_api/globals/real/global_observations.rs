//! Explicit host observations for client, session, player and presentation status.
//! Empty inputs do not assert native login defaults or determine native policy.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val, runtime_error};
use std::collections::BTreeSet;

#[derive(Debug, Default, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum PlayTimeStatus {
    #[default]
    Normal,
    Partial,
    Exhausted,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct GlobalObservations {
    dual_wield_allowed: bool,
    dual_wield_penalty: bool,
    ignore_dual_wield_weapon: bool,
    pub(crate) show_reset_instances: bool,
    maps_with_difficulty_change: BTreeSet<u32>,
    current_map_difficulty_change_allowed: bool,
    console_active: bool,
    jailers_tower_level: u32,
    native_realm_id: u32,
    show_expansion_upgrade_banner: bool,
    max_warband_group_count: Option<u32>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    upgrade_expansion_level: Option<u32>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    expansion_display_records: Option<Vec<ExpansionDisplayRecord>>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    guild_rename_required: bool,
    os_locale: String,
    parental_kick_seconds: Option<f64>,
    taxi_benchmark_mode: bool,
    collision_enabled: bool,
    tournament_realm: bool,
    account_secured: Option<bool>,
    play_time_status: PlayTimeStatus,
    billing_time_rested: u32,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    played_seconds: Option<(u32, u32)>,
    special_splash_screen: bool,
    splash_frame_allowed: bool,
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    character_newly_boosted: bool,
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    current_arena_season: u32,
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    pub(crate) party_lfg_backfill_allowed: bool,
    cpu_bound: Option<bool>,
    pub(super) talent_master_in_range: bool,
    pvp_gear_stat_rules: bool,
    show_islands_weekly_poi: bool,
    player_difficulty_change: Option<(bool, bool)>,
    #[cfg(feature = "retail-12-1-5")]
    lfd_role_restrictions: std::collections::BTreeMap<u32, [bool; 3]>,
    /// INFERRED R88h114: item IDs with supplied profession-bag classification.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    profession_bag_item_ids: BTreeSet<u32>,
    platform_handheld: bool,
    display_raid_roles_in_social_frame: bool,
    /// INFERRED session-local preference (LocalizationDocumentation.lua:140,164).
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    european_numbers: bool,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExpansionDisplayRecord {
    expansion_level: u32,
    #[serde(default = "default_release_type")]
    release_type: u32,
    info: ExpansionDisplayInfo,
}

/// VERIFIED (clean-room request 141): the omitted release type is 1.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
const DEFAULT_RELEASE_TYPE: u32 = 1;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn default_release_type() -> u32 {
    DEFAULT_RELEASE_TYPE
}

/// The client's own display records (tools/gen_expansion_display.py).
#[cfg(feature = "client-wowforever")]
const CLIENT_EXPANSION_DISPLAY: Option<&str> = Some(include_str!(
    "../../../../data/db2/wowforever-1.60.1.70707/expansion-display-records.json"
));
#[cfg(feature = "client-retail")]
const CLIENT_EXPANSION_DISPLAY: Option<&str> = Some(include_str!(
    "../../../../data/db2/retail-12.1.5.70783/expansion-display-records.json"
));
#[cfg(feature = "client-ptr")]
const CLIENT_EXPANSION_DISPLAY: Option<&str> = None;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Debug, Default, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExpansionDisplayInfo {
    logo: u32,
    banner: String,
    features: Vec<ExpansionDisplayFeature>,
    #[serde(rename = "highResBackgroundID")]
    high_res_background_id: u32,
    #[serde(rename = "lowResBackgroundID")]
    low_res_background_id: u32,
    texture_kit: String,
    glue_ambiance_sound_kit: Option<u32>,
    glue_music_sound_kit: Option<u32>,
    glue_credits_sound_kit: Option<u32>,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExpansionDisplayFeature {
    icon: u32,
    text: String,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = builder.set_function("SetGlobalObservations", supply)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let builder = builder.set_function("SetTimePlayed", set_time_played)?;
    Ok(builder)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let observation: GlobalObservations = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid global observation: {error}")))?;
    #[cfg(feature = "retail-12-1-5")]
    let (observation, restrictions) = {
        let mut observation = observation;
        let restrictions = std::mem::take(&mut observation.lfd_role_restrictions);
        (observation, restrictions)
    };
    let mut sim = borrow_state_mut(state)?;
    #[cfg(feature = "retail-12-1-5")]
    {
        sim.lfd_role_restrictions = restrictions;
    }
    sim.global_observations = observation;
    Ok(0)
}

const QUERIES: &[(&str, RustFn)] = &[
    // Retail PlayerScriptDocumentation.lua:46; Forever PlayerScriptDocumentation.lua:46.
    ("CanDualWield", dual_wield_allowed),
    // Retail PlayerScriptDocumentation.lua:1398, SystemDocumentation.lua:178.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("RequestTimePlayed", request_time_played),
    // Retail PlayerScriptDocumentation.lua:979; Forever PlayerScriptDocumentation.lua:1186.
    ("HasDualWieldPenalty", dual_wield_penalty),
    // Retail PlayerScriptDocumentation.lua:997; Forever PlayerScriptDocumentation.lua:1204.
    ("HasIgnoreDualWieldWeapon", ignore_dual_wield_weapon),
    // Retail InstanceDocumentation.lua:36; Forever InstanceDocumentation.lua:36.
    ("CanShowResetInstances", show_reset_instances),
    // Retail and Forever InstanceDocumentation.lua:21.
    ("CanMapChangeDifficulty", can_change_map_difficulty),
    // Retail ConsoleDocumentation.lua:92; Forever ConsoleDocumentation.lua:92.
    ("ConsoleIsActive", console_active),
    // Retail PlayerScriptDocumentation.lua:442; Forever PlayerScriptDocumentation.lua:543.
    ("GetJailersTowerLevel", jailers_tower_level),
    // Retail ConnectionDocumentation.lua:22; Forever ConnectionDocumentation.lua:22.
    ("GetNativeRealmID", native_realm_id),
    // Retail ConnectionDocumentation.lua:60; Forever ConnectionDocumentation.lua:60.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("GetRealmID", get_realm_id),
    // Retail/Forever LocalizationDocumentation.lua:140,164.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("IsEuropeanNumbers", is_european_numbers),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("SetEuropeanNumbers", set_european_numbers),
    // Undeclared in generated tables; Retail/Forever CharacterSelectList.lua:10/12.
    ("GetMaxWarbandGroupCount", query_max_warband_group_count),
    // Retail ExpansionDocumentation.lua:176; Forever:185.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("GetUpgradeExpansionLevel", query_upgrade_expansion_level),
    // Retail ExpansionDocumentation.lua:55–66; Forever:64–75.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("GetExpansionDisplayInfo", query_expansion_display_info),
    // Retail ExpansionDocumentation.lua:232; Forever:241.
    (
        "ShouldShowExpansionUpgradeBanner",
        should_show_expansion_upgrade_banner,
    ),
    // R88h151: client-held guild rename bit, read by both Communities frames.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("GetGuildRenameRequired", guild_rename_required),
    // Retail LocaleDocumentation.lua:58; Forever LocaleDocumentation.lua:58.
    ("GetOSLocale", os_locale),
    // Retail ParentalControlsDocumentation.lua:10; Forever ParentalControlsDocumentation.lua:10.
    ("GetSecondsUntilParentalControlsKick", parental_kick_seconds),
    // Retail PlayerScriptDocumentation.lua:936; Forever PlayerScriptDocumentation.lua:1143.
    ("GetTaxiBenchmarkMode", taxi_benchmark_mode),
    // Retail PlayerScriptDocumentation.lua:1503; Forever :1719–1727.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("SetTaxiBenchmarkMode", set_taxi_benchmark_mode),
    // Retail DebugToggleDocumentation.lua:10; Forever DebugToggleDocumentation.lua:10.
    ("IsCollisionEnabled", collision_enabled),
    // Retail ConnectionDocumentation.lua:78; Forever ConnectionDocumentation.lua:78.
    ("IsOnTournamentRealm", tournament_realm),
    // Retail PlayerScriptDocumentation.lua:1045; Forever:1252.
    ("IsAccountSecured", account_secured),
    // Undeclared in generated documentation; Retail Blizzard_ActionBar/Mainline/StatusTrackingManagerOverrides.lua:29,
    // Forever Blizzard_StatusTrackingBar/Mainline/StatusTrackingManagerOverrides.lua:29.
    ("HasArtifactEquipped", has_artifact_equipped),
    // Retail PlayerScriptDocumentation.lua:1319; Forever:1526.
    ("PartialPlayTime", partial_play_time),
    // Retail PlayerScriptDocumentation.lua:1300; Forever:1507.
    ("NoPlayTime", no_play_time),
    // Retail and Forever ClientDocumentation.lua:20.
    ("GetBillingTimeRested", billing_time_rested),
    // Retail PlayerScriptDocumentation.lua:1522; Forever PlayerScriptDocumentation.lua:1756.
    ("ShouldShowSpecialSplashScreen", special_splash_screen),
    // Retail PlayerScriptDocumentation.lua:1574; Forever PlayerScriptDocumentation.lua:1808.
    ("SplashFrameCanBeShown", splash_frame_allowed),
    // Retail/Forever/PTR PlayerScriptDocumentation.lua:1072/1279/1289.
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    ("IsCharacterNewlyBoosted", character_newly_boosted),
    // Undeclared: Retail/PTR Blizzard_GroupFinder/Shared/LFGFrame.lua:179/178.
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    ("CanPartyLFGBackfill", party_lfg_backfill_allowed),
    // Undeclared: Retail/PTR Mainline/Blizzard_PVPUI.lua:1242; Forever Camelot/PVPRankFrame.lua:101.
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    ("GetCurrentArenaSeason", current_arena_season),
    // Retail and Forever ClientDocumentation.lua:53.
    ("IsCpuBound", cpu_bound),
    // Retail PlayerScriptDocumentation.lua:121; Forever:130.
    ("CheckTalentMasterDist", talent_master_in_range),
    // Retail PlayerScriptDocumentation.lua:578; Forever:699.
    ("GetPVPGearStatRules", pvp_gear_stat_rules),
    // Retail PlayerScriptDocumentation.lua:1513; Forever:1747.
    ("ShouldShowIslandsWeeklyPOI", show_islands_weekly_poi),
    // Retail and Forever InstanceDocumentation.lua:10.
    ("CanChangePlayerDifficulty", player_difficulty_change),
    // Undeclared: Retail/Forever ContainerFrame.lua consumer. Forever
    // registers the same supplied classification (keep-models-89; the
    // clean-room census verified registration on both builds).
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    (
        "IsInventoryItemProfessionBag",
        is_inventory_item_profession_bag,
    ),
];

#[cfg(modern_retail_api)]
const MODERN_SOCIAL_QUERIES: &[(&str, RustFn)] = &[
    ("PlatformIsHandheld", platform_is_handheld),
    ("ShouldDisplayRaidRolesInSocialFrame", display_raid_roles),
    (
        "ShouldDisplayStoryModeTooltipInSocialFrame",
        show_story_raid_tooltip,
    ),
    ("GetGlancingBlowChance", super::glancing::chance),
    ("GetGlancingBlowPenalty", super::glancing::penalty),
];

// Forever PlayerScriptDocumentation.lua:1738. The consumer also checks difficulty.
#[cfg(modern_retail_api)]
fn show_story_raid_tooltip(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.world.story_raid_social_tooltip;
    state.push(Val::Bool(enabled));
    Ok(1)
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    for &(name, handler) in QUERIES {
        LuaApiMut::register_function(lua, name, handler)?;
    }
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::WowForever
            | crate::client_profile::ClientProfile::Ptr
    ) {
        for &(name, handler) in MODERN_SOCIAL_QUERIES {
            LuaApiMut::register_function(lua, name, handler)?;
        }
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    LuaApiMut::register_function(lua, "LoadURLIndex", load_url_index)?;
    Ok(())
}

// URLDocumentation.lua:21; INFERRED lookup in the supplied URL catalog.
// R88h232 VERIFIED (70688): unsigned index and optional signed parameter.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn load_url_index(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "retail-12-1-5")]
    let index = u32::from_stack(state, 1)?;
    #[cfg(feature = "client-wowforever")]
    let index = i32::from_stack(state, 1)? as u32;
    let param = Option::<i32>::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(url) = sim.indexed_urls.get(&(index, param)).cloned() {
        sim.last_launched_url = Some(url);
    }
    Ok(0)
}

// VERIFIED (clean-room census): registered on Retail and Forever.
// INFERRED: args (unit:string, slot:int); one boolean iff a bag is present;
// zero values for empty slot, unresolvable unit, non-bag item, kind != 0x12.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_inventory_item_profession_bag(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::inventory_probes::player_equipped_item_id;
    use crate::lua_bridge::stack_val;
    use sim_data::item_spec_inputs::ITEMS;
    const INVTYPE_BAG: u8 = 0x12;
    let unit = String::from_stack(state, 1)?;
    let slot = match stack_val(state, 2) {
        Val::Num(n) if f64::from(n as i32) == n => n as i32,
        _ => return Ok(0),
    };
    let Some(item_id) = player_equipped_item_id(state, &unit, slot) else {
        return Ok(0);
    };
    let Ok(index) = ITEMS.binary_search_by_key(&item_id, |row| row.0) else {
        return Ok(0);
    };
    if ITEMS[index].3 != INVTYPE_BAG || !borrow_state(state)?.player.present {
        return Ok(0);
    }
    let classified = borrow_state(state)?
        .global_observations
        .profession_bag_item_ids
        .contains(&item_id);
    state.push(Val::Bool(classified));
    Ok(1)
}

fn cpu_bound(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.global_observations.cpu_bound;
    state.push(value.map_or(Val::Nil, Val::Bool));
    Ok(1)
}

fn talent_master_in_range(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .global_observations
        .talent_master_in_range;
    state.push(Val::Bool(value));
    Ok(1)
}

fn pvp_gear_stat_rules(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.global_observations.pvp_gear_stat_rules;
    state.push(Val::Bool(value));
    Ok(1)
}

fn show_islands_weekly_poi(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .global_observations
        .show_islands_weekly_poi;
    state.push(Val::Bool(value));
    Ok(1)
}

fn player_difficulty_change(state: &mut LuaState) -> LuaResult<u32> {
    let permission = borrow_state(state)?
        .global_observations
        .player_difficulty_change;
    let Some((allowed, not_on_cooldown)) = permission else {
        return Ok(0);
    };
    state.push(Val::Bool(allowed));
    state.push(Val::Bool(not_on_cooldown));
    Ok(2)
}

#[cfg(modern_retail_api)]
fn platform_is_handheld(state: &mut LuaState) -> LuaResult<u32> {
    let handheld = borrow_state(state)?.global_observations.platform_handheld;
    state.push(Val::Bool(handheld));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn display_raid_roles(state: &mut LuaState) -> LuaResult<u32> {
    let display = borrow_state(state)?
        .global_observations
        .display_raid_roles_in_social_frame;
    state.push(Val::Bool(display));
    Ok(1)
}

fn dual_wield_allowed(state: &mut LuaState) -> LuaResult<u32> {
    let value = Val::Bool(borrow_state(state)?.global_observations.dual_wield_allowed);
    state.push(value);
    Ok(1)
}

fn dual_wield_penalty(state: &mut LuaState) -> LuaResult<u32> {
    let value = Val::Bool(borrow_state(state)?.global_observations.dual_wield_penalty);
    state.push(value);
    Ok(1)
}

fn ignore_dual_wield_weapon(state: &mut LuaState) -> LuaResult<u32> {
    let value = Val::Bool(
        borrow_state(state)?
            .global_observations
            .ignore_dual_wield_weapon,
    );
    state.push(value);
    Ok(1)
}

fn show_reset_instances(state: &mut LuaState) -> LuaResult<u32> {
    let value = Val::Bool(
        borrow_state(state)?
            .global_observations
            .show_reset_instances,
    );
    state.push(value);
    Ok(1)
}

fn can_change_map_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    let map = Option::<u32>::from_stack(state, 1)?;
    let allowed = {
        let sim = borrow_state(state)?;
        let observations = &sim.global_observations;
        match map {
            Some(map) => observations.maps_with_difficulty_change.contains(&map),
            None => observations.current_map_difficulty_change_allowed,
        }
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn console_active(state: &mut LuaState) -> LuaResult<u32> {
    let value = Val::Bool(borrow_state(state)?.global_observations.console_active);
    state.push(value);
    Ok(1)
}

fn jailers_tower_level(state: &mut LuaState) -> LuaResult<u32> {
    let value = Val::Num(f64::from(
        borrow_state(state)?.global_observations.jailers_tower_level,
    ));
    state.push(value);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn guild_rename_required(state: &mut LuaState) -> LuaResult<u32> {
    let required = borrow_state(state)?
        .global_observations
        .guild_rename_required;
    state.push(Val::Bool(required));
    Ok(1)
}

fn native_realm_id(state: &mut LuaState) -> LuaResult<u32> {
    let value = Val::Num(f64::from(
        borrow_state(state)?.global_observations.native_realm_id,
    ));
    state.push(value);
    Ok(1)
}

// ConnectionDocumentation.lua:60 (Retail, Forever).
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_realm_id(state: &mut LuaState) -> LuaResult<u32> {
    let value = Val::Num(f64::from(
        borrow_state(state)?.global_observations.native_realm_id,
    ));
    state.push(value);
    Ok(1)
}

// LocalizationDocumentation.lua:140,164 (Retail, Forever).
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_european_numbers(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.global_observations.european_numbers;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_european_numbers(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .global_observations
        .european_numbers = enabled;
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn query_upgrade_expansion_level(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: retain the historical simulator scenario cap until supplied.
    const UNSUPPLIED_UPGRADE_CAP: u32 = 80;
    let level = borrow_state(state)?
        .global_observations
        .upgrade_expansion_level
        .unwrap_or(UNSUPPLIED_UPGRADE_CAP);
    state.push(Val::Num(f64::from(level)));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn query_expansion_display_info(state: &mut LuaState) -> LuaResult<u32> {
    let level = u32::from_stack(state, 1)?;
    let release = match crate::lua_bridge::stack_val(state, 2) {
        Val::Nil => DEFAULT_RELEASE_TYPE,
        _ => u32::from_stack(state, 2)?,
    };
    let record = {
        let sim = borrow_state(state)?;
        select_expansion_display_info(&sim.global_observations, level, release)?
    };
    let value = crate::c_api::allocate_lua_value_from_json(state, &record);
    state.push(value);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn select_expansion_display_info(
    observations: &GlobalObservations,
    level: u32,
    release: u32,
) -> LuaResult<serde_json::Value> {
    if let Some(records) = &observations.expansion_display_records {
        return find_expansion_display(records, level, release);
    }
    match CLIENT_EXPANSION_DISPLAY {
        Some(json) => find_expansion_display(&parse_client_display(json)?, level, release),
        // INFERRED: a client without a pinned export keeps the empty display.
        None => encode_expansion_display(&ExpansionDisplayInfo::default()),
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn parse_client_display(json: &str) -> LuaResult<Vec<ExpansionDisplayRecord>> {
    serde_json::from_str(json).map_err(|error| runtime_error(format!("expansion display: {error}")))
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn find_expansion_display(
    records: &[ExpansionDisplayRecord],
    level: u32,
    release: u32,
) -> LuaResult<serde_json::Value> {
    match records
        .iter()
        .find(|record| record.expansion_level == level && record.release_type == release)
    {
        Some(record) => encode_expansion_display(&record.info),
        None => Ok(serde_json::Value::Null),
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn encode_expansion_display(info: &ExpansionDisplayInfo) -> LuaResult<serde_json::Value> {
    serde_json::to_value(info).map_err(|error| runtime_error(format!("expansion display: {error}")))
}

fn query_max_warband_group_count(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: retain the former simulator's unsupplied group cap.
    const UNSUPPLIED_MAX_GROUPS: u32 = 4;
    let count = borrow_state(state)?
        .global_observations
        .max_warband_group_count
        .unwrap_or(UNSUPPLIED_MAX_GROUPS);
    state.push(Val::Num(f64::from(count)));
    Ok(1)
}

fn os_locale(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.global_observations.os_locale.clone();
    let value = create_string(state, &value);
    state.push(value);
    Ok(1)
}

fn parental_kick_seconds(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .global_observations
        .parental_kick_seconds
        .map_or(Val::Nil, Val::Num);
    state.push(value);
    Ok(1)
}

fn taxi_benchmark_mode(state: &mut LuaState) -> LuaResult<u32> {
    let value = Val::Bool(borrow_state(state)?.global_observations.taxi_benchmark_mode);
    state.push(value);
    Ok(1)
}

// INFERRED: update the local toggle, with no effect attributed to the second argument.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_taxi_benchmark_mode(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = Option::<bool>::from_stack(state, 1)?.unwrap_or(false);
    borrow_state_mut(state)?
        .global_observations
        .taxi_benchmark_mode = enabled;
    Ok(0)
}

fn collision_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let value = Val::Bool(borrow_state(state)?.global_observations.collision_enabled);
    state.push(value);
    Ok(1)
}

// INFERRED: retain the previous secured-account scenario when no input is supplied.
fn account_secured(state: &mut LuaState) -> LuaResult<u32> {
    let secured = borrow_state(state)?
        .global_observations
        .account_secured
        .unwrap_or(true);
    state.push(Val::Bool(secured));
    Ok(1)
}

// INFERRED: use the same supplied artifact record as C_ArtifactUI's getters.
fn has_artifact_equipped(state: &mut LuaState) -> LuaResult<u32> {
    let equipped = borrow_state(state)?.equipped_artifact.is_some();
    state.push(Val::Bool(equipped));
    Ok(1)
}

fn partial_play_time(state: &mut LuaState) -> LuaResult<u32> {
    let partial =
        borrow_state(state)?.global_observations.play_time_status == PlayTimeStatus::Partial;
    state.push(Val::Bool(partial));
    Ok(1)
}

fn no_play_time(state: &mut LuaState) -> LuaResult<u32> {
    let exhausted =
        borrow_state(state)?.global_observations.play_time_status == PlayTimeStatus::Exhausted;
    state.push(Val::Bool(exhausted));
    Ok(1)
}

fn billing_time_rested(state: &mut LuaState) -> LuaResult<u32> {
    let minutes = borrow_state(state)?.global_observations.billing_time_rested;
    state.push(Val::Num(f64::from(minutes)));
    Ok(1)
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn character_newly_boosted(state: &mut LuaState) -> LuaResult<u32> {
    let boosted = borrow_state(state)?
        .global_observations
        .character_newly_boosted;
    state.push(Val::Bool(boosted));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn party_lfg_backfill_allowed(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = borrow_state(state)?
        .global_observations
        .party_lfg_backfill_allowed;
    state.push(Val::Bool(allowed));
    Ok(1)
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn current_arena_season(state: &mut LuaState) -> LuaResult<u32> {
    let season = borrow_state(state)?
        .global_observations
        .current_arena_season;
    state.push(Val::Num(f64::from(season)));
    Ok(1)
}

fn tournament_realm(state: &mut LuaState) -> LuaResult<u32> {
    let value = Val::Bool(borrow_state(state)?.global_observations.tournament_realm);
    state.push(value);
    Ok(1)
}

fn special_splash_screen(state: &mut LuaState) -> LuaResult<u32> {
    let value = Val::Bool(
        borrow_state(state)?
            .global_observations
            .special_splash_screen,
    );
    state.push(value);
    Ok(1)
}

fn splash_frame_allowed(state: &mut LuaState) -> LuaResult<u32> {
    let value = Val::Bool(
        borrow_state(state)?
            .global_observations
            .splash_frame_allowed,
    );
    state.push(value);
    Ok(1)
}

#[cfg(test)]
const HOST_VALUES_1: &str = r#"
        A_Admin.SetGlobalObservations('{"dualWieldAllowed":true,"dualWieldPenalty":false,"ignoreDualWieldWeapon":true,"showResetInstances":true,"consoleActive":false,"jailersTowerLevel":7,"nativeRealmId":501}')
        assert(CanDualWield() == true)
        assert(HasDualWieldPenalty() == false)
        assert(HasIgnoreDualWieldWeapon() == true)
        assert(CanShowResetInstances() == true)
        assert(ConsoleIsActive() == false)
        assert(GetJailersTowerLevel() == 7)
        assert(GetNativeRealmID() == 501)
        A_Admin.SetGlobalObservations('{"dualWieldAllowed":false,"dualWieldPenalty":true,"ignoreDualWieldWeapon":false,"showResetInstances":false,"consoleActive":true,"jailersTowerLevel":12,"nativeRealmId":672}')
        assert(CanDualWield() == false)
        assert(HasDualWieldPenalty() == true)
        assert(HasIgnoreDualWieldWeapon() == false)
        assert(CanShowResetInstances() == false)
        assert(ConsoleIsActive() == true)
        assert(GetJailersTowerLevel() == 12)
        assert(GetNativeRealmID() == 672)
        A_Admin.SetGlobalObservations('{}')
        assert(CanDualWield() == false)
        assert(HasDualWieldPenalty() == false)
        assert(HasIgnoreDualWieldWeapon() == false)
        assert(CanShowResetInstances() == false)
        assert(ConsoleIsActive() == false)
        assert(GetJailersTowerLevel() == 0)
        assert(GetNativeRealmID() == 0)
    "#;

#[cfg(test)]
#[test]
fn global_observations_1_replace_host_values() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(HOST_VALUES_1)
        .unwrap();
}

#[cfg(test)]
const HOST_VALUES_2: &str = r#"
        A_Admin.SetGlobalObservations('{"osLocale":"frFR","parentalKickSeconds":180.0,"taxiBenchmarkMode":true,"collisionEnabled":false,"tournamentRealm":true,"specialSplashScreen":false,"splashFrameAllowed":true}')
        assert(GetOSLocale() == "frFR")
        assert(GetSecondsUntilParentalControlsKick() == 180.0)
        assert(GetTaxiBenchmarkMode() == true)
        assert(IsCollisionEnabled() == false)
        assert(IsOnTournamentRealm() == true)
        assert(ShouldShowSpecialSplashScreen() == false)
        assert(SplashFrameCanBeShown() == true)
        A_Admin.SetGlobalObservations('{"osLocale":"enUS","parentalKickSeconds":60.0,"taxiBenchmarkMode":false,"collisionEnabled":true,"tournamentRealm":false,"specialSplashScreen":true,"splashFrameAllowed":false}')
        assert(GetOSLocale() == "enUS")
        assert(GetSecondsUntilParentalControlsKick() == 60.0)
        assert(GetTaxiBenchmarkMode() == false)
        assert(IsCollisionEnabled() == true)
        assert(IsOnTournamentRealm() == false)
        assert(ShouldShowSpecialSplashScreen() == true)
        assert(SplashFrameCanBeShown() == false)
        A_Admin.SetGlobalObservations('{}')
        assert(GetOSLocale() == "")
        assert(GetSecondsUntilParentalControlsKick() == nil)
        assert(GetTaxiBenchmarkMode() == false)
        assert(IsCollisionEnabled() == false)
        assert(IsOnTournamentRealm() == false)
        assert(ShouldShowSpecialSplashScreen() == false)
        assert(SplashFrameCanBeShown() == false)
    "#;

#[cfg(test)]
#[test]
fn global_observations_2_replace_host_values() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(HOST_VALUES_2)
        .unwrap();
}

#[cfg(test)]
#[test]
fn map_difficulty_observations_distinguish_map_and_current_selector() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetGlobalObservations('{"mapsWithDifficultyChange":[10],"currentMapDifficultyChangeAllowed":false}')
        assert(CanMapChangeDifficulty(10) and not CanMapChangeDifficulty(20))
        assert(not CanMapChangeDifficulty())
        A_Admin.SetGlobalObservations('{"mapsWithDifficultyChange":[20],"currentMapDifficultyChangeAllowed":true}')
        assert(not CanMapChangeDifficulty(10) and CanMapChangeDifficulty(20))
        assert(CanMapChangeDifficulty(nil))
    "#).unwrap();
}

#[cfg(test)]
#[test]
fn cpu_bound_observation_preserves_unknown() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetGlobalObservations('{"cpuBound":true}')
        assert(IsCpuBound() == true)
        A_Admin.SetGlobalObservations('{"cpuBound":false}')
        assert(IsCpuBound() == false)
        A_Admin.SetGlobalObservations('{}')
        assert(select('#', IsCpuBound()) == 1 and IsCpuBound() == nil)
    "#,
        )
        .unwrap();
}

#[cfg(test)]
#[test]
fn talent_master_distance_reads_supplied_result() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetGlobalObservations('{"talentMasterInRange":true}')
        assert(CheckTalentMasterDist() == true)
        A_Admin.SetGlobalObservations('{"talentMasterInRange":false}')
        assert(CheckTalentMasterDist() == false)
    "#,
        )
        .unwrap();
}

#[cfg(test)]
#[test]
fn pvp_gear_stat_rule_reads_supplied_result() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetGlobalObservations('{"pvpGearStatRules":true}')
        assert(GetPVPGearStatRules() == true)
        A_Admin.SetGlobalObservations('{"pvpGearStatRules":false}')
        assert(GetPVPGearStatRules() == false)
    "#,
        )
        .unwrap();
}

#[cfg(test)]
#[test]
fn islands_weekly_poi_reads_supplied_result() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetGlobalObservations('{"showIslandsWeeklyPoi":true}')
        assert(ShouldShowIslandsWeeklyPOI() == true)
        A_Admin.SetGlobalObservations('{"showIslandsWeeklyPoi":false}')
        assert(ShouldShowIslandsWeeklyPOI() == false)
    "#,
        )
        .unwrap();
}

#[cfg(test)]
#[test]
fn player_difficulty_permission_preserves_independent_flags() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetGlobalObservations('{"playerDifficultyChange":[true,false],"currentMapDifficultyChangeAllowed":false}')
        local allowed, ready = CanChangePlayerDifficulty()
        assert(allowed == true and ready == false)
        assert(not CanMapChangeDifficulty())
        A_Admin.SetGlobalObservations('{"playerDifficultyChange":[false,true],"currentMapDifficultyChangeAllowed":true}')
        local allowed, ready = CanChangePlayerDifficulty()
        assert(allowed == false and ready == true)
        assert(CanMapChangeDifficulty())
        A_Admin.SetGlobalObservations('{}')
        assert(select('#', CanChangePlayerDifficulty()) == 0)
    "#).unwrap();
}

// INFERRED R88h123: the offline host completes a supplied request synchronously.
// No response is manufactured before the host supplies played-time observations.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn request_time_played(state: &mut LuaState) -> LuaResult<u32> {
    let played = borrow_state(state)?.global_observations.played_seconds;
    if let Some((total, level)) = played {
        super::super::state_backed_queries::dispatch_event_now(
            state,
            "TIME_PLAYED_MSG",
            &[Val::Num(total.into()), Val::Num(level.into())],
        )?;
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_time_played(state: &mut LuaState) -> LuaResult<u32> {
    let total = u32::from_stack(state, 1)?;
    let level = u32::from_stack(state, 2)?;
    if level > total {
        return Err(runtime_error(
            "SetTimePlayed: level time exceeds total time",
        ));
    }
    borrow_state_mut(state)?.global_observations.played_seconds = Some((total, level));
    Ok(0)
}

fn should_show_expansion_upgrade_banner(state: &mut LuaState) -> LuaResult<u32> {
    let shown = borrow_state(state)?
        .global_observations
        .show_expansion_upgrade_banner;
    state.push(Val::Bool(shown));
    Ok(1)
}
