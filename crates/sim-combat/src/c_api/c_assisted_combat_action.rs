//! `C_AssistedCombat`. The action and the recommendation are supplied inputs; the rotation is the
//! table that `tools/gen_assisted_combat.py` writes. See `docs/specs/assisted-combat-rotation.md`.

#[cfg(modern_retail_api)]
use super::c_spell_book::is_known_or_in_book;
use super::helpers::set_table_array;
#[cfg(modern_retail_api)]
use super::spell_overrides::{OverrideQuery, resolve};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::globals::missing_surface::traits::player_spec_id;
use crate::lua_api::methods::{borrow_state, create_string, create_table};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeSet;

const TABLE: &str = include_str!("../../../../data/assisted_combat.tsv");

pub const METHODS: &[(&str, rilua::RustFn)] = &[
    ("GetActionSpell", query_action_spell),
    ("GetNextCastSpell", next_cast_spell),
    ("GetRotationSpells", rotation_spells),
    ("IsAvailable", is_available),
];

fn query_action_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = borrow_state(state)?.assisted_combat.action_spell_id;
    push_spell(state, spell_id)
}

fn next_cast_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = borrow_state(state)?.assisted_combat.next_cast_spell_id;
    push_spell(state, spell_id)
}

fn push_spell(state: &mut LuaState, spell_id: Option<u32>) -> LuaResult<u32> {
    state.push(spell_id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

/// Only Retail and PTR have rotations.
const HAS_ROTATIONS: bool = matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr);

/// The rotation of the active specialization.
fn rotation(sim: &SimState) -> Option<&'static str> {
    if !HAS_ROTATIONS {
        return None;
    }
    let spec = player_spec_id(sim)?.to_string();
    TABLE
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .find_map(|(id, spells)| (id == spec).then_some(spells))
}

/// An override counts only for a spell that the player has.
#[cfg(modern_retail_api)]
fn shown_spell(sim: &SimState, spell_id: u32) -> u32 {
    if !is_known_or_in_book(sim, spell_id) {
        return spell_id;
    }
    let query = OverrideQuery {
        is_active_spec: true,
        only_known: true,
        ignored: 0,
    };
    resolve(sim, spell_id, &query)
}

#[cfg(not(modern_retail_api))]
fn shown_spell(_sim: &SimState, spell_id: u32) -> u32 {
    spell_id
}

fn rotation_spells(state: &mut LuaState) -> LuaResult<u32> {
    let spells: BTreeSet<u32> = {
        let sim = borrow_state(state)?;
        let ids = rotation(&sim).into_iter().flat_map(|row| row.split(','));
        ids.filter_map(|id| id.parse().ok())
            .map(|id| shown_spell(&sim, id))
            .collect()
    };
    let table = create_table(state);
    state.push(table);
    for (index, spell) in spells.into_iter().enumerate() {
        let spell = Val::Num(f64::from(spell));
        set_table_array(state, table, index as i64 + 1, spell);
    }
    Ok(1)
}

/// The player condition 35 of the client and the text of its failure. Retail and PTR: level 10, no test of a
/// rotation. Forever: an expression that is always false. INFERRED: the identifier of a failure without a text.
fn availability(sim: &SimState) -> (bool, &'static str) {
    let level = sim.player.level;
    match ACTIVE {
        _ if !sim.player.present => (false, ""),
        ClientProfile::Retail | ClientProfile::Ptr if level < 10 => (false, "Requires level 10"),
        ClientProfile::WowForever => (false, "INVALID_PLAYER_CONDITION"),
        _ => (true, ""),
    }
}

fn is_available(state: &mut LuaState) -> LuaResult<u32> {
    let (available, reason) = availability(&*borrow_state(state)?);
    let reason = create_string(state, reason);
    state.push(Val::Bool(available));
    state.push(reason);
    Ok(2)
}
