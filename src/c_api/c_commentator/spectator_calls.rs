//! Commentator calls that have no result outside a spectated match, and the empty local match.
//! VERIFIED (clean-room answer 511): without the player permission or the spectator context they
//! give no Lua values, not nil or false, and do and send nothing. The simulator has no spectated
//! match data and no 3D camera, so this is also their result with the supplied spectating flag
//! (INFERRED). `checked` reads the documented arguments, so a wrong one still raises.
use crate::c_api::helpers::{checked, push_false, push_nil, register_methods};
use crate::lua_api::methods::{borrow_state, call_function_state};
#[cfg(modern_retail_api)]
use crate::lua_api::methods::{create_table, table_set_static};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};

/// `Enum.TrackedSpellsResult.PlayerNotFound`
const PLAYER_NOT_FOUND: f64 = 1.0;

/// The team index and the index in the team.
type Player = (f64, f64);

/// A list argument; its entries are not read.
struct LuaTable;

impl FromStack for LuaTable {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        match Val::from_stack(state, index)? {
            Val::Table(_) => Ok(Self),
            other => Err(runtime_error(format!(
                "bad argument #{index} (table expected, got {})",
                other.type_name()
            ))),
        }
    }
}

const REJECTED_ACTIONS: &[(&str, RustFn)] = &[
    ("ClearCameraTarget", checked::<()>),
    ("ClearFollowTarget", checked::<()>),
    ("ClearLookAtTarget", checked::<Option<f64>>),
    ("EnterInstance", checked::<()>),
    ("ExitInstance", checked::<()>),
    ("FollowPlayer", checked::<(f64, f64, Option<bool>)>),
    ("FollowUnit", checked::<String>),
    ("ForceFollowTransition", checked::<()>),
    ("LookAtPlayer", checked::<(f64, f64, Option<f64>)>),
    ("RequestPlayerCooldownInfo", checked::<Player>),
    ("ResetTrackedAuras", checked::<()>),
    ("SetAdditionalCameraWeight", checked::<(f64, f64, f64)>),
    ("SetAdditionalCameraWeightByToken", checked::<(String, f64)>),
    ("SetMapAndInstanceIndex", checked::<(f64, f64)>),
    ("SetTargetHeightOffset", checked::<f64>),
    ("SnapCameraLookAtPoint", checked::<()>),
    ("UpdatePlayerInfo", checked::<()>),
];

/// Requests to the server without a local result, camera moves, and tracking lists that only the
/// rejected reads would use.
const CALLS_WITHOUT_LOCAL_RESULT: &[(&str, RustFn)] = &[
    ("SetCheatsEnabled", checked::<bool>),
    ("ToggleCheats", checked::<()>),
    ("UpdateMapInfo", checked::<Option<String>>),
    ("StartWargame", start_wargame),
    ("SetCamera", set_camera),
    ("SetCameraPosition", checked::<(f64, f64, f64, bool)>),
    ("SetMoveSpeed", checked::<f64>),
    ("ResetFoVTarget", checked::<()>),
    ("ZoomIn", checked::<()>),
    ("ZoomOut", checked::<()>),
    ("AddTrackedDefensiveAuras", checked::<LuaTable>),
    ("AddTrackedOffensiveAuras", checked::<LuaTable>),
    ("SetBlocklistedAuras", checked::<LuaTable>),
    ("SetBlocklistedCooldowns", checked::<(f64, LuaTable)>),
    ("SetRequestedDebuffCooldowns", checked::<(f64, LuaTable)>),
    ("SetRequestedDefensiveCooldowns", checked::<(f64, LuaTable)>),
    ("SetRequestedOffensiveCooldowns", checked::<(f64, LuaTable)>),
];

const REJECTED_READS: &[(&str, RustFn)] = &[
    ("FindSpectatedUnit", checked::<String>),
    ("GetAdditionalCameraWeight", checked::<()>),
    ("GetAdditionalCameraWeightByToken", checked::<String>),
    ("GetCamera", checked::<()>),
    ("GetCameraPosition", checked::<()>),
    ("GetCombatEventInfo", checked::<()>),
    ("GetIndirectSpellID", checked::<f64>),
    ("GetInstanceInfo", checked::<(f64, f64)>),
    ("GetMapInfo", checked::<f64>),
    ("GetPlayerAuraInfo", checked::<(f64, f64, f64)>),
    ("GetPlayerAuraInfoByUnit", checked::<(String, f64)>),
    ("GetPlayerCooldownInfo", checked::<(f64, f64, f64)>),
    ("GetPlayerCooldownInfoByUnit", checked::<(String, f64)>),
    ("GetPlayerCrowdControlInfo", checked::<Player>),
    ("GetPlayerFlagInfo", checked::<Player>),
    ("GetPlayerFlagInfoByUnit", checked::<String>),
    ("GetPlayerSpellCharges", checked::<(f64, f64, f64)>),
    ("GetPlayerSpellChargesByUnit", checked::<(String, f64)>),
    ("GetStartLocation", checked::<f64>),
    ("GetTrackedSpellID", checked::<f64>),
    ("GetUnitData", checked::<String>),
    ("GetWargameInfo", checked::<f64>),
    ("HasTrackedAuras", checked::<String>),
    ("IsTrackedDefensiveAura", checked::<f64>),
    ("IsTrackedOffensiveAura", checked::<f64>),
    ("IsTrackedSpell", checked::<(f64, f64, f64, f64)>),
    ("IsTrackedSpellByUnit", checked::<(String, f64, f64)>),
];

