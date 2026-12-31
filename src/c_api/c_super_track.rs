//! Supplied SuperTrack targets. Priority order is inferred pending R88dw evidence.

/// INFERRED, R88ff (native evidence pending): supplied engine navigation data.
#[derive(Debug, Clone, Copy)]
pub struct NavigationTarget {
    /// INFERRED, R88ff (native evidence pending): value reported by the target.
    pub state: i32,
    /// INFERRED, R88ff (native evidence pending): scenario distance in yards.
    pub distance: f64,
    /// VERIFIED (Retail 12.1.5.70688; R88ff): the query publishes this stored Boolean.
    pub clamped: bool,
    /// INFERRED, R88ff (native evidence pending): supplied screen coordinates.
    pub screen_x: f64,
    pub screen_y: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SuperTrackState {
    /// INFERRED (simulator mapping): absent item text means no return values.
    pub item_name: Option<(String, String)>,
    /// Optional public projection of the saved quest ID; its tracking flag is separate.
    pub quest_id: Option<i32>,
    pub quest_tracking: bool,
    /// Selection presence is separate from saved type/ID values and the tracking flag.
    pub content: Option<(i32, i32)>,
    /// Saved values remain unchanged when the content selection clears.
    pub content_saved: (i32, i32),
    pub content_tracking: bool,
    /// Selection presence is separate from saved type/ID values and the tracking flag.
    pub map_pin: Option<(i32, i32)>,
    /// Saved values remain unchanged when the map-pin selection clears.
    pub map_pin_saved: (i32, i32),
    pub map_pin_tracking: bool,
    pub vignette: Option<String>,
    /// Retail vignette tracking is independent from the stored GUID.
    pub vignette_tracking: bool,
    /// User-waypoint tracking flag; the two native getterless flags stay unmodeled.
    pub user_waypoint: bool,
    /// INFERRED simulator default false; VERIFIED preserved when waypoint tracking starts.
    pub corpse: bool,
    /// Supplied navigation data is usable only while some target is super-tracked.
    pub navigation_target: Option<NavigationTarget>,
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    pub(crate) map_waypoints:
        std::collections::HashMap<i32, super::c_navigation::map_waypoint::MapWaypoint>,
}

use super::helpers::{
    bad_argument, ensure_namespace, parse_numeric_string, validate_supplied_relation_id,
};
use super::number_argument::{NumberKind, checked_number};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_bridge::FromStack;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const METHODS: &[(&str, RustFn)] = &[
    ("GetSuperTrackedItemName", item_name),
    ("GetSuperTrackedQuestID", quest_id),
    ("GetSuperTrackedContent", content),
    ("GetSuperTrackedMapPin", map_pin),
    ("GetSuperTrackedVignette", vignette),
    ("IsSuperTrackingAnything", anything),
    ("IsSuperTrackingQuest", is_quest),
    ("IsSuperTrackingContent", is_content),
    ("IsSuperTrackingMapPin", is_map_pin),
    ("IsSuperTrackingCorpse", corpse),
    ("SetSuperTrackedQuestID", set_quest),
    ("SetSuperTrackedContent", set_content),
    ("ClearSuperTrackedContent", clear_content),
    ("ClearSuperTrackedMapPin", clear_map_pin),
    ("ClearAllSuperTracked", clear_all),
    ("SetSuperTrackedUserWaypoint", set_user_waypoint),
    ("IsSuperTrackingUserWaypoint", is_user_waypoint),
];

const MAP_PIN_USAGE: &str = "Usage: C_SuperTrack.SetSuperTrackedMapPin(type, typeID)";
const VIGNETTE_USAGE: &str = "Usage: C_SuperTrack.SetSuperTrackedVignette(vignetteGUID)";
const QUEST_USAGE: &str = "Usage: C_SuperTrack.SetSuperTrackedQuestID(questID)";

const USER_WAYPOINT_SET_FUNCTION: &str = "C_SuperTrack.SetSuperTrackedUserWaypoint";
const USER_WAYPOINT_SET_USAGE: &str =
    "Usage: C_SuperTrack.SetSuperTrackedUserWaypoint(superTracked)";

/// `WorldQuestDataProvider.lua` of Mists, Era and Anniversary, which have no `C_SuperTrack`.
#[cfg(classic_client_api)]
pub(super) fn register_classic_globals(state: &mut LuaState) -> LuaResult<()> {
    let global = state.global;
    table_set_rust_fn_static(state, global, "GetSuperTrackedQuestID", quest_id)?;
    table_set_rust_fn_static(state, global, "SetSuperTrackedQuestID", set_quest)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_SuperTrack")?;
    for &(name, function) in METHODS {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(state, namespace, "SetSuperTrackedMapPin", set_map_pin)?;
        table_set_rust_fn_static(state, namespace, "SetSuperTrackedVignette", set_vignette)?;
    }
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetHighestPrioritySuperTrackingType",
            highest_priority_type,
        )?;
    }
    Ok(())
}

