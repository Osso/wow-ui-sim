//! Guild/arena charter petitions shown by `PETITION_SHOW`.
//!
//! Consumer: cached Retail `Blizzard_UIPanels_Game/Mainline/PetitionFrame.lua`
//! `PetitionFrame_Update` reads `CanSignPetition`, the seven `GetPetitionInfo`
//! returns (type, title, body, maxSignatures, originator, isOriginator,
//! minSignatures), `GetNumPetitionNames` and `GetPetitionNameInfo(i)`; the
//! frame's `OnHide` calls `ClosePetition` (PetitionFrame.xml).
//! INFERRED (R-ag10-3): `ClosePetition` ends the server session and fires
//! `PETITION_CLOSED` once.

use super::{Arg, fire, push_optional_string};
use crate::c_api::guild_charter::rename_charter;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_guid::item_guid_at;
use crate::lua_api::SimState;
use crate::lua_api::globals::channel_verbs::publish_system_line;
use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

const USAGE: &str = "Usage: A_Admin.OpenPetition(petitionType, title, bodyText, \
                     minSignatures, maxSignatures, originator, isOriginator, canSign, signatures)";

/// The petition the server is showing and its current signatures.
#[derive(Clone, Debug, PartialEq)]
pub struct Petition {
    pub petition_type: String,
    /// Supplied server petition identity; absent means there is no rename request target.
    pub guid: Option<String>,
    pub title: String,
    pub body_text: String,
    pub min_signatures: u32,
    pub max_signatures: u32,
    pub originator: String,
    pub is_originator: bool,
    pub can_sign: bool,
    pub signatures: Vec<String>,
}

impl Petition {
    /// A charter that the player carries. INFERRED: he bought it, so he is its originator.
    pub(crate) fn own_charter(
        sim: &mut SimState,
        place: ItemSlot,
        petition_type: &str,
        title: String,
        needed_signatures: u32,
    ) -> Self {
        Self {
            petition_type: petition_type.to_owned(),
            guid: item_guid_at(sim, place),
            title,
            body_text: String::new(),
            min_signatures: needed_signatures,
            max_signatures: needed_signatures,
            originator: sim.player.name.clone(),
            is_originator: true,
            can_sign: false,
            signatures: Vec::new(),
        }
    }
}

fn read_signatures(state: &LuaState, index: i32) -> LuaResult<Vec<String>> {
    let Val::Table(table) = stack_val(state, index) else {
        return Err(runtime_error(USAGE));
    };
    let values: Vec<Val> = state
        .gc
        .tables
        .get(table)
        .map(|table| table.array_slice().to_vec())
        .unwrap_or_default();
    values
        .into_iter()
        .map(|value| val_to_string(state, value).ok_or_else(|| runtime_error(USAGE)))
        .collect()
}

fn read_petition(state: &LuaState) -> LuaResult<Petition> {
    let petition = Petition {
        petition_type: String::from_stack(state, 1)?,
        guid: Option::<String>::from_stack(state, 10)?.filter(|guid| !guid.is_empty()),
        title: String::from_stack(state, 2)?,
        body_text: String::from_stack(state, 3)?,
        min_signatures: u32::from_stack(state, 4)?,
        max_signatures: u32::from_stack(state, 5)?,
        originator: String::from_stack(state, 6)?,
        is_originator: bool::from_stack(state, 7)?,
        can_sign: bool::from_stack(state, 8)?,
        signatures: read_signatures(state, 9)?,
    };
    let valid = matches!(petition.petition_type.as_str(), "guild" | "arena")
        && !petition.title.is_empty()
        && petition.min_signatures <= petition.max_signatures
        && petition.signatures.len() <= petition.max_signatures as usize;
    valid
        .then_some(petition)
        .ok_or_else(|| runtime_error(USAGE))
}

fn open_petition(state: &mut LuaState) -> LuaResult<u32> {
    let petition = read_petition(state)?;
    show_petition(state, petition)?;
    Ok(0)
}

pub(crate) fn show_petition(state: &mut LuaState, petition: Petition) -> LuaResult<()> {
    borrow_state_mut(state)?.interaction_dialogs.petition = Some(petition);
    fire(state, "PETITION_SHOW", Vec::new())
}

fn current(state: &LuaState) -> LuaResult<Option<Petition>> {
    Ok(borrow_state(state)?.interaction_dialogs.petition.clone())
}

fn get_petition_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(petition) = current(state)? else {
        return Ok(0);
    };
    for text in [
        &petition.petition_type,
        &petition.title,
        &petition.body_text,
    ] {
        let value = create_string(state, text);
        state.push(value);
    }
    state.push(Val::Num(f64::from(petition.max_signatures)));
    let originator = create_string(state, &petition.originator);
    state.push(originator);
    state.push(Val::Bool(petition.is_originator));
    state.push(Val::Num(f64::from(petition.min_signatures)));
    Ok(7)
}