/// The local reads, which have no gate, with no match record.
const EMPTY_MATCH_READS: &[(&str, RustFn)] = &[
    ("CanUseCommentatorCheats", push_false::<()>),
    ("GetCurrentMapID", push_nil::<()>),
    ("GetMatchDuration", match_duration),
    ("GetNumPlayers", num_players),
    ("GetPlayerData", push_nil::<Player>),
    ("GetTeamColor", team_color),
    ("GetTimeLeftInMatch", push_nil::<()>),
    ("GetTrackedSpells", player_not_found::<(f64, f64, f64)>),
    ("GetTrackedSpellsByUnit", player_not_found::<(String, f64)>),
];

/// The calls that the captures of the classic clients do not have.
#[cfg(modern_retail_api)]
const MODERN_CALLS: &[(&str, RustFn)] = &[
    ("ZoomIn_Position", checked::<Option<f64>>),
    ("ZoomOut_Position", checked::<Option<f64>>),
    ("SetBlocklistedItemCooldowns", checked::<LuaTable>),
    ("SetRequestedItemCooldowns", checked::<LuaTable>),
    ("GetPlayerItemCooldownInfo", checked::<(f64, f64, f64)>),
    ("GetPlayerItemCooldownInfoByUnit", checked::<(String, f64)>),
    ("GetCommentatorMatchDataState", match_data_state),
    ("SpellUsesItemCharges", push_false::<f64>),
];

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    for calls in [
        REJECTED_ACTIONS,
        CALLS_WITHOUT_LOCAL_RESULT,
        REJECTED_READS,
        EMPTY_MATCH_READS,
        #[cfg(modern_retail_api)]
        MODERN_CALLS,
    ] {
        register_methods(state, "C_Commentator", calls)?;
    }
    Ok(())
}

fn start_wargame(state: &mut LuaState) -> LuaResult<u32> {
    <(f64, f64, bool, String)>::from_stack(state, 1)?;
    String::from_stack(state, 5)?;
    Ok(0)
}

fn set_camera(state: &mut LuaState) -> LuaResult<u32> {
    for index in 1..=7 {
        f64::from_stack(state, index)?;
    }
    Ok(0)
}

fn match_duration(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

/// The stock loops of a spectated match need a number.
fn num_players(state: &mut LuaState) -> LuaResult<u32> {
    f64::from_stack(state, 1)?;
    if !borrow_state(state)?.spectating {
        return Ok(0);
    }
    state.push(Val::Num(0.0));
    Ok(1)
}

/// INFERRED: a missing team has the zero color, as `GetTeamColorByUnit` on Forever.
fn team_color(state: &mut LuaState) -> LuaResult<u32> {
    f64::from_stack(state, 1)?;
    let factory = crate::c_api::global_val(state, "CreateColor");
    let color = call_function_state(state, factory, &[Val::Num(0.0); 4])?;
    state.push(color);
    Ok(1)
}

fn player_not_found<A: FromStack>(state: &mut LuaState) -> LuaResult<u32> {
    A::from_stack(state, 1)?;
    state.push(Val::Nil);
    // The documentation of the classic clients has only the list, not the result.
    if cfg!(modern_retail_api) {
        state.push(Val::Num(PLAYER_NOT_FOUND));
        return Ok(2);
    }
    Ok(1)
}

#[cfg(modern_retail_api)]
fn match_data_state(state: &mut LuaState) -> LuaResult<u32> {
    let result = create_table(state);
    state.push(result);
    for flag in [
        "receivedPlayerInfo",
        "setInstancePlayers",
        "requestedCooldownInfo",
    ] {
        table_set_static(state, result, flag, Val::Bool(false));
    }
    let requests = create_table(state);
    table_set_static(state, result, "requestedPlayerCooldowns", requests);
    Ok(1)
}
