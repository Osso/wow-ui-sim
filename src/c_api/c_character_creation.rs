//! Glue-only character-creation mode and facing inputs.

use crate::c_api::ensure_namespace;
use crate::c_api::helpers::bad_argument;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::WowLuaEnv;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_static,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use crate::screen::ScreenKind;
use rilua::table_security::unwrap_secret;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val};

/// Host-supplied data for the normal starting-zone choice.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StartingZoneChoiceInput {
    pub zone_name: String,
    pub zone_image_atlas: Option<String>,
}

/// Host inputs for GetStartingZoneChoices. Defaults represent no supplied data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StartingZoneChoicesInput {
    /// None means no matching normal-zone record was supplied.
    pub normal_choice: Option<StartingZoneChoiceInput>,
    /// Applied only when a normal-zone record exists; None means no signal.
    pub restricted_to_npe: Option<bool>,
}

/// Supplied candidate data and 32-bit draws for a character creation reset.
#[derive(Clone, Debug, Default)]
pub struct CreationResetInput {
    pub races: Vec<u8>,
    pub race_draw: u32,
    pub classes_by_race: std::collections::HashMap<u8, CreationResetClasses>,
    pub class_draw: u32,
}

/// The accepted default candidate, or the qualifying alternatives, for one race.
#[derive(Clone, Debug, Default)]
pub struct CreationResetClasses {
    pub accepted_default: Option<u8>,
    pub candidates: Vec<u8>,
}

const HUMAN_RACE_ID: u8 = 1;
const WARRIOR_CLASS_ID: u8 = 1;

