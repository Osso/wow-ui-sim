//! VERIFIED R88h190: native row and out-of-range return shapes.
//! INFERRED: local monument catalog, saved selection and live preview.
//! Retail Blizzard_GarrisonUI/Mainline/Blizzard_GarrisonMonumentUI.lua:8–108.

use crate::c_api::c_player_interaction_manager::clear_interaction_type;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `Enum.PlayerInteractionType.Trophy`.
const MONUMENT_INTERACTION: i32 = 36;

// Blizzard_FrameXMLBase/Constants.lua:559.
pub const MATCH_CONDITION_SUCCESS: i32 = 57;

#[derive(Debug, Clone, Default)]
pub struct MonumentState {
    /// One-based API indices address this zero-based catalog.
    pub trophies: Vec<MonumentTrophy>,
    pub saved_id: Option<u32>,
    pub preview_id: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct MonumentTrophy {
    pub id: u32,
    pub name: Option<String>,
    pub lock_code: i32,
    pub lock_reason: u32,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    let ns = super::ensure_namespace(state, "C_Trophy")?;
    for (name, function) in [
        ("MonumentLoadList", load_list as rilua::RustFn),
        ("MonumentLoadSelectedTrophyID", load_selected),
        ("MonumentGetCount", count),
        ("MonumentGetSelectedTrophyID", selected),
        ("MonumentGetTrophyInfoByIndex", info_by_index),
        ("MonumentChangeAppearanceToTrophyID", change_preview),
        ("MonumentSaveSelection", save_selection),
        ("MonumentRevertAppearanceToSaved", revert_preview),
        ("MonumentCloseMonumentUI", close_window),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

/// VERIFIED (answer 543): the window closes as the other interactions do.
fn close_window(state: &mut LuaState) -> LuaResult<u32> {
    clear_interaction_type(state, MONUMENT_INTERACTION)?;
    Ok(0)
}

fn load_list(state: &mut LuaState) -> LuaResult<u32> {
    fire_named_event_state(state, "GARRISON_MONUMENT_LIST_LOADED", &[]);
    Ok(0)
}

fn load_selected(state: &mut LuaState) -> LuaResult<u32> {
    fire_named_event_state(state, "GARRISON_MONUMENT_SELECTED_TROPHY_ID_LOADED", &[]);
    Ok(0)
}

fn count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.monument.trophies.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn selected(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.monument.saved_id;
    state.push(selected.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn info_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let row = {
        let sim = borrow_state(state)?;
        index
            .checked_sub(1)
            .and_then(|i| usize::try_from(i).ok())
            .and_then(|i| sim.monument.trophies.get(i))
            .cloned()
    };
    let Some(row) = row else {
        state.push(Val::Num(0.0));
        state.push(Val::Num(f64::from(MATCH_CONDITION_SUCCESS)));
        return Ok(2);
    };
    state.push(Val::Num(f64::from(row.id)));
    state.push(Val::Num(f64::from(row.lock_code)));
    state.push(Val::Num(f64::from(row.lock_reason)));
    let name = row
        .name
        .as_deref()
        .map_or(Val::Nil, |name| create_string(state, name));
    state.push(name);
    Ok(4)
}

fn change_preview(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if id == 0 || sim.monument.trophies.iter().any(|row| row.id == id) {
        sim.monument.preview_id = Some(id);
    }
    Ok(0)
}

fn save_selection(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if id == 0
        || sim
            .monument
            .trophies
            .iter()
            .any(|row| row.id == id && row.lock_code == MATCH_CONDITION_SUCCESS)
    {
        sim.monument.saved_id = Some(id);
        sim.monument.preview_id = Some(id);
    }
    Ok(0)
}

fn revert_preview(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.monument.preview_id = sim.monument.saved_id;
    Ok(0)
}
