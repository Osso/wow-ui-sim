//! The spell button of the world map and the quest that its spell waits for. The checks and the return
//! values are VERIFIED (clean-room answer 543) unless noted. See `docs/specs/world-map-action.md`.

use crate::c_api::number_argument::truncated_integer;
use crate::lua_api::SimState;
use crate::lua_api::globals::combat_verbs::targeting_cursor::{
    TargetCheck, cast_waiting, report_target_error, start_on_quest,
};
use crate::lua_api::globals::quest_surface::handlers::has_quest_data;
use crate::lua_api::globals::real::protected_globals::refused_inside;
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// The spell that the server puts on the world map. The host supplies it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WorldMapSpell {
    spell_id: u32,
    visual_kit_id: Option<u32>,
}

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    let globals: [(&str, rilua::RustFn); 5] = [
        ("SpellCanTargetQuest", can_target_quest),
        ("GetWorldMapActionButtonSpellInfo", button_spell_info),
        ("ClickWorldMapActionButton", click_button),
        ("IsQuestIDValidSpellTarget", is_valid_quest),
        ("UseWorldMapActionButtonSpellOnQuest", use_spell_on_quest),
    ];
    for (name, function) in globals {
        LuaApiMut::register_function(lua, name, function)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetWorldMapActionSpell", supply_spell)
}

/// `A_Admin.SetWorldMapActionSpell([spellID [, visualKitID]])`.
fn supply_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = Option::<u32>::from_stack(state, 1)?;
    let visual_kit_id = Option::<u32>::from_stack(state, 2)?;
    borrow_state_mut(state)?.world_map_spell = spell_id.map(|spell_id| WorldMapSpell {
        spell_id,
        visual_kit_id,
    });
    Ok(0)
}

fn push_bool(state: &mut LuaState, value: bool) -> LuaResult<u32> {
    state.push(Val::Bool(value));
    Ok(1)
}

fn waits_for_quest(sim: &SimState) -> bool {
    sim.pending_target_spell.can_target_quest()
}

fn can_target_quest(state: &mut LuaState) -> LuaResult<u32> {
    let can_target = waits_for_quest(&*borrow_state(state)?);
    push_bool(state, can_target)
}

fn button_spell_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell) = borrow_state(state)?.world_map_spell else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(spell.spell_id)));
    let Some(visual_kit_id) = spell.visual_kit_id else {
        return Ok(1);
    };
    state.push(Val::Num(f64::from(visual_kit_id)));
    Ok(2)
}

/// INFERRED: the action engine starts the targeting cursor, as for another spell without its target.
fn click_button(state: &mut LuaState) -> LuaResult<u32> {
    let spell = borrow_state(state)?.world_map_spell;
    if let Some(spell) = spell {
        start_on_quest(state, spell.spell_id)?;
    }
    push_bool(state, spell.is_some())
}

fn quest_argument(state: &mut LuaState, usage: &str) -> LuaResult<i32> {
    let value = stack_val(state, 1);
    let number = coerce_number(state, value).ok_or_else(|| rilua::runtime_error(usage))?;
    truncated_integer(number)
}

/// A quest without loaded data is no target. The client also refuses quests with two flags, which the
/// simulator does not have.
fn is_spell_target(state: &LuaState, quest_id: i32) -> LuaResult<bool> {
    let waits = waits_for_quest(&*borrow_state(state)?);
    Ok(waits && quest_id > 0 && has_quest_data(state, quest_id)?)
}

fn is_valid_quest(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = quest_argument(state, "Usage: IsQuestValidSpellTarget(questID)")?;
    let valid = is_spell_target(state, quest_id)?;
    push_bool(state, valid)
}

/// UNKNOWN: what the server does with the quest after the cast, so the quest does not change.
fn use_spell_on_quest(state: &mut LuaState) -> LuaResult<u32> {
    if refused_inside(state, "UseWorldMapActionButtonSpellOnQuest")? {
        return Ok(0);
    }
    let usage = "Usage: UseWorldMapActionButtonSpellOnQuest(questID)";
    let quest_id = quest_argument(state, usage)?;
    if quest_id <= 0 || borrow_state(state)?.world_map_spell.is_none() {
        return push_bool(state, false);
    }
    let valid = is_spell_target(state, quest_id)?;
    if valid {
        cast_waiting(state, None)?;
    } else {
        // INFERRED: the text of the error.
        report_target_error(state, TargetCheck::BadTarget)?;
    }
    push_bool(state, valid)
}