fn supplied_id(state: &LuaState, index: i32) -> LuaResult<i32> {
    validate_supplied_relation_id(stack_val(state, index), "SuperTrack ID must be a number")?
        .ok_or_else(|| rilua::runtime_error("SuperTrack ID must be a finite i32 integer"))
}

// Enum.SuperTrackingType values follow the zero-based order in addon_system.rs.
const SUPER_TRACKING_TYPE_QUEST: i32 = 0;
const SUPER_TRACKING_TYPE_USER_WAYPOINT: i32 = 1;
const SUPER_TRACKING_TYPE_CORPSE: i32 = 2;
const SUPER_TRACKING_TYPE_CONTENT: i32 = 4;
const SUPER_TRACKING_TYPE_MAP_PIN: i32 = 6;
const SUPER_TRACKING_TYPE_VIGNETTE: i32 = 7;

/// Return the first active modeled target in the inferred R88dw priority order.
fn highest_priority_type(state: &mut LuaState) -> LuaResult<u32> {
    let tracked = borrow_state(state)?.super_track.clone();
    let priorities = [
        (tracked.quest_tracking, SUPER_TRACKING_TYPE_QUEST),
        (tracked.content_tracking, SUPER_TRACKING_TYPE_CONTENT),
        (tracked.map_pin_tracking, SUPER_TRACKING_TYPE_MAP_PIN),
        (
            if ACTIVE.uses_retail_model() {
                tracked.vignette_tracking
            } else {
                tracked.vignette.is_some()
            },
            SUPER_TRACKING_TYPE_VIGNETTE,
        ),
        (tracked.user_waypoint, SUPER_TRACKING_TYPE_USER_WAYPOINT),
        (tracked.corpse, SUPER_TRACKING_TYPE_CORPSE),
    ];
    let result = priorities
        .into_iter()
        .find_map(|(active, kind)| active.then_some(kind))
        .map_or(Val::Nil, |kind| Val::Num(f64::from(kind)));
    state.push(result);
    Ok(1)
}

fn item_name(state: &mut LuaState) -> LuaResult<u32> {
    let Some((name, description)) = borrow_state(state)?.super_track.item_name.clone() else {
        return Ok(0);
    };
    let name = create_string(state, &name);
    let description = create_string(state, &description);
    state.push(name);
    state.push(description);
    Ok(2)
}

