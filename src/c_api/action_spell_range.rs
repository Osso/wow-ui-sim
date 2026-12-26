//! Supplied ranges of spells, and the range check of an action slot that reads them.
//! See `docs/specs/action-range-check.md`.
use crate::c_api::action_macros::{MacroTarget, resolve_slot_macro, target_without_macro};
use crate::c_api::action_usability::replacement;
use crate::c_api::item_spell::helpers::unit_is_reachable;
use crate::lua_api::SimState;
use crate::lua_api::game_data::{SpellTargetType, spell_target_type};
use crate::lua_api::globals::real::modifier_keys::is_self_cast_key_down;
use crate::lua_api::globals::targeting_verbs::{cast_target_for_unit, unit_record};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, val_to_string};
use crate::lua_api::state_types::CollectionAction;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_data_profile::spell_table::{self, SpellFlag, SpellRow};
use sim_input::TargetInfo;
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct ActionSpellRange {
    pub has_range_requirements: bool,
    pub in_range_by_guid: HashMap<String, bool>,
}

/// The range check of an action slot (clean room answers 326, A and 328, A): whether the unit is in range, or
/// `None` if the client does not check the range. `IsActionInRange` and the event
/// `ACTION_RANGE_CHECK_UPDATE` read it.
pub(crate) fn action_range(
    state: &mut LuaState,
    slot: u32,
    unit: Option<&str>,
) -> LuaResult<Option<bool>> {
    // Without a supplied value no slot has a check, and no macro is evaluated.
    if borrow_state(state)?.action_spell_ranges.is_empty() {
        return Ok(None);
    }
    let (spell, macro_unit) = action_spell(state, slot)?;
    let Some(spell) = spell else {
        return Ok(None);
    };
    checked_range(state, spell, unit.or(macro_unit.as_deref()))
}

/// The range check of a spell: of its current replacement, for the unit or without one for that of
/// [`default_unit`]. The action query and both range events read it. The supplied value decides the
/// distance only: a unit that the spell cannot have has no check (answer 328, A2).
pub(crate) fn checked_range(
    state: &mut LuaState,
    spell: u32,
    unit: Option<&str>,
) -> LuaResult<Option<bool>> {
    let spell = replacement(&*borrow_state(state)?, spell);
    // Most spells have no supplied range; then nothing else is read in the tick.
    if !borrow_state(state)?
        .action_spell_ranges
        .contains_key(&spell)
    {
        return Ok(None);
    }
    let unit = match unit {
        Some(unit) => unit,
        None => default_unit(state, spell)?,
    };
    let sim = borrow_state(state)?;
    let target = unit_record(&sim, unit).filter(|target| can_have(spell, target));
    Ok(target.and_then(|target| supplied_range(&sim, spell, &target.guid)))
}

/// The spell of the action and the unit that its macro names. An equipment set, a battle pet, a
/// flyout and an empty slot have no spell.
fn action_spell(state: &mut LuaState, slot: u32) -> LuaResult<(Option<u32>, Option<String>)> {
    if let Some((_, resolved)) = resolve_slot_macro(state, slot)? {
        let spell = resolved.target().and_then(MacroTarget::spell);
        return Ok((spell, resolved.into_unit()));
    }
    let sim = borrow_state(state)?;
    let spell = match sim.action_collections.get(&slot) {
        Some(CollectionAction::Mount { spell_id, .. }) => Some(*spell_id),
        _ => target_without_macro(&sim, slot).and_then(MacroTarget::spell),
    };
    Ok((spell, None))
}

/// The unit of a spell without a named unit, for the range and for the cast. VERIFIED on Retail,
/// Mists, PTR and Forever (clean room answer 328, A): the key of the modified click `SELFCAST` gives a
/// helpful spell to the player, also with a friendly target. `autoSelfCast` has no part in it.
pub(crate) fn default_unit(state: &mut LuaState, spell: u32) -> LuaResult<&'static str> {
    let to_player =
        spell_target_type(spell) == SpellTargetType::Helpful && is_self_cast_key_down(state)?;
    Ok(if to_player { "player" } else { "target" })
}

/// The answer of `IsSpellInRange`: the rule of [`checked_range`], but without a supplied value a unit
/// that the player can reach is in range.
pub(crate) fn queried_range(sim: &SimState, spell: u32, unit: &str) -> Option<bool> {
    let is_harmful = spell_target_type(spell) == SpellTargetType::Harmful;
    let target = cast_target_for_unit(sim, unit, is_harmful)?;
    if !can_have(spell, &target) {
        return None;
    }
    supplied_range(sim, spell, &target.guid)
        .or_else(|| unit_is_reachable(sim, unit).then_some(true))
}

