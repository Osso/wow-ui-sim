//! `C_ActionBar.GetActionCharges` and `GetActionChargeDuration`: the spell of each action kind.
//! See `docs/specs/spell-recovery.md`.

use crate::c_api::action_macros::{macro_at_action_slot, macro_tooltip_directive};
use crate::c_api::item_spell::selected_use_spell;
use crate::lua_api::SimState;
use crate::lua_api::globals::combat_verbs::resolve_spell_id_by_name;
use crate::lua_api::globals::security::resolve_cmd_option;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state_types::CollectionAction;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// VERIFIED on Retail 12.1.5.70688 (clean room answer 159), INFERRED on the other clients.
const LAST_ACTION_SLOT: u32 = 228;

/// No value for a slot outside the range. Each slot inside it gives one table, also when it
/// is empty.
pub(super) fn get_action_charges(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_slot(state)?.filter(|slot| (1..=LAST_ACTION_SLOT).contains(slot));
    let Some(slot) = slot else {
        return Ok(0);
    };
    let spell_id = action_spell(state, slot)?;
    crate::c_api::charge_state::push_action_charge_info(state, spell_id)
}

/// INFERRED: the duration has the same action sources as `GetActionCharges`.
pub(super) fn get_action_charge_duration(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = match super::stack_slot(state) {
        Some(slot) => action_spell(state, slot)?,
        None => None,
    };
    crate::c_api::charge_state::push_charge_duration(state, spell_id)
}

#[cfg(all(
    feature = "retail-12-0-5",
    any(feature = "profile-retail", feature = "client-ptr")
))]
fn read_slot(state: &LuaState) -> LuaResult<Option<u32>> {
    let slot = crate::c_api::charge_state::read_charge_selector_number(state, 1)?;
    Ok(slot
        .filter(|slot| (0.0..=u32::MAX as f64).contains(slot) && slot.fract() == 0.0)
        .map(|slot| slot as u32))
}

#[cfg(not(all(
    feature = "retail-12-0-5",
    any(feature = "profile-retail", feature = "client-ptr")
)))]
fn read_slot(state: &LuaState) -> LuaResult<Option<u32>> {
    Ok(super::stack_slot(state))
}

fn action_spell(state: &LuaState, slot: u32) -> LuaResult<Option<u32>> {
    let sim = borrow_state(state)?;
    if let Some(&spell_id) = sim.action_bars.get(&slot) {
        return Ok(Some(spell_id));
    }
    if let Some(CollectionAction::Item(item) | CollectionAction::Toy(item)) =
        sim.action_collections.get(&slot)
    {
        return Ok(item_spell(*item));
    }
    let Some(name) = macro_at_action_slot(&sim, slot).and_then(|row| cast_name(&row.body, &sim))
    else {
        return Ok(None);
    };
    // VERIFIED (answer 159): the item of a macro has priority over its spell.
    if let Some(item) = owned_item_named(&sim, &name) {
        return Ok(item_spell(item));
    }
    drop(sim);
    Ok(resolve_spell_id_by_name(state, &name))
}

fn item_spell(item: u32) -> Option<u32> {
    selected_use_spell(item).map(|(spell, _)| spell)
}

/// INFERRED: the argument of `#showtooltip` names the action, else the first cast line does.
fn cast_name(body: &str, sim: &SimState) -> Option<String> {
    let options = macro_tooltip_directive(body)
        .filter(|options| !options.is_empty())
        .or_else(|| body.lines().find_map(cast_arguments))?;
    resolve_cmd_option(options, sim).map(|name| name.trim_start_matches('!').to_owned())
}

fn cast_arguments(line: &str) -> Option<&str> {
    let (command, arguments) = line.trim().split_once(char::is_whitespace)?;
    ["/cast", "/spell", "/use"]
        .iter()
        .any(|cast| command.eq_ignore_ascii_case(cast))
        .then_some(arguments.trim())
}

/// INFERRED: a macro names an item only when the player wears or carries it.
fn owned_item_named(sim: &SimState, name: &str) -> Option<u32> {
    let worn = sim.player.equipped_items.values().map(|item| item.item_id);
    let carried = sim.bag_items.values().map(|item| item.item_id);
    let has_name = |id: &u32| {
        crate::items::get_item(*id).is_some_and(|item| item.name.eq_ignore_ascii_case(name))
    };
    worn.chain(carried).filter(has_name).min()
}
