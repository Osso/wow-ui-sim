//! `C_Spell.EnableSpellRangeCheck`, `SPELL_RANGE_CHECK_UPDATE` and `C_Spell.SpellHasRange`.
//! Forever SpellDocumentation.lua:62,1034,1129; Retail :38,960,1055; Mists, Era and Anniversary
//! :36,666,740. See `docs/specs/issue13-spell-range.md`.
use crate::c_api::action_range_check::{RangeEvent, count_call};
use crate::c_api::action_spell_range::checked_range;
use crate::c_api::spell_overrides::replacement;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

/// INFERRED: the unit is that of `C_Spell.IsSpellInRange` without a named unit.
const SPELL_EVENT: RangeEvent = RangeEvent {
    name: "SPELL_RANGE_CHECK_UPDATE",
    checks: |sim| &mut sim.spell_range_checks,
    observe: |state, spell| {
        let spell = replacement(&*borrow_state(state)?, spell);
        checked_range(state, spell, None)
    },
};

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "SpellHasRange", has_range)?;
    table_set_rust_fn_static(state, ns, "EnableSpellRangeCheck", enable)
}

fn has_range(state: &mut LuaState) -> LuaResult<u32> {
    let id = super::read_strict_spell_argument(state, "C_Spell.SpellHasRange")?;
    let sim = borrow_state(state)?;
    let result = id
        .and_then(|id| sim.action_spell_ranges.get(&id))
        .is_some_and(|range| range.has_range_requirements);
    drop(sim);
    state.push(Val::Bool(result));
    Ok(1)
}

/// The registrations are counted by spell ID, also below 0, and go away at exactly 0. The call makes no
/// check: the next world update does (VERIFIED on Retail, PTR, Forever and Mists, clean room answer
/// 329, E).
fn enable(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = super::read_strict_spell_argument(state, "C_Spell.EnableSpellRangeCheck")?
    else {
        return Ok(0);
    };
    let enabled = bool::from_stack(state, 2)?;
    count_call(
        &mut borrow_state_mut(state)?.spell_range_checks,
        id,
        enabled,
    );
    Ok(0)
}

pub(crate) fn tick(state: &mut LuaState) -> LuaResult<()> {
    SPELL_EVENT.sweep(state)
}