fn can_have(spell: u32, unit: &TargetInfo) -> bool {
    let Some(row) = spell_table::client_table().row(spell) else {
        return false;
    };
    has_unit_range(spell)
        && if unit.health > 0 {
            can_have_living(spell, &row, unit)
        } else {
            can_have_dead(spell, &row, unit)
        }
}

fn can_have_living(spell: u32, row: &SpellRow, unit: &TargetInfo) -> bool {
    if row.has(SpellFlag::DeadUnit) {
        return false;
    }
    if row.has(SpellFlag::CorpseAlly) || row.has(SpellFlag::CorpseEnemy) {
        return target_mask_has(spell, row, unit);
    }
    spell_target_type(spell).accepts(unit)
}

/// VERIFIED on Retail, PTR, Forever and Mists (clean room answer 329, B): a corpse bit takes a dead
/// player. Each other type of the mask needs a bit or an attribute that lets a dead unit pass.
/// INFERRED on Era, Anniversary and Wrath.
fn can_have_dead(spell: u32, row: &SpellRow, unit: &TargetInfo) -> bool {
    let corpse = if unit.is_enemy {
        SpellFlag::CorpseEnemy
    } else {
        SpellFlag::CorpseAlly
    };
    let passes = [
        SpellFlag::CorpseAlly,
        SpellFlag::CorpseEnemy,
        SpellFlag::DeadUnit,
        SpellFlag::AllowsDeadTarget,
    ];
    (unit.is_player && row.has(corpse))
        || (passes.into_iter().any(|flag| row.has(flag)) && target_mask_has(spell, row, unit))
}

/// Whether the target mask names the reaction of the unit. The hostile part comes from the first target
/// of the spell; the table has no bit for it.
fn target_mask_has(spell: u32, row: &SpellRow, unit: &TargetInfo) -> bool {
    if unit.is_enemy {
        spell_target_type(spell) == SpellTargetType::Harmful
    } else {
        row.has(SpellFlag::FriendlyUnit)
    }
}

/// False for a passive spell and for a spell on the player only.
fn has_unit_range(spell: u32) -> bool {
    let range = crate::spell_ranges::spell_range(spell);
    spell_target_type(spell) != SpellTargetType::SelfOnly
        || range.hostile.maximum.max(range.friendly.maximum) > 0
}

/// The supplied value for the spell and the unit with this GUID.
pub(crate) fn supplied_range(sim: &SimState, spell: u32, guid: &str) -> Option<bool> {
    let range = sim.action_spell_ranges.get(&spell)?;
    range.in_range_by_guid.get(guid).copied()
}

/// `A_Admin.SetSpellInRange(spellID, unit, inRange)`: whether `unit` is in range of the spell.
/// Nil clears the value, and then the spell has no range check for that unit.
pub(crate) fn set_spell_in_range(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_spell_id(state)?;
    let in_range = match stack_val(state, 3) {
        Val::Nil => None,
        Val::Bool(value) => Some(value),
        _ => return Err(argument_error("inRange must be a boolean or nil")),
    };
    let unit = val_to_string(state, stack_val(state, 2))
        .ok_or_else(|| argument_error("unit must be a unit token"))?;
    let mut sim = borrow_state_mut(state)?;
    let guid = unit_record(&sim, &unit)
        .ok_or_else(|| argument_error("the unit does not exist"))?
        .guid
        .clone();
    supply_range(&mut sim.action_spell_ranges, spell_id, guid, in_range);
    Ok(0)
}

fn read_spell_id(state: &LuaState) -> LuaResult<u32> {
    match stack_val(state, 1) {
        Val::Num(id) if id.fract() == 0.0 && (1.0..=f64::from(u32::MAX)).contains(&id) => {
            Some(id as u32)
        }
        _ => None,
    }
    .filter(|&id| crate::spell_lookup::spell_exists(id))
    .ok_or_else(|| argument_error("spellID must be a spell of this client"))
}

fn argument_error(message: &str) -> rilua::LuaError {
    runtime_error(format!("A_Admin.SetSpellInRange: {message}"))
}

/// A spell without a value for any unit has no record, as before the first input.
fn supply_range(
    ranges: &mut HashMap<u32, ActionSpellRange>,
    spell_id: u32,
    guid: String,
    in_range: Option<bool>,
) {
    if let Some(value) = in_range {
        let range = ranges.entry(spell_id).or_default();
        range.has_range_requirements = true;
        range.in_range_by_guid.insert(guid, value);
    } else if let Some(range) = ranges.get_mut(&spell_id) {
        range.in_range_by_guid.remove(&guid);
        if range.in_range_by_guid.is_empty() {
            ranges.remove(&spell_id);
        }
    }
}