pub(super) fn quest_id(state: &mut LuaState) -> LuaResult<u32> {
    let quest = borrow_state(state)?.super_track.quest_id;
    // Documented-optional representation, not established native sentinel parity.
    state.push(quest.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn push_pair(state: &mut LuaState, pair: Option<(i32, i32)>) -> LuaResult<u32> {
    let Some((kind, id)) = pair else { return Ok(0) };
    state.push(Val::Num(f64::from(kind)));
    state.push(Val::Num(f64::from(id)));
    Ok(2)
}

fn content(state: &mut LuaState) -> LuaResult<u32> {
    let pair = {
        let sim = borrow_state(state)?;
        let tracked = &sim.super_track;
        if tracked.content_tracking {
            tracked.content
        } else {
            None
        }
    };
    push_pair(state, pair)
}

fn map_pin(state: &mut LuaState) -> LuaResult<u32> {
    let pair = {
        let sim = borrow_state(state)?;
        let tracked = &sim.super_track;
        if tracked.map_pin_tracking {
            tracked.map_pin
        } else {
            None
        }
    };
    push_pair(state, pair)
}

fn vignette(state: &mut LuaState) -> LuaResult<u32> {
    let guid = borrow_state(state)?
        .super_track
        .vignette
        .as_ref()
        .filter(|guid| !ACTIVE.uses_retail_model() || !guid.is_empty())
        .cloned();
    let value = guid.map_or(Val::Nil, |guid| create_string(state, &guid));
    state.push(value);
    Ok(1)
}

fn is_quest(state: &mut LuaState) -> LuaResult<u32> {
    let is_tracking = borrow_state(state)?.super_track.quest_tracking;
    state.push(Val::Bool(is_tracking));
    Ok(1)
}

fn is_content(state: &mut LuaState) -> LuaResult<u32> {
    let is_tracking = borrow_state(state)?.super_track.content_tracking;
    state.push(Val::Bool(is_tracking));
    Ok(1)
}

fn is_map_pin(state: &mut LuaState) -> LuaResult<u32> {
    let is_tracking = borrow_state(state)?.super_track.map_pin_tracking;
    state.push(Val::Bool(is_tracking));
    Ok(1)
}

fn corpse(state: &mut LuaState) -> LuaResult<u32> {
    let is_tracking = borrow_state(state)?.super_track.corpse;
    state.push(Val::Bool(is_tracking));
    Ok(1)
}

/// Aggregate the six modeled flags. The two native getterless flags remain unmodeled
/// (R88j.5); agreement with selections from a consistent start is INFERRED (R88j.6).
fn anything(state: &mut LuaState) -> LuaResult<u32> {
    let active = {
        let sim = borrow_state(state)?;
        let tracked = &sim.super_track;
        [
            tracked.quest_tracking,
            tracked.content_tracking,
            tracked.map_pin_tracking,
            if ACTIVE.uses_retail_model() {
                tracked.vignette_tracking
            } else {
                tracked.vignette.is_some()
            },
            tracked.user_waypoint,
            tracked.corpse,
        ]
        .into_iter()
        .any(|active| active)
    };
    state.push(Val::Bool(active));
    Ok(1)
}

/// Pre-existing simulator dispatch of SUPER_TRACKING_CHANGED; the native named-event
/// effect is UNKNOWN (R88j.5).
fn publish_change(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "SUPER_TRACKING_CHANGED", &[])?;
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    super::c_navigation::update_navigation_frame(state)?;
    Ok(0)
}

fn set_quest(state: &mut LuaState) -> LuaResult<u32> {
    // R88j.8 verifies parsing and the changed-result path, but not sufficient
    // conditions across all validator routes. Keep existing ID acceptance.
    let id = if ACTIVE.uses_retail_model() {
        read_required_id(state, 1, QUEST_USAGE)?
    } else {
        supplied_id(state, 1)?
    };
    super_track_quest(state, id)
}

/// `C_QuestSession.SetQuestIsSuperTracked(questID, superTrack)`. INFERRED: the super-tracked
/// quest of `SetSuperTrackedQuestID`; false clears only this quest.
#[cfg(not(feature = "client-wrath"))]
pub(super) fn set_quest_is_super_tracked(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    if bool::from_stack(state, 2)? {
        return super_track_quest(state, quest_id);
    }
    let is_tracked = borrow_state(state)?.super_track.quest_id == Some(quest_id);
    if is_tracked {
        super_track_quest(state, 0)
    } else {
        Ok(0)
    }
}

fn super_track_quest(state: &mut LuaState, id: i32) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        let tracked = &mut sim.super_track;
        let saved_id = tracked.quest_id.unwrap_or(0);
        // Equal results skip the Retail update, including its change helper.
        if saved_id == id && ACTIVE.uses_retail_model() {
            return Ok(0);
        }
        if saved_id != id {
            tracked.quest_id = (id != 0).then_some(id);
            if id == 0 {
                tracked.quest_tracking = false;
            } else {
                tracked.quest_tracking = true;
                tracked.content_tracking = false;
                tracked.map_pin_tracking = false;
                tracked.content = None;
                tracked.map_pin = None;
                tracked.vignette = None;
                tracked.vignette_tracking = false;
            }
        }
    }
    // Existing simulator policy for the quest consumer; native event UNKNOWN.
    publish_change(state)
}

fn set_map_pin(state: &mut LuaState) -> LuaResult<u32> {
    let kind = read_map_pin_kind(state)?;
    let id = read_required_id(state, 2, MAP_PIN_USAGE)?;
    let selection = (kind, id);
    let mut sim = borrow_state_mut(state)?;
    if sim.super_track.map_pin == Some(selection) || !map_pin_has_supplied_row(&sim, kind, id) {
        return Ok(0);
    }
    let tracked = &mut sim.super_track;
    tracked.map_pin = Some(selection);
    tracked.map_pin_saved = selection;
    tracked.map_pin_tracking = true;
    tracked.quest_id = None;
    tracked.quest_tracking = false;
    tracked.content = None;
    tracked.content_tracking = false;
    tracked.vignette = None;
    tracked.vignette_tracking = false;
    drop(sim);
    if ACTIVE == ClientProfile::WowForever {
        return publish_change(state);
    }
    finish_setter_without_native_bridge()
}

