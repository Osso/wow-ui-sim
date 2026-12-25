//! `GetExpansionDisplayInfo`: the client's own display records, from its DB2
//! export (`tools/gen_expansion_display.py`,
//! `docs/specs/expansion-display-catalog.md`). Wrath has no export.

use crate::c_api::helpers::allocate_lua_value_from_json;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

/// The client's own records.
#[cfg(feature = "client-retail")]
const CLIENT_RECORDS: &str =
    include_str!("../../../../data/db2/retail-12.1.5.70783/expansion-display-records.json");
#[cfg(feature = "client-ptr")]
const CLIENT_RECORDS: &str =
    include_str!("../../../../data/db2/ptr-12.1.7.70493/expansion-display-records.json");
#[cfg(feature = "client-wowforever")]
const CLIENT_RECORDS: &str =
    include_str!("../../../../data/db2/wowforever-1.60.1.70707/expansion-display-records.json");
#[cfg(feature = "client-mists")]
const CLIENT_RECORDS: &str =
    include_str!("../../../../data/db2/mists-5.5.4.70268/expansion-display-records.json");
// INFERRED: Anniversary uses the Era pin, as the rest of the simulator does.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
const CLIENT_RECORDS: &str =
    include_str!("../../../../data/db2/era-1.15.9.70003/expansion-display-records.json");

/// VERIFIED (clean-room request 141, Forever): the omitted release type is 1.
const DEFAULT_RELEASE_TYPE: u32 = 1;

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ExpansionDisplayRecord {
    expansion_level: u32,
    #[serde(default = "default_release_type")]
    release_type: u32,
    info: ExpansionDisplayInfo,
}

fn default_release_type() -> u32 {
    DEFAULT_RELEASE_TYPE
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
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

#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExpansionDisplayFeature {
    icon: u32,
    text: String,
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetExpansionDisplayInfo", query_expansion_display_info)
}

fn query_expansion_display_info(state: &mut LuaState) -> LuaResult<u32> {
    let level = u32::from_stack(state, 1)?;
    let release = match crate::lua_bridge::stack_val(state, 2) {
        Val::Nil => DEFAULT_RELEASE_TYPE,
        _ => u32::from_stack(state, 2)?,
    };
    let record = lookup(state, level, release)?;
    let value = allocate_lua_value_from_json(state, &record);
    state.push(value);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn lookup(state: &LuaState, level: u32, release: u32) -> LuaResult<serde_json::Value> {
    let sim = crate::lua_api::methods::borrow_state(state)?;
    let supplied = sim.global_observations.expansion_display_records();
    select_record(supplied, level, release)
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
fn lookup(_state: &LuaState, level: u32, release: u32) -> LuaResult<serde_json::Value> {
    select_record(None, level, release)
}

/// A supplied catalog replaces the client's records.
fn select_record(
    supplied: Option<&[ExpansionDisplayRecord]>,
    level: u32,
    release: u32,
) -> LuaResult<serde_json::Value> {
    match supplied {
        Some(records) => find_record(records, level, release),
        None => find_record(&parse_client_records()?, level, release),
    }
}

fn parse_client_records() -> LuaResult<Vec<ExpansionDisplayRecord>> {
    serde_json::from_str(CLIENT_RECORDS).map_err(display_error)
}

fn find_record(
    records: &[ExpansionDisplayRecord],
    level: u32,
    release: u32,
) -> LuaResult<serde_json::Value> {
    records
        .iter()
        .find(|record| record.expansion_level == level && record.release_type == release)
        .map_or(Ok(serde_json::Value::Null), |record| {
            serde_json::to_value(&record.info).map_err(display_error)
        })
}

fn display_error(error: serde_json::Error) -> rilua::LuaError {
    runtime_error(format!("expansion display: {error}"))
}