impl CreationResetInput {
    pub(crate) fn offline_fixture() -> Self {
        Self {
            races: vec![HUMAN_RACE_ID],
            classes_by_race: std::collections::HashMap::from([(
                HUMAN_RACE_ID,
                CreationResetClasses {
                    accepted_default: Some(WARRIOR_CLASS_ID),
                    candidates: Vec::new(),
                },
            )]),
            ..Default::default()
        }
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod class_catalog;
#[cfg(feature = "retail-12-1-5")]
mod class_visual_requests;
pub(crate) mod classic_glue;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod modern_glue;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod random_names;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod race_catalog;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use race_catalog::race_id_of_file_name;

/// One racial ability row and its signed DB2 comparison key.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct CreationRacialAbility {
    pub order: i32,
    #[serde(flatten)]
    pub ability: crate::lua_api::state::AlliedRaceRacialAbility,
}

/// Host-supplied replacement for a race's base rows, split into primary and extra lists.
#[derive(Clone, Debug, Default)]
pub struct CreationRacialAbilities {
    pub primary: Vec<CreationRacialAbility>,
    pub extra: Vec<CreationRacialAbility>,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_female_creation_sex(sex: i64) -> bool {
    // Enum.UnitSex.Female in the pinned generated documentation.
    sex == 1
}

/// Host-supplied fields read by the Retail class eligibility tooltip.
#[derive(Clone, Debug)]
pub struct ClassRaceInput {
    pub race_id: i64,
    pub name: String,
    pub faction: String,
    pub is_allied: bool,
    pub is_neutral: bool,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn register_creation_restrictions(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_CharacterCreation")?;
    table_set_rust_fn_static(state, ns, "GetBlockedRaces", get_blocked_races)?;
    table_set_rust_fn_static(state, ns, "GetCreateBackgroundModel", background_model)?;
    register_race_lookups(state, ns)?;
    register_model_alpha(state, ns)?;
    register_creation_selection(state, ns)?;
    #[cfg(feature = "retail-12-1-5")]
    register_retail_creation_restrictions(state, ns)?;
    Ok(())
}

#[cfg(feature = "retail-12-1-5")]
fn register_retail_creation_restrictions(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    register_template_catalog(state, ns)?;
    #[cfg(feature = "retail-12-1-5")]
    table_set_rust_fn_static(
        state,
        ns,
        "GetAlliedRaceAchievementRequirements",
        get_allied_requirements,
    )?;
    #[cfg(feature = "retail-12-1-5")]
    table_set_rust_fn_static(
        state,
        ns,
        "GetClassAchievementRequirements",
        get_class_requirements,
    )?;
    #[cfg(feature = "retail-12-1-5")]
    table_set_rust_fn_static(
        state,
        ns,
        "GetValidRacesForClass",
        get_valid_races_for_class,
    )?;
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_race_lookups(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // `GetRaceIDFromName` is Glue-only (VERIFIED Retail CSV): it is
    // registered by the screen-gated path, not here. See
    // `register_race_id_from_name_glue`.
    let lookups: [(&str, fn(&mut LuaState) -> LuaResult<u32>); 4] = [
        ("GetAvailableRaces", race_catalog::publish_available_races),
        ("GetRaceDataByID", race_catalog::publish_race_data_by_id),
        ("GetFactionForRace", race_catalog::publish_faction_for_race),
        ("GetNameForRace", race_catalog::publish_name_for_race),
    ];
    for (name, lookup) in lookups {
        table_set_rust_fn_static(state, ns, name, lookup)?;
    }
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_creation_selection(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetCharacterCreateType", query_creation_type)?;
    table_set_rust_fn_static(state, ns, "SetCharacterCreateType", set_creation_type)?;
    table_set_rust_fn_static(
        state,
        ns,
        "IsTimerunningEnabled",
        is_creation_timerunning_enabled,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "SetTimerunningSeasonID",
        set_creation_timerunning_season,
    )?;
    table_set_rust_fn_static(state, ns, "GetSelectedRace", query_creation_race)?;
    table_set_rust_fn_static(state, ns, "SetSelectedRace", set_creation_race)?;
    register_class_catalog(state, ns)?;
    table_set_rust_fn_static(state, ns, "SetSelectedClass", set_creation_class)?;
    table_set_rust_fn_static(state, ns, "GetSelectedSex", query_creation_sex)?;
    table_set_rust_fn_static(state, ns, "SetSelectedSex", set_creation_sex)?;
    table_set_rust_fn_static(state, ns, "ResetCharCustomize", reset_character_creation)?;
    register_racial_traits_input(state)?;
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_racial_traits_input(state: &mut LuaState) -> LuaResult<()> {
    let globals = state.global;
    table_set_rust_fn_static(
        state,
        globals,
        "__wow_character_create_racial_traits",
        race_catalog::publish_racial_traits,
    )?;
    table_set_rust_fn_static(
        state,
        globals,
        "__wow_character_create_race_text",
        race_catalog::publish_race_text,
    )
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn query_creation_type(state: &mut LuaState) -> LuaResult<u32> {
    let kind = borrow_state(state)?.character_create_type;
    state.push(Val::Num(kind as f64));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_creation_type(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let kind = Option::<i64>::from_stack(state, 1)?.unwrap_or_default();
    borrow_state_mut(state)?.character_create_type = kind;
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_creation_timerunning_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?
        .character_create_timerunning_season
        .is_some();
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_creation_timerunning_season(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let season = Option::<i64>::from_stack(state, 1)?;
    borrow_state_mut(state)?.character_create_timerunning_season = season;
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn reset_character_creation(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let input = &sim.character_create_reset;
    let race = pick_reset_candidate(&input.races, input.race_draw).unwrap_or(HUMAN_RACE_ID);
    let class = pick_reset_class(input, race, sim.game_rules.active_game_mode);
    let race_id = i64::from(race as i8);
    if sim.character_create_selected_race_id != race_id
        || !sim.character_create_altered_form_races.contains(&race_id)
    {
        sim.character_create_viewing_altered_form = false;
    }
    sim.character_create_selected_race_id = race_id;
    sim.character_create_selected_class_id = i64::from(class as i8);
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn pick_reset_candidate(candidates: &[u8], draw: u32) -> Option<u8> {
    // VERIFIED (70688/70707): use the high half of the unsigned product.
    let index = (u64::from(draw) * candidates.len() as u64) >> u32::BITS;
    candidates.get(index as usize).copied()
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn pick_reset_class(input: &CreationResetInput, race: u8, game_mode: i32) -> u8 {
    use sim_game_rules::{PLUNDERSTORM, WOWHACK};
    // VERIFIED (70688/70707): these two modes write class bytes directly.
    const PLUNDERSTORM_CLASS_ID: u8 = 14;
    const WOWHACK_CLASS_ID: u8 = 15;
    match game_mode {
        PLUNDERSTORM => return PLUNDERSTORM_CLASS_ID,
        WOWHACK => return WOWHACK_CLASS_ID,
        _ => {}
    }
    input.classes_by_race.get(&race).map_or(0, |classes| {
        classes
            .accepted_default
            .or_else(|| pick_reset_candidate(&classes.candidates, input.class_draw))
            .unwrap_or(0)
    })
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn query_creation_race(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.character_create_selected_race_id;
    state.push(Val::Num(id as f64));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_creation_race(state: &mut LuaState) -> LuaResult<u32> {
    let requested = stack_val(state, 1);
    let catalog = LuaApiMut::get_global_val(state, "__wow_character_create_races");
    let row = find_creation_catalog_row(state, catalog, "raceID", requested)
        .unwrap_or_else(|| catalog_row(state, catalog, 1));
    let id = creation_catalog_id(state, row, "raceID")?;
    let mut sim = borrow_state_mut(state)?;
    if sim.character_create_selected_race_id != id {
        sim.character_create_viewing_altered_form = false;
        sim.character_create_selected_race_id = id;
        sim.character_creation.aux_models.clear();
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_class_catalog(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        ns,
        "GetSelectedClass",
        class_catalog::publish_selected_class,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetAvailableClasses",
        class_catalog::publish_available_classes,
    )
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_creation_class(state: &mut LuaState) -> LuaResult<u32> {
    let requested = stack_val(state, 1);
    let catalog = LuaApiMut::get_global_val(state, "__wow_character_create_classes");
    let accepted = find_creation_catalog_row(state, catalog, "classID", requested);
    let row = accepted.unwrap_or_else(|| catalog_row(state, catalog, 1));
    let id = creation_catalog_id(state, row, "classID")?;
    let has_altered_model = selected_race_has_altered_model_value(state)?;
    let mut sim = borrow_state_mut(state)?;
    sim.character_create_selected_class_id = id;
    if accepted.is_some() {
        sim.character_creation.aux_models.clear();
    }
    if !has_altered_model {
        sim.character_create_viewing_altered_form = false;
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn catalog_row(state: &LuaState, catalog: Val, index: i64) -> Val {
    let Val::Table(table) = catalog else {
        return Val::Nil;
    };
    state
        .gc
        .tables
        .get(table)
        .map_or(Val::Nil, |t| t.get_int(index))
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn find_creation_catalog_row(
    state: &mut LuaState,
    catalog: Val,
    key: &str,
    id: Val,
) -> Option<Val> {
    if !matches!(id, Val::Num(_)) {
        return None;
    }
    for index in 1.. {
        let row = catalog_row(state, catalog, index);
        if row == Val::Nil {
            break;
        }
        if crate::lua_api::methods::table_get(state, row, key) == id {
            return Some(row);
        }
    }
    None
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn creation_catalog_id(state: &mut LuaState, row: Val, key: &str) -> LuaResult<i64> {
    match crate::lua_api::methods::table_get(state, row, key) {
        Val::Num(id) => Ok(id as i64),
        _ => Err(rilua::runtime_error(format!(
            "missing character creation catalog {key}"
        ))),
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn query_creation_sex(state: &mut LuaState) -> LuaResult<u32> {
    let sex = borrow_state(state)?.character_create_selected_sex;
    state.push(Val::Num(sex as f64));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_creation_sex(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let sex = Option::<i64>::from_stack(state, 1)?.unwrap_or_default();
    let has_altered_model = selected_race_has_altered_model_value(state)?;
    let mut sim = borrow_state_mut(state)?;
    sim.character_create_selected_sex = sex;
    sim.character_creation.aux_models.clear();
    if !has_altered_model {
        sim.character_create_viewing_altered_form = false;
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn background_model(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.character_create_background_model;
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_model_alpha(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // `SetModelAlpha` stays unconditional (base publication).
    // `GetModelAlpha` is Glue-only (VERIFIED Retail CSV); see
    // `register_model_alpha_glue` and the screen-gated path.
    table_set_rust_fn_static(state, ns, "SetModelAlpha", set_model_alpha)
}

/// Glue-only `GetModelAlpha` (VERIFIED Retail CSV row 695; Forever Game
/// publication UNKNOWN, so absent in Game like base).
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_model_alpha_glue(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetModelAlpha", get_model_alpha)
}

/// Glue-only `GetRaceIDFromName` (VERIFIED Retail CSV row 699; Forever
/// Game publication UNKNOWN, so absent in Game like base).
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_race_id_from_name_glue(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        ns,
        "GetRaceIDFromName",
        race_catalog::publish_race_id_from_name,
    )
}

// VERIFIED (70688/70707): one float arg, clamp to [0,1] with
// NaN/out-of-range becoming 0, store, zero returns, read back via getter.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_model_alpha(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let value = f64::from_stack(state, 1)?;
    let stored = if value.is_nan() || !(0.0..=1.0).contains(&value) {
        0.0
    } else {
        value as f32
    };
    borrow_state_mut(state)?.character_create_model_alpha = stored;
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_model_alpha(state: &mut LuaState) -> LuaResult<u32> {
    let alpha = borrow_state(state)?.character_create_model_alpha;
    state.push(Val::Num(f64::from(alpha)));
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn register_template_catalog(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetNumCharacterTemplates", template_count)?;
    table_set_rust_fn_static(state, ns, "GetCharacterTemplateInfo", template_info)
}

#[cfg(feature = "retail-12-1-5")]
fn template_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.character_create_templates.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn template_info(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let index = u32::from_stack(state, 1)?;
    let Some(offset) = index.checked_sub(1) else {
        return Ok(0);
    };
    let template = borrow_state(state)?
        .character_create_templates
        .get(offset as usize)
        .cloned();
    let Some((name, description)) = template else {
        return Ok(0);
    };
    let name = create_string(state, &name);
    state.push(name);
    let description = create_string(state, &description);
    state.push(description);
    Ok(2)
}

#[cfg(feature = "retail-12-1-5")]
fn get_valid_races_for_class(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::helpers::set_table_array;
    use crate::lua_bridge::FromStack;

    let class_id = i64::from_stack(state, 1)?;
    let races = borrow_state(state)?
        .character_create_valid_races
        .get(&class_id)
        .cloned()
        .unwrap_or_default();
    let result = create_table(state);
    state.push(result);
    for (index, race) in races.iter().enumerate() {
        let row = valid_race_row(state, race);
        set_table_array(state, result, index as i64 + 1, row);
    }
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn valid_race_row(state: &mut LuaState, race: &ClassRaceInput) -> Val {
    let row = create_table(state);
    table_set_static(state, row, "raceID", Val::Num(race.race_id as f64));
    let name = create_string(state, &race.name);
    table_set_static(state, row, "name", name);
    let faction = create_string(state, &race.faction);
    table_set_static(state, row, "factionInternalName", faction);
    table_set_static(state, row, "isAlliedRace", Val::Bool(race.is_allied));
    table_set_static(state, row, "isNeutralRace", Val::Bool(race.is_neutral));
    row
}

#[cfg(feature = "retail-12-1-5")]
fn get_class_requirements(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::helpers::set_table_array;
    use crate::lua_bridge::FromStack;

    let race_id = i64::from_stack(state, 1)?;
    let class_id = i64::from_stack(state, 2)?;
    let requirements = borrow_state(state)?
        .character_create_class_requirements
        .get(&(race_id, class_id))
        .cloned()
        .unwrap_or_default();
    let result = create_table(state);
    state.push(result);
    for (index, requirement) in requirements.iter().enumerate() {
        let text = create_string(state, requirement);
        set_table_array(state, result, index as i64 + 1, text);
    }
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_blocked_races(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::helpers::set_table_array;

    let races = borrow_state(state)?.character_create_blocked_races.clone();
    let result = create_table(state);
    state.push(result);
    for (index, (id, reason)) in races.iter().enumerate() {
        let row = create_table(state);
        table_set_static(state, row, "raceID", Val::Num(*id as f64));
        let reason = create_string(state, reason);
        table_set_static(state, row, "blockReason", reason);
        set_table_array(state, result, index as i64 + 1, row);
    }
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn get_allied_requirements(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::helpers::set_table_array;
    use crate::lua_bridge::FromStack;
    let race = i64::from_stack(state, 1)?;
    let requirements = borrow_state(state)?
        .character_create_allied_race_requirements
        .get(&race)
        .cloned()
        .unwrap_or_default();
    let result = create_table(state);
    state.push(result);
    for (index, requirement) in requirements.iter().enumerate() {
        let text = create_string(state, requirement);
        set_table_array(state, result, index as i64 + 1, text);
    }
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
pub(crate) fn register_allied_requirements_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function(
        "SetAlliedRaceAchievementRequirements",
        supply_allied_requirements,
    )
}

#[cfg(feature = "retail-12-1-5")]
fn supply_allied_requirements(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = i64::from_stack(state, 1)?;
    let json = String::from_stack(state, 2)?;
    let requirements: Vec<String> =
        serde_json::from_str(&json).map_err(|error| rilua::runtime_error(error.to_string()))?;
    borrow_state_mut(state)?
        .character_create_allied_race_requirements
        .insert(id, requirements);
    Ok(0)
}

const SET_IN_CHARACTER_CREATE_USAGE: &str =
    "Usage: C_CharacterCreation.SetInCharacterCreate(inCharacterCreate)";
const SET_VIEWING_ALTERED_FORM_USAGE: &str =
    "Usage: C_CharacterCreation.SetViewingAlteredForm(isViewingAlteredForm)";
const SET_BLUR_ENABLED_USAGE: &str = "Usage: C_CharacterCreation.SetBlurEnabled(enabled)";
const SET_CAMERA_ZOOM_LEVEL_USAGE: &str =
    "Usage: C_CharacterCreation.SetCameraZoomLevel(zoomLevel [, keepCustomZoom])";
const SET_MODEL_DRESS_STATE_USAGE: &str =
    "Usage: C_CharacterCreation.SetModelDressState(dressedState)";
const SET_SELECTED_PREVIEW_GEAR_TYPE_USAGE: &str =
    "Usage: C_CharacterCreation.SetSelectedPreviewGearType(gearType)";
const MAX_CHARACTER_CREATE_CAMERA_ZOOM: i32 = 100;
const CHARACTER_CREATE_BYTE_MODULUS: f64 = 256.0;
const NEW_CHAR_GEAR_START: u8 = 0;
const NEW_CHAR_GEAR_PREVIEW: u8 = 1;
const SET_CHARACTER_CREATE_FACING_USAGE: &str =
    "Usage: C_CharacterCreation.SetCharacterCreateFacing(degrees)";
// R36 marks the displayed bounds as inferred; tests check only the stable prefix and usage.
const SET_CHARACTER_CREATE_FACING_RANGE_ERROR: &str = concat!(
    "outside of expected range -3.402823e+38 to 3.402823e+38 - ",
    "Usage: C_CharacterCreation.SetCharacterCreateFacing(degrees)"
);
const SET_CHARACTER_CREATE_FACING_FINITE_ERROR: &str =
    "must be a finite number - Usage: C_CharacterCreation.SetCharacterCreateFacing(degrees)";
const DEGREES_PER_HALF_TURN: f32 = 180.0;

/// Update Glue-only character-creation members for the selected screen.
pub(crate) fn update_screen_registration(env: &WowLuaEnv, screen: ScreenKind) {
    if ACTIVE.has_classic_glue() {
        classic_glue::update_registration(env.lua.borrow_mut().state_mut(), screen.is_glue())
            .expect("register Classic Glue character-creation members");
        return;
    }
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return;
    }

    if screen == ScreenKind::CharacterCreate && ACTIVE.shares_retail_12_api() {
        env.state.borrow_mut().character_create_viewing_altered_form = false;
    }

    let mut lua = env.lua.borrow_mut();
    update_registration(lua.state_mut(), screen.is_glue())
        .expect("register Glue-only C_CharacterCreation members for the selected screen");
}

fn update_registration(state: &mut LuaState, is_glue: bool) -> LuaResult<()> {
    update_altered_form_model_helper(state, is_glue)?;
    let namespace = match LuaApiMut::get_global_val(state, "C_CharacterCreation") {
        Val::Table(namespace) => namespace,
        _ if is_glue => ensure_namespace(state, "C_CharacterCreation")?,
        _ => return Ok(()),
    };

    #[cfg(all(
        any(feature = "retail-12-1-5", feature = "client-wowforever"),
        not(feature = "client-ptr")
    ))]
    super::c_character_creation_submit::update_registration(state, namespace, is_glue)?;
    #[cfg(feature = "client-ptr")]
    super::c_character_creation_submit_ptr::update_registration(state, namespace, is_glue)?;
    super::c_character_creation_naming::update_validation_registration(state, namespace, is_glue)?;
    update_default_facing_registration(state, namespace, is_glue)?;
    #[cfg(feature = "retail-12-1-5")]
    class_visual_requests::update_registration(state, namespace, is_glue)?;
    update_retail_and_forever_registration(state, namespace, is_glue)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    modern_glue::update_registration(state, namespace, is_glue)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    update_glue_race_lookup_registration(state, namespace, is_glue)?;
    update_creation_policy_registration(state, namespace, is_glue)?;
    update_starting_zone_choices_registration(state, namespace, is_glue)
}

fn update_creation_policy_registration(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    is_glue: bool,
) -> LuaResult<()> {
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    let queries: [(&str, fn(&mut LuaState) -> LuaResult<u32>); 5] = [
        ("UseBeginnerMode", use_beginner_mode),
        ("IsUsingCharacterTemplate", is_using_character_template),
        ("IsForcingCharacterTemplate", is_forcing_character_template),
        ("IsNewPlayerRestricted", is_new_player_restricted),
        ("IsTrialAccountRestricted", is_trial_account_restricted),
    ];
    for (name, query) in queries {
        if is_glue {
            table_set_rust_fn_static(state, namespace, name, query)?;
        } else {
            table_set_static(state, Val::Table(namespace), name, Val::Nil);
        }
    }
    Ok(())
}

fn is_new_player_restricted(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = borrow_state(state)?.character_create_new_player_restricted;
    state.push(Val::Bool(restricted));
    Ok(1)
}

fn is_trial_account_restricted(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = borrow_state(state)?.character_create_trial_account_restricted;
    state.push(Val::Bool(restricted));
    Ok(1)
}

fn is_using_character_template(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.character_create_using_template;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn is_forcing_character_template(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.character_create_forcing_template;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn use_beginner_mode(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.character_create_beginner_mode;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn update_altered_form_model_helper(state: &mut LuaState, is_glue: bool) -> LuaResult<()> {
    let global = state.global;
    if is_glue && ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            global,
            "__wow_character_create_has_altered_model",
            selected_race_has_altered_model,
        )
    } else {
        table_set_static(
            state,
            Val::Table(global),
            "__wow_character_create_has_altered_model",
            Val::Nil,
        );
        Ok(())
    }
}

fn update_starting_zone_choices_registration(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    is_glue: bool,
) -> LuaResult<()> {
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }

    if is_glue {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetStartingZoneChoices",
            get_starting_zone_choices,
        )
    } else {
        table_set_static(
            state,
            Val::Table(namespace),
            "GetStartingZoneChoices",
            Val::Nil,
        );
        Ok(())
    }
}

fn update_default_facing_registration(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    is_glue: bool,
) -> LuaResult<()> {
    if is_glue {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetDefaultCharacterCreateFacing",
            read_default_character_create_facing,
        )
    } else {
        table_set_static(
            state,
            Val::Table(namespace),
            "GetDefaultCharacterCreateFacing",
            Val::Nil,
        );
        Ok(())
    }
}

fn update_retail_and_forever_registration(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    is_glue: bool,
) -> LuaResult<()> {
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }

    if is_glue {
        register_retail_and_forever_glue_apis(state, namespace)
    } else {
        for member in [
            "SetInCharacterCreate",
            "GetCharacterCreateFacing",
            "SetCharacterCreateFacing",
            "SetViewingAlteredForm",
            "IsViewingAlteredForm",
            "SetBlurEnabled",
            "GetCurrentCameraZoom",
            "SetCameraZoomLevel",
            "SetModelDressState",
            "SetSelectedPreviewGearType",
        ] {
            table_set_static(state, Val::Table(namespace), member, Val::Nil);
        }
        Ok(())
    }
}

/// Screen-gated race lookup + model-alpha getter: Glue-only on Retail
/// and WowForever, absent (nil) in Game. Follows the same pattern as
/// `update_creation_policy_registration`.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn update_glue_race_lookup_registration(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    is_glue: bool,
) -> LuaResult<()> {
    if is_glue {
        register_model_alpha_glue(state, namespace)?;
        register_race_id_from_name_glue(state, namespace)?;
    } else {
        for member in ["GetModelAlpha", "GetRaceIDFromName"] {
            table_set_static(state, Val::Table(namespace), member, Val::Nil);
        }
    }
    Ok(())
}

fn register_retail_and_forever_glue_apis(
    state: &mut LuaState,
    namespace: GcRef<Table>,
) -> LuaResult<()> {
    register_character_create_mode_apis(state, namespace)?;
    register_character_create_altered_form_apis(state, namespace)?;
    register_character_create_preview_apis(state, namespace)
}

fn register_character_create_mode_apis(
    state: &mut LuaState,
    namespace: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "SetInCharacterCreate",
        set_in_character_create,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetCharacterCreateFacing",
        get_character_create_facing,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetCharacterCreateFacing",
        set_character_create_facing,
    )
}

fn register_character_create_altered_form_apis(
    state: &mut LuaState,
    namespace: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "SetViewingAlteredForm",
        set_viewing_altered_form,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsViewingAlteredForm",
        is_viewing_altered_form,
    )
}

fn register_character_create_preview_apis(
    state: &mut LuaState,
    namespace: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "SetBlurEnabled", set_blur_enabled)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetCurrentCameraZoom",
        get_current_camera_zoom,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetCameraZoomLevel",
        set_camera_zoom_level,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetModelDressState",
        set_model_dress_state,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetSelectedPreviewGearType",
        set_selected_preview_gear_type,
    )
}

/// VERIFIED for Retail 12.1.5.70688 and Forever 70707. PTR applicability is
/// INFERRED from Retail behavior; no PTR-specific result assertions are made.
fn get_starting_zone_choices(state: &mut LuaState) -> LuaResult<u32> {
    let inputs = borrow_state(state)?
        .character_create_starting_zone_choices
        .clone();
    let retail_projection = matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr);
    let normal_choice_available = inputs.normal_choice.is_some();
    let is_npe_restricted =
        retail_projection && normal_choice_available && inputs.restricted_to_npe.unwrap_or(false);

    let first_choice = if is_npe_restricted {
        starting_zone_choice_table(state, "", None, true)
    } else if let Some(normal_choice) = inputs.normal_choice.as_ref() {
        starting_zone_choice_table(
            state,
            &normal_choice.zone_name,
            normal_choice.zone_image_atlas.as_deref(),
            false,
        )
    } else {
        starting_zone_choice_table(state, "", None, false)
    };
    state.push(first_choice);

    let second_choice = if retail_projection && normal_choice_available && !is_npe_restricted {
        starting_zone_choice_table(state, "", None, true)
    } else {
        Val::Nil
    };
    state.push(second_choice);
    Ok(2)
}

fn starting_zone_choice_table(
    state: &mut LuaState,
    zone_name: &str,
    zone_image_atlas: Option<&str>,
    is_npe: bool,
) -> Val {
    let stack_top = state.top;
    let choice = create_table(state);
    state.push(choice);
    let zone_name = create_string(state, zone_name);
    table_set_static(state, choice, "zoneName", zone_name);
    let atlas = zone_image_atlas.map_or(Val::Nil, |name| create_string(state, name));
    table_set_static(state, choice, "zoneImageAtlas", atlas);
    table_set_static(state, choice, "isNPE", Val::Bool(is_npe));
    state.top = stack_top;
    choice
}

fn set_blur_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let argument = stack_val(state, 1);
    if matches!(argument, Val::Nil) {
        return Err(bad_argument(1, "SetBlurEnabled", SET_BLUR_ENABLED_USAGE));
    }

    borrow_state_mut(state)?.character_create_blur_enabled = !matches!(argument, Val::Bool(false));
    Ok(0)
}

fn get_current_camera_zoom(state: &mut LuaState) -> LuaResult<u32> {
    let zoom = borrow_state(state)?.character_create_camera_zoom;
    state.push(Val::Num(f64::from(zoom)));
    Ok(1)
}

// R83b/R83c (#305/#320): PTR shares this verified signed32/clamp and
// changed-only marker update with Retail/Forever. Its Lua installation and
// ordinary return/second-argument truthiness policy remain separately inferred.
pub(super) fn set_camera_zoom_level(state: &mut LuaState) -> LuaResult<u32> {
    let zoom = crate::c_api::helpers::read_untainted_signed32_argument(
        state,
        1,
        "SetCameraZoomLevel",
        SET_CAMERA_ZOOM_LEVEL_USAGE,
    )?;
    let keep_custom_zoom = !matches!(stack_val(state, 2), Val::Nil | Val::Bool(false));
    let clamped_zoom = zoom.clamp(0, MAX_CHARACTER_CREATE_CAMERA_ZOOM);
    let mut sim = borrow_state_mut(state)?;
    if sim.character_create_camera_zoom_is_custom && keep_custom_zoom {
        return Ok(0);
    }
    if sim.character_create_camera_zoom != clamped_zoom {
        sim.character_create_camera_zoom = clamped_zoom;
        sim.character_create_camera_zoom_is_custom = false;
    }
    Ok(0)
}

fn set_model_dress_state(state: &mut LuaState) -> LuaResult<u32> {
    let argument = stack_val(state, 1);
    if matches!(argument, Val::Nil) {
        return Err(bad_argument(
            1,
            "SetModelDressState",
            SET_MODEL_DRESS_STATE_USAGE,
        ));
    }

    // The value selects unsupported 3D model work, so only validation is observable here.
    Ok(0)
}

fn set_selected_preview_gear_type(state: &mut LuaState) -> LuaResult<u32> {
    validate_selected_preview_gear_type(state)?;
    Ok(0)
}

fn validate_selected_preview_gear_type(state: &LuaState) -> LuaResult<()> {
    let argument = stack_val(state, 1);
    if matches!(argument, Val::Nil) {
        return Err(bad_argument(
            1,
            "SetSelectedPreviewGearType",
            SET_SELECTED_PREVIEW_GEAR_TYPE_USAGE,
        ));
    }

    let selected_gear = selected_preview_gear_byte(state, argument);
    if matches!(selected_gear, NEW_CHAR_GEAR_START | NEW_CHAR_GEAR_PREVIEW) {
        return Ok(());
    }

    Err(bad_argument(
        1,
        "SetSelectedPreviewGearType",
        SET_SELECTED_PREVIEW_GEAR_TYPE_USAGE,
    ))
}

fn selected_preview_gear_byte(state: &LuaState, argument: Val) -> u8 {
    let number = match argument {
        Val::Num(number) => Some(number),
        Val::Str(reference) => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|string| crate::c_api::helpers::parse_numeric_string(string.data())),
        _ => None,
    }
    .unwrap_or(0.0);
    if number.is_finite() {
        number.trunc().rem_euclid(CHARACTER_CREATE_BYTE_MODULUS) as u8
    } else {
        NEW_CHAR_GEAR_START
    }
}

fn get_character_create_facing(state: &mut LuaState) -> LuaResult<u32> {
    let radians = borrow_state(state)?.character_create_facing_radians;
    let degrees = radians * DEGREES_PER_HALF_TURN / std::f32::consts::PI;
    state.push(Val::Num(f64::from(degrees)));
    Ok(1)
}

fn set_viewing_altered_form(state: &mut LuaState) -> LuaResult<u32> {
    let argument = stack_val(state, 1);
    if matches!(argument, Val::Nil) {
        return Err(bad_argument(
            1,
            "SetViewingAlteredForm",
            SET_VIEWING_ALTERED_FORM_USAGE,
        ));
    }

    let has_altered_model = selected_race_has_altered_model_value(state)?;
    let viewing = has_altered_model && !matches!(argument, Val::Bool(false));
    let mut sim = borrow_state_mut(state)?;
    if sim.character_create_viewing_altered_form != viewing {
        sim.character_create_viewing_altered_form = viewing;
    }
    Ok(0)
}

fn is_viewing_altered_form(state: &mut LuaState) -> LuaResult<u32> {
    let has_altered_model = selected_race_has_altered_model_value(state)?;
    let viewing = has_altered_model && borrow_state(state)?.character_create_viewing_altered_form;
    state.push(Val::Bool(viewing));
    Ok(1)
}

fn selected_race_has_altered_model(state: &mut LuaState) -> LuaResult<u32> {
    let has_altered_model = selected_race_has_altered_model_value(state)?;
    state.push(Val::Bool(has_altered_model));
    Ok(1)
}

fn selected_race_has_altered_model_value(state: &mut LuaState) -> LuaResult<bool> {
    let Some(race_id) = read_creation_race_id(state)? else {
        return Ok(false);
    };
    Ok(borrow_state(state)?
        .character_create_altered_form_races
        .contains(&race_id))
}

fn set_character_create_facing(state: &mut LuaState) -> LuaResult<u32> {
    let degrees = read_character_create_facing_degrees(state)?;
    let radians = wrap_character_create_facing(degrees);
    borrow_state_mut(state)?.character_create_facing_radians = radians;
    Ok(0)
}

fn read_character_create_facing_degrees(state: &LuaState) -> LuaResult<f32> {
    let degrees = read_character_create_facing_argument(state)?;
    if !degrees.is_finite() {
        return Err(character_create_facing_argument_error(
            SET_CHARACTER_CREATE_FACING_FINITE_ERROR,
        ));
    }
    if degrees < f64::from(f32::MIN) || degrees > f64::from(f32::MAX) {
        return Err(character_create_facing_argument_error(
            SET_CHARACTER_CREATE_FACING_RANGE_ERROR,
        ));
    }
    Ok(degrees as f32)
}

fn read_character_create_facing_argument(state: &LuaState) -> LuaResult<f64> {
    let value = stack_val(state, 1);
    if matches!(value, Val::Nil) {
        return Err(character_create_facing_argument_error(
            SET_CHARACTER_CREATE_FACING_USAGE,
        ));
    }

    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(reference) => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|string| crate::c_api::helpers::parse_numeric_string(string.data())),
        _ => None,
    };
    number.ok_or_else(|| {
        character_create_facing_argument_error(SET_CHARACTER_CREATE_FACING_RANGE_ERROR)
    })
}

fn character_create_facing_argument_error(detail: &'static str) -> rilua::LuaError {
    crate::c_api::helpers::bad_argument(1, "SetCharacterCreateFacing", detail)
}

fn wrap_character_create_facing(degrees: f32) -> f32 {
    let pi = std::f32::consts::PI;
    let full_turn = 2.0 * pi;
    let remainder = (degrees * pi / DEGREES_PER_HALF_TURN) % full_turn;
    if remainder > pi {
        remainder - full_turn
    } else if remainder < -pi {
        remainder + full_turn
    } else {
        remainder
    }
}

fn read_default_character_create_facing(state: &mut LuaState) -> LuaResult<u32> {
    let race_id = read_creation_race_id(state)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let sex_id = Some(borrow_state(state)?.character_create_selected_sex);
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    let sex_id = read_selected_character_create_id(state, "__wow_selected_sex_id");
    let facing = match (race_id, sex_id) {
        (Some(race_id), Some(sex_id)) => borrow_state(state)?
            .character_create_default_facing_by_race_sex
            .get(&(race_id, sex_id))
            .copied()
            .unwrap_or(0.0),
        _ => 0.0,
    };
    state.push(Val::Num(facing));
    Ok(1)
}

pub(super) fn read_creation_race_id(state: &mut LuaState) -> LuaResult<Option<i64>> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    return Ok(Some(borrow_state(state)?.character_create_selected_race_id));
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    Ok(read_selected_character_create_id(
        state,
        "__wow_selected_race_id",
    ))
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
fn read_selected_character_create_id(state: &mut LuaState, name: &str) -> Option<i64> {
    let Val::Num(value) = LuaApiMut::get_global_val(state, name) else {
        return None;
    };
    if value.is_finite() && value.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&value) {
        Some(value as i64)
    } else {
        None
    }
}

pub(crate) fn set_in_character_create(state: &mut LuaState) -> LuaResult<u32> {
    let value = unwrap_secret(state, stack_val(state, 1))?;
    if matches!(value, Val::Nil) {
        return Err(rilua::runtime_error(SET_IN_CHARACTER_CREATE_USAGE));
    }

    let entering = !matches!(value, Val::Bool(false));
    let mut sim = borrow_state_mut(state)?;
    if entering && !sim.in_character_create && ACTIVE.shares_retail_12_api() {
        sim.character_create_viewing_altered_form = false;
    }
    sim.in_character_create = entering;
    Ok(0)
}