fn map_pin_has_supplied_row(sim: &crate::lua_api::SimState, kind: i32, id: i32) -> bool {
    if id <= 0 {
        // Kind 1 requires a positive ID; table sentinel metadata is UNKNOWN.
        return false;
    }
    match kind {
        // INFERRED: original Retail POIButton uses selector 0 with IDs supplied
        // by the existing AreaPOI source. This does not identify a native DB2.
        0 => sim
            .area_pois
            .get(&id)
            .is_some_and(|row| row.area_poi_id == id),
        // INFERRED: this input contains copies of already resolved quest
        // records. Absence/pending stays neutral: no native request is simulated.
        1 => sim
            .quest_log_entries
            .quest_special_item_inputs
            .cached_quest_records
            .contains_key(&id),
        // UNKNOWN: no identified table inputs for these native validators.
        _ => false,
    }
}

fn set_vignette(state: &mut LuaState) -> LuaResult<u32> {
    let value = read_argument(state, 1, VIGNETTE_USAGE)?;
    let text = match value {
        Val::Num(number) => number.to_string(),
        Val::Str(_) => match val_to_string(state, value) {
            Some(text) => text,
            None => return Ok(0), // Unmodeled GUID input, not a known empty GUID.
        },
        _ => return Err(setter_argument_error(state, 1, VIGNETTE_USAGE)),
    };
    if ACTIVE == ClientProfile::WowForever {
        return set_forever_vignette(state, text);
    }
    clear_retail_vignette(state, text)
}

fn clear_retail_vignette(state: &mut LuaState, text: String) -> LuaResult<u32> {
    // Only the unambiguous empty representation is known here. Full GUID
    // grammar/opaque aliases and the nonzero object and record route are UNKNOWN.
    if !text.is_empty() {
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    let tracked = &mut sim.super_track;
    if tracked.vignette.as_deref().unwrap_or_default().is_empty() {
        return Ok(0);
    }
    tracked.vignette = Some(text);
    tracked.vignette_tracking = false;
    finish_setter_without_native_bridge()
}

// INFERRED for Camelot: selection requires a current supplied vignette record.
fn set_forever_vignette(state: &mut LuaState, guid: String) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if !guid.is_empty() && !sim.vignettes.contains(&guid) {
        return Ok(0);
    }
    let tracked = &mut sim.super_track;
    if guid.is_empty() {
        tracked.vignette = None;
        tracked.vignette_tracking = false;
    } else {
        tracked.vignette = Some(guid);
        tracked.vignette_tracking = true;
        tracked.quest_id = None;
        tracked.quest_tracking = false;
        tracked.content = None;
        tracked.content_tracking = false;
        tracked.map_pin = None;
        tracked.map_pin_tracking = false;
    }
    drop(sim);
    publish_change(state)
}

// R88j.8 calls a tracking-change helper after a committed change. Its native
// event/publication effects are UNKNOWN, so no guessed event is fired.
fn finish_setter_without_native_bridge() -> LuaResult<u32> {
    Ok(0)
}

fn read_argument(state: &LuaState, index: usize, usage: &str) -> LuaResult<Val> {
    let value = stack_val(state, index as i32);
    // AllowedWhenUntainted is the access mode available in the simulator.
    let value = rilua::table_security::unwrap_secret(state, value).map_err(|_| {
        setter_argument_error(
            state,
            index,
            &format!("{usage}. Secret values are only allowed during untainted execution for this argument."),
        )
    })?;
    if value.is_nil() {
        Err(setter_argument_error(state, index, usage))
    } else {
        Ok(value)
    }
}

fn setter_argument_error(state: &LuaState, index: usize, detail: &str) -> rilua::LuaError {
    if rilua::vm::debug_info::getfuncname(state, state.ci, &state.gc.string_arena).is_none() {
        return rilua::runtime_error(format!("bad argument #{index} ({detail})"));
    }
    rilua::stdlib::arg_error(state, index, detail)
}

fn numeric_argument(state: &LuaState, value: Val) -> Option<f64> {
    match value {
        Val::Num(number) => Some(number),
        Val::Str(handle) => {
            let text = state.gc.string_arena.get(handle)?;
            parse_numeric_string(text.data())
        }
        _ => None,
    }
}

fn signed_range_contains(number: f64) -> bool {
    (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&number)
}

fn read_required_id(state: &LuaState, index: usize, usage: &str) -> LuaResult<i32> {
    let value = read_argument(state, index, usage)?;
    checked_number(state, value, NumberKind::Int32, usage)
        .map(|number| number.trunc() as i32)
        .map_err(|reason| setter_argument_error(state, index, &reason))
}

