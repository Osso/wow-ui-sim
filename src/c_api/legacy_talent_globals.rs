//! Talent globals of the time before the talent trees, which Retail, PTR and Forever still have.
//! No stock file calls them. Evidence: clean-room answer 651e, see
//! `docs/specs/documented-client-functions.md`.

use super::c_spec::{dispatch_pvp_talent_update, select_pvp_talent, selected_pvp_talents};
use super::helpers::{checked, usage_number};
use super::number_argument::truncated_integer;
use crate::lua_api::SimState;
use crate::lua_api::globals::missing_surface::traits::player_spec_id;
use crate::lua_api::globals::real::pvp_talent_info::push_pvp_talent_info_by_id_result;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

const PVP_TALENT_SLOTS: usize = 4;

const FUNCTIONS: &[(&str, RustFn)] = &[
    // No request to the simulator server fails, so the two lists of failures stay empty.
    ("ClearFailedPVPTalentIDs", checked::<()>),
    ("ClearFailedTalentIDs", checked::<()>),
    ("GetFailedPVPTalentIDs", push_empty_table),
    ("GetFailedTalentIDs", push_empty_table),
    // The client has no talent in rows: there is no record for an ID, a link or an inspected unit.
    ("GetInspectTalent", checked::<(String, f64)>),
    ("GetMaxTalentTier", push_zero),
    ("GetTalentInfoByID", talent_info_by_id),
    ("GetTalentLink", talent_link),
    ("LearnTalent", learn_talent),
    ("LearnTalents", learn_talents),
    ("RemoveTalent", remove_talent),
    ("GetNumUnspentPvpTalents", unspent_pvp_talents),
    ("GetPvpTalentInfoBySpecialization", pvp_talent_at),
    ("LearnPvpTalents", learn_pvp_talents),
    ("RemovePvpTalent", remove_pvp_talent),
    ("GetPrimarySpecialization", primary_specialization),
    ("UnlearnSpecialization", unlearn_specialization),
    ("GetSpellsForCharacterUpgradeTier", upgrade_tier_spells),
];

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    for &(name, function) in FUNCTIONS {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
}

fn push_empty_table(state: &mut LuaState) -> LuaResult<u32> {
    let table = create_table(state);
    state.push(table);
    Ok(1)
}

fn push_zero(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

fn usage_integer(state: &LuaState, usage: &str) -> LuaResult<i32> {
    truncated_integer(usage_number(state, 1, usage)?)
}

fn talent_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: GetTalentInfoByID(talentID [, specGroupIndex, isInspect, inspectUnit])";
    usage_integer(state, usage)?;
    Ok(0)
}

fn talent_link(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, "Usage: GetTalentLink(talentID)")?;
    Ok(0)
}

fn learn_talent(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, "Usage: LearnTalent(talentID)")?;
    state.push(Val::Bool(false));
    Ok(1)
}

fn learn_talents(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, LEARN_TALENTS_USAGE)?;
    state.push(Val::Bool(false));
    Ok(1)
}

const LEARN_TALENTS_USAGE: &str = "Usage: LearnTalents(talentID [, talentID, ...])";

fn remove_talent(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, "Usage: RemoveTalent(talentID)")?;
    Ok(0)
}

/// VERIFIED: the client checks the ID and then does nothing with it.
fn remove_pvp_talent(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, "Usage: RemovePvpTalent(talentID)")?;
    Ok(0)
}

/// VERIFIED: the client only sends a request. INFERRED: the server does not remove a specialization.
fn unlearn_specialization(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, "Usage: UnlearnSpecialization(specIndex)")?;
    Ok(0)
}

/// INFERRED: false and nil without upgrade data.
fn upgrade_tier_spells(state: &mut LuaState) -> LuaResult<u32> {
    usage_integer(state, "Usage: GetSpellsForCharacterUpgradeTier(tierIndex)")?;
    state.push(Val::Bool(false));
    state.push(Val::Nil);
    Ok(2)
}

fn unspent_pvp_talents(state: &mut LuaState) -> LuaResult<u32> {
    let selection = selected_pvp_talents(&*borrow_state(state)?);
    let occupied = selection.iter().flatten().count();
    state.push(Val::Num(PVP_TALENT_SLOTS.saturating_sub(occupied) as f64));
    Ok(1)
}

/// `GetPvpTalentInfoBySpecialization(specGroupIndex, tier, column)`: the row of `GetPvpTalentInfoByID`.
fn pvp_talent_at(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: GetTalentInfoBySpecialization(specGroupIndex, tier, column)";
    usage_integer(state, usage)?;
    let (tier, column) = <(Option<i32>, Option<i32>)>::from_stack(state, 2)?;
    // A record without a place in the grid has tier and column 0.
    let (Some(tier @ 1..), Some(column @ 1..)) = (tier, column) else {
        return Ok(0);
    };
    let record = {
        let sim = borrow_state(state)?;
        let mut records = sim.pvp_talents.info_by_id.values();
        records
            .find(|row| row.tier == tier && row.column == column)
            .cloned()
    };
    Ok(record.map_or(0, |record| {
        push_pvp_talent_info_by_id_result(state, &record)
    }))
}

/// The talents go into the free slots that accept them. PTR reads the IDs from the second argument.
fn learn_pvp_talents(state: &mut LuaState) -> LuaResult<u32> {
    let first = if cfg!(feature = "client-ptr") {
        2
    } else {
        usage_integer(state, LEARN_TALENTS_USAGE)?;
        1
    };
    let last = (state.top - state.base) as i32;
    let ids = (first..=last).map(|index| Option::<i32>::from_stack(state, index));
    let ids: Vec<Option<i32>> = ids.collect::<LuaResult<_>>()?;
    let learned = {
        let mut sim = borrow_state_mut(state)?;
        let results = ids.into_iter().flatten();
        results.fold(false, |any, id| learn_in_free_slot(&mut sim, id) || any)
    };
    if learned {
        dispatch_pvp_talent_update(state)?;
    }
    state.push(Val::Bool(learned));
    Ok(1)
}

fn learn_in_free_slot(sim: &mut SimState, id: i32) -> bool {
    let selection = selected_pvp_talents(sim);
    if selection.contains(&Some(id)) {
        return false;
    }
    let slots = (1..).zip(selection);
    slots
        .filter(|(_, selected)| selected.is_none())
        .any(|(slot, _)| select_pvp_talent(sim, id, slot))
}

/// VERIFIED: the stored specialization ID, 0 without one.
fn primary_specialization(state: &mut LuaState) -> LuaResult<u32> {
    let id = {
        let sim = borrow_state(state)?;
        let has_one = sim.player.active_spec_index > 0;
        has_one.then(|| player_spec_id(&sim)).flatten()
    };
    state.push(Val::Num(f64::from(id.unwrap_or(0))));
    Ok(1)
}