fn get_num_petition_names(state: &mut LuaState) -> LuaResult<u32> {
    let count = current(state)?.map_or(0, |petition| petition.signatures.len());
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_petition_name_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i64::from_stack(state, 1)?;
    let name = current(state)?.and_then(|petition| {
        let slot = usize::try_from(index).ok()?.checked_sub(1)?;
        petition.signatures.get(slot).cloned()
    });
    push_optional_string(state, name.as_deref());
    Ok(1)
}

fn can_sign_petition(state: &mut LuaState) -> LuaResult<u32> {
    let can_sign = current(state)?.is_some_and(|petition| petition.can_sign);
    state.push(Val::Bool(can_sign));
    Ok(1)
}

fn close_petition(state: &mut LuaState) -> LuaResult<u32> {
    let closed = borrow_state_mut(state)?
        .interaction_dialogs
        .petition
        .take()
        .is_some();
    if closed {
        fire(state, "PETITION_CLOSED", Vec::<Arg>::new())?;
    }
    Ok(0)
}

// INFERRED: local acceptance appends the named signer once and refreshes the view.
fn sign_petition(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        let name = sim.player.name.clone();
        let Some(petition) = sim.interaction_dialogs.petition.as_mut() else {
            return Ok(0);
        };
        if petition.is_originator
            || !petition.can_sign
            || petition.signatures.contains(&name)
            || petition.signatures.len() >= petition.max_signatures as usize
        {
            return Ok(0);
        }
        petition.signatures.push(name);
        petition.can_sign = false;
    }
    fire(state, "PETITION_SHOW", Vec::new())?;
    Ok(0)
}

/// Clean-room answer 458: the client sends the offer to the target and reports it at once.
/// UNMODELED: the guild, the faction and the level limits of the target.
fn offer_petition(state: &mut LuaState) -> LuaResult<u32> {
    let target = {
        let sim = borrow_state(state)?;
        if sim.interaction_dialogs.petition.is_none() {
            return Ok(0);
        }
        let player = existing_guid_for_unit(&sim, "player");
        let target = sim.current_target.as_ref().filter(|unit| unit.is_player);
        target.map(|unit| (unit.name.clone(), Some(&unit.guid) == player.as_ref()))
    };
    match target {
        None => {}
        Some((_, true)) => dispatch_named_game_error(
            state,
            "LE_GAME_ERR_PETITION_CREATOR",
            "ERR_PETITION_CREATOR",
        )?,
        Some((name, false)) => {
            publish_system_line(state, "ERR_PETITION_OFFERED_S", Some(&name))?;
        }
    }
    Ok(0)
}

fn rename_petition(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let Some(guid) = current(state)?.and_then(|petition| petition.guid) else {
        return Ok(0);
    };
    if name.trim().is_empty() {
        report_invalid_petition_name(state)?;
        return Ok(0);
    }
    submit_petition_rename(state, guid, name)?;
    Ok(0)
}

// Other locale-specific validation rules and exact error delivery remain UNKNOWN.
fn report_invalid_petition_name(state: &mut LuaState) -> LuaResult<()> {
    use crate::lua_api::methods::table_get;
    let globals = Val::Table(state.global);
    let code = table_get(state, globals, "LE_GAME_ERR_GUILD_NAME_INVALID");
    let message = table_get(state, globals, "ERR_GUILD_NAME_INVALID");
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "UI_ERROR_MESSAGE",
        &[code, message],
    )
}

fn submit_petition_rename(state: &mut LuaState, guid: String, name: String) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.interaction_dialogs.last_petition_rename_request = Some((guid, name.clone()));
        let Some(petition) = sim.interaction_dialogs.petition.as_mut() else {
            return Ok(());
        };
        // Preserve the existing inferred local settlement policy, not a wrapper owner gate.
        if !petition.is_originator {
            return Ok(());
        }
        petition.title = name;
        let petition = petition.clone();
        rename_charter(&mut sim, &petition);
    }
    fire(state, "PETITION_SHOW", Vec::new())
}

pub(super) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetPetitionInfo", get_petition_info)?;
    LuaApiMut::register_function(lua, "GetNumPetitionNames", get_num_petition_names)?;
    LuaApiMut::register_function(lua, "GetPetitionNameInfo", get_petition_name_info)?;
    LuaApiMut::register_function(lua, "CanSignPetition", can_sign_petition)?;
    LuaApiMut::register_function(lua, "SignPetition", sign_petition)?;
    LuaApiMut::register_function(lua, "OfferPetition", offer_petition)?;
    LuaApiMut::register_function(lua, "RenamePetition", rename_petition)?;
    LuaApiMut::register_function(lua, "ClosePetition", close_petition)
}

pub(super) fn register_admin(b: TableBuilder) -> LuaResult<TableBuilder> {
    b.set_function("OpenPetition", open_petition)
}