fn read_map_pin_kind(state: &LuaState) -> LuaResult<i32> {
    let value = read_argument(state, 1, MAP_PIN_USAGE)?;
    let number = numeric_argument(state, value).unwrap_or(0.0);
    if !signed_range_contains(number) {
        return Err(rilua::runtime_error(format!(
            "integer overflow attempting to store {number:.6}"
        )));
    }
    let kind = number.trunc() as i32;
    if !(0..=4).contains(&kind) {
        return Err(setter_argument_error(state, 1, MAP_PIN_USAGE));
    }
    Ok(kind)
}

fn set_content(state: &mut LuaState) -> LuaResult<u32> {
    let pair = (supplied_id(state, 1)?, supplied_id(state, 2)?);
    {
        let mut sim = borrow_state_mut(state)?;
        let tracked = &mut sim.super_track;
        tracked.content = Some(pair);
        tracked.content_saved = pair;
        tracked.content_tracking = true;
        tracked.quest_id = None;
        tracked.quest_tracking = false;
        tracked.map_pin_tracking = false;
        tracked.map_pin = None;
        tracked.vignette = None;
        tracked.vignette_tracking = false;
    }
    publish_change(state)
}

fn clear_content(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.super_track.content_tracking = false;
        sim.super_track.content = None;
    }
    publish_change(state)
}

fn clear_map_pin(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if sim.super_track.map_pin_tracking {
            sim.super_track.map_pin_tracking = false;
            sim.super_track.map_pin = None;
        }
    }
    publish_change(state)
}

fn clear_all(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        let content_saved = sim.super_track.content_saved;
        let map_pin_saved = sim.super_track.map_pin_saved;
        sim.super_track = SuperTrackState {
            content_saved,
            map_pin_saved,
            ..SuperTrackState::default()
        };
    }
    publish_change(state)
}

fn set_user_waypoint(state: &mut LuaState) -> LuaResult<u32> {
    let requested = read_user_waypoint_flag(state)?;
    let mut sim = borrow_state_mut(state)?;
    if sim.super_track.user_waypoint == requested {
        // UNKNOWN (R88i.3): the implementation uses the neutral zero-value seam.
        return Ok(0);
    }

    let waypoint_is_valid = sim
        .user_waypoint
        .is_some_and(|waypoint| waypoint.is_valid());
    let should_track = requested && waypoint_is_valid;
    if should_track {
        // VERIFIED: clear the named flags and selections; corpse tracking is preserved.
        // The additional getterless native flag remains unmodeled.
        sim.super_track.quest_id = None;
        sim.super_track.quest_tracking = false;
        sim.super_track.content_tracking = false;
        sim.super_track.map_pin_tracking = false;
        sim.super_track.content = None;
        sim.super_track.map_pin = None;
        sim.super_track.vignette = None;
        sim.super_track.vignette_tracking = false;
    }
    sim.super_track.user_waypoint = should_track;
    // UNKNOWN (R88i.3): event dispatch is not proved; do not fire SUPER_TRACKING_CHANGED.
    Ok(0)
}

fn is_user_waypoint(state: &mut LuaState) -> LuaResult<u32> {
    let is_tracking = borrow_state(state)?.super_track.user_waypoint;
    state.push(Val::Bool(is_tracking));
    // UNKNOWN (R88i.3): the implementation uses one boolean as the neutral return seam.
    Ok(1)
}

fn read_user_waypoint_flag(state: &LuaState) -> LuaResult<bool> {
    let value = stack_val(state, 1);
    if rilua::table_security::is_secret_value(state, value)
        && !rilua::table_security::can_access_secrets(state)
    {
        return Err(user_waypoint_secret_argument_error());
    }
    let value = rilua::table_security::unwrap_secret(state, value)
        .map_err(|_| user_waypoint_secret_argument_error())?;
    if matches!(value, Val::Nil) {
        return Err(bad_argument(
            1,
            USER_WAYPOINT_SET_FUNCTION,
            USER_WAYPOINT_SET_USAGE,
        ));
    }
    Ok(!matches!(value, Val::Bool(false)))
}

fn user_waypoint_secret_argument_error() -> rilua::LuaError {
    bad_argument(
        1,
        USER_WAYPOINT_SET_FUNCTION,
        &format!(
            "{USER_WAYPOINT_SET_USAGE}. Secret values are only allowed during untainted execution for this argument."
        ),
    )
}
