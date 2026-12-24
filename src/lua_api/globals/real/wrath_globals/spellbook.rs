//! Spell queries of the Wrath spellbook, action bars and tooltips.
//! A spell is `(slot, bookType)`, `(name [, rank])` or `(spellID)`.

use super::{Aliases, Functions, flag};
use crate::c_api::item_spell::spell_link_for_id;
use crate::lua_api::globals::action_bar_api::spell_cooldown_times;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::real::wrath_spell_slots::spell_id_argument;
use crate::lua_api::globals::real::wrath_spellbook::{catalog, icon_path};
use crate::lua_api::globals::spell_api::spell_cast_time;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state_types::CursorInfo;
use crate::spells;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) const FUNCTIONS: Functions = &[
    ("GetSpellCooldown", get_spell_cooldown),
    ("GetSpellInfo", get_spell_info),
    ("GetSpellLink", get_spell_link),
    ("IsPassiveSpell", is_passive_spell),
    ("PickupSpell", pickup_spell),
];

pub(super) const ALIASES: Aliases = &[];

/// `name, rank, icon, cost, isFunnel, powerType, castTime, minRange, maxRange`.
/// The simulator has no cost, funnel or range data for Wrath spells.
fn get_spell_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = spell_id_argument(state, "GetSpellInfo")?;
    let Some((id, spell)) = id.and_then(|id| Some((id, spells::get_spell(id)?))) else {
        return Ok(0);
    };
    for text in [
        spell.name,
        spell.subtext,
        &icon_path(spell.icon_file_data_id),
    ] {
        let text = create_string(state, text);
        state.push(text);
    }
    state.push(Val::Num(0.0));
    state.push(Val::Bool(false));
    state.push(Val::Num(0.0));
    state.push(Val::Num(f64::from(spell_cast_time(id as i32))));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    Ok(9)
}

fn get_spell_link(state: &mut LuaState) -> LuaResult<u32> {
    let id = spell_id_argument(state, "GetSpellLink")?;
    let Some(link) = id.and_then(spell_link_for_id) else {
        return Ok(0);
    };
    let link = create_string(state, &link);
    state.push(link);
    Ok(1)
}

fn get_spell_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = spell_id_argument(state, "GetSpellCooldown")? else {
        return Ok(0);
    };
    let (start, duration) = {
        let sim = borrow_state(state)?;
        spell_cooldown_times(&sim, id, sim.clock_elapsed().as_secs_f64())
    };
    state.push(Val::Num(start));
    state.push(Val::Num(duration));
    state.push(Val::Num(1.0));
    Ok(3)
}

fn is_passive_spell(state: &mut LuaState) -> LuaResult<u32> {
    let id = spell_id_argument(state, "IsPassiveSpell")?;
    let passive = id
        .and_then(catalog::spell)
        .is_some_and(|spell| spell.passive);
    state.push(flag(passive));
    Ok(1)
}

fn pickup_spell(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(spell_id) = spell_id_argument(state, "PickupSpell")? {
        cursor_model::place(state, CursorInfo::Spell { spell_id })?;
    }
    Ok(0)
}
