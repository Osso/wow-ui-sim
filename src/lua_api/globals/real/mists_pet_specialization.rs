//! The three specializations of a hunter pet and the pet tab of the talent window
//! (docs/specs/mists-talents.md). Rows: ChrSpecialization with class 0 and SpecializationSpells
//! of Mists 5.5.4, in their display order.

use crate::c_api::c_spell::spell_level_learned;
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::stack_val;
use crate::specializations::SpecInfo;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

struct PetSpecialization {
    info: SpecInfo,
    spells: &'static [u32],
}

const fn pet_spec(
    (id, order_index): (u32, u32),
    name: &'static str,
    icon_file_data_id: u32,
    role: &'static str,
    spells: &'static [u32],
) -> PetSpecialization {
    PetSpecialization {
        info: SpecInfo {
            id,
            class_id: 0,
            order_index,
            name,
            // The rows have no description.
            description: "",
            icon_file_data_id,
            role,
            primary_stat: 0,
            mastery_spell_ids: &[],
        },
        spells,
    }
}

static PET_SPECIALIZATIONS: [PetSpecialization; 3] = [
    pet_spec(
        (74, 0),
        "Ferocity",
        236159,
        "DAMAGER",
        &[53401, 55709, 61684, 53184, 20782],
    ),
    pet_spec(
        (81, 1),
        "Tenacity",
        132121,
        "TANK",
        &[53478, 61685, 63900, 53482, 61688, 20782],
    ),
    pet_spec(
        (79, 2),
        "Cunning",
        132150,
        "DAMAGER",
        &[53480, 53490, 61684, 53497, 19596, 20782],
    ),
];

pub(crate) const COUNT: usize = PET_SPECIALIZATIONS.len();

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetSpecializationSpells", get_specialization_spells)?;
    Ok(())
}

/// Does the caller ask for the pet and not for the player?
pub(crate) fn is_pet_argument(state: &LuaState, position: usize) -> bool {
    !matches!(stack_val(state, position), Val::Nil | Val::Bool(false))
}

fn by_index(index: Val) -> Option<&'static PetSpecialization> {
    let Val::Num(index) = index else {
        return None;
    };
    PET_SPECIALIZATIONS.get((index as usize).checked_sub(1)?)
}

/// The specialization with the one-based index in the first argument.
pub(crate) fn requested(state: &LuaState) -> Option<&'static SpecInfo> {
    by_index(stack_val(state, 1)).map(|spec| &spec.info)
}

/// The one-based index of the learned specialization. Nil without a pet or a choice.
pub(crate) fn push_learned(state: &mut LuaState) -> LuaResult<u32> {
    let learned = borrow_state(state)?.pet.specialization;
    state.push(learned.map_or(Val::Nil, |index| Val::Num(f64::from(index))));
    Ok(1)
}

/// INFERRED: a pet changes at once and without a price; the server answers after the call.
pub(crate) fn learn(state: &mut LuaState) -> LuaResult<u32> {
    let index = requested(state).map(|spec| spec.order_index + 1);
    let is_learned = {
        let mut sim = borrow_state_mut(state)?;
        let is_learned = index.is_some() && sim.pet.is_present();
        if is_learned {
            sim.pet.specialization = index;
        }
        is_learned
    };
    if is_learned {
        defer_rust_event(state, publish_change, "PET_SPECIALIZATION_CHANGED")?;
    }
    state.push(Val::Bool(is_learned));
    Ok(1)
}

fn publish_change(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "PET_SPECIALIZATION_CHANGED", &[])?;
    Ok(0)
}

/// `GetSpecializationSpells(index, isInspect, isPet) -> spellID, level, ...`. The stock window
/// asks only for the pet; it has its own list for the player (`SPEC_SPELLS_DISPLAY`).
fn get_specialization_spells(state: &mut LuaState) -> LuaResult<u32> {
    if !is_pet_argument(state, 3) {
        return Ok(0);
    }
    let spells = by_index(stack_val(state, 1)).map_or(&[][..], |spec| spec.spells);
    let pairs = spells_with_levels(&*borrow_state(state)?, spells);
    for (spell_id, level) in &pairs {
        state.push(Val::Num(f64::from(*spell_id)));
        state.push(Val::Num(*level));
    }
    Ok(2 * pairs.len() as u32)
}

fn spells_with_levels(sim: &SimState, spells: &[u32]) -> Vec<(u32, f64)> {
    spells
        .iter()
        .map(|spell_id| (*spell_id, spell_level_learned(sim, *spell_id)))
        .collect()
}
