//! INFERRED direct-spell slot queries over existing assignments, not native parity.

use crate::client_profile::ACTIVE;
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, create_table};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_bridge::FromStack;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

/// VERIFIED: `ActionBarFrameDocumentation.lua` declares the queries for Retail (12.0.5), Forever
/// (74-88), Mists and Era (48, 471, 696). Wrath has no documentation of this namespace.
pub fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    #[cfg(not(feature = "client-wrath"))]
    table_set_rust_fn_static(
        state,
        namespace,
        "FindAssistedCombatActionButtons",
        find_assisted_combat_action_buttons,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "FindSpellActionButtons",
        find_spell_action_buttons,
    )?;
    if ACTIVE.ships_api_documentation() {
        table_set_rust_fn_static(
            state,
            namespace,
            "HasSpellActionButtons",
            has_spell_action_buttons,
        )?;
    }
    table_set_rust_fn_static(
        state,
        namespace,
        "IsOnBarOrSpecialBar",
        is_on_bar_or_special_bar,
    )
}

/// VERIFIED on Retail, PTR and Forever (clean room answer 656, Q2): a slot holds the spell itself;
/// the other spells of the rotation do not count. INFERRED: as for one slot, the player must know it. PTR and Forever take the set to search.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn has_assisted_combat_action_buttons(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(ptr_forever_api)]
    let set = crate::lua_bridge::stack_val(state, 1);
    let found = {
        let sim = borrow_state(state)?;
        let slots = assisted_slots(&sim);
        #[cfg(ptr_forever_api)]
        let slots = slots.filter(|&slot| slot_matches_set(slot, set));
        slots.count() > 0
    };
    state.push(Val::Bool(found));
    Ok(1)
}

/// VERIFIED on Retail and Forever (clean room answer 692, A3): the slot itself holds the spell, not through a macro, and
/// the player knows it.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn is_assisted_combat_action(state: &mut LuaState) -> LuaResult<u32> {
    let slot = Option::<f64>::from_stack(state, 1)?;
    let marked = slot.is_some_and(|slot| {
        borrow_state(state).is_ok_and(|sim| assisted_slots(&sim).any(|found| found == slot as u32))
    });
    state.push(Val::Bool(marked));
    Ok(1)
}

// Forever ActionBarFrameDocumentation.lua:590–603,1131–1141.
#[cfg(ptr_forever_api)]
fn has_spell_action_buttons(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = super::c_spell::read_public_spell_identifier_at(
        state,
        1,
        "C_ActionBar.HasSpellActionButtons",
    )?;
    let set = crate::lua_bridge::stack_val(state, 2);
    let membership = if let Some(id) = spell_id {
        let sim = borrow_state(state)?;
        effective_spell_slots(&sim, id).any(|slot| slot_matches_set(slot, set))
    } else {
        false
    };
    state.push(Val::Bool(membership));
    Ok(1)
}

/// VERIFIED (clean room answer 235): the ordinary set is each slot outside the gamepad storage.
#[cfg(ptr_forever_api)]
fn slot_matches_set(slot: u32, set: Val) -> bool {
    use super::c_gamepad_ui::{is_player_storage_slot, set_includes};
    set_includes(set, is_player_storage_slot(slot))
}

/// The spell of an action slot. `GetActionInfo` gives outfits and macros priority over it.
pub(crate) fn effective_slot_spell(sim: &SimState, slot: u32) -> Option<u32> {
    let is_covered =
        sim.action_outfits.contains_key(&slot) || sim.action_macros.contains_key(&slot);
    sim.action_bars
        .get(&slot)
        .copied()
        .filter(|_| slot > 0 && !is_covered)
}

fn effective_spell_slots(sim: &SimState, spell_id: u32) -> impl Iterator<Item = u32> + '_ {
    sim.action_bars
        .keys()
        .copied()
        .filter(move |&slot| effective_slot_spell(sim, slot) == Some(spell_id))
}

/// The slots with the one-button rotation, for a player who knows it.
#[cfg(not(feature = "client-wrath"))]
fn assisted_slots(sim: &SimState) -> impl Iterator<Item = u32> + '_ {
    super::c_assisted_combat_action::action_spell(sim)
        .into_iter()
        .flat_map(|spell| effective_spell_slots(sim, spell))
}

#[cfg(feature = "retail-12-0-5")]
fn is_on_special_bar(sim: &SimState, spell_id: u32) -> bool {
    sim.special_bar_spells.contains(&spell_id)
}

/// `ActionButtonUtil.lua:112`: "special bars like Stance and Pet bars". INFERRED: the function
/// means the same two bars.
#[cfg(not(feature = "retail-12-0-5"))]
fn is_on_special_bar(sim: &SimState, spell_id: u32) -> bool {
    let is_stance = sim
        .shapeshift_forms
        .iter()
        .any(|form| form.spell_id == spell_id);
    is_stance
        || sim
            .pet_actions
            .iter()
            .any(|slot| slot.has_action && slot.spell_id == Some(spell_id))
}

fn find_spell_action_buttons(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = super::c_spell::read_public_spell_identifier_at(
        state,
        1,
        "C_ActionBar.FindSpellActionButtons",
    )?;
    let slots = match spell_id {
        Some(id) => {
            let sim = borrow_state(state)?;
            collect_sorted_spell_slots(&sim, id)
        }
        None => Vec::new(),
    };
    #[cfg(ptr_forever_api)]
    let slots = restrict_spell_slots_to_set(state, slots);
    #[cfg(ptr_forever_api)]
    let Some(slots) = slots else { return Ok(0) };
    // The existing default search returns one empty table on miss.
    let table = create_table(state);
    state.push(table);
    for (index, slot) in slots.into_iter().enumerate() {
        super::helpers::set_table_array(state, table, (index + 1) as i64, Val::Num(slot as f64));
    }
    Ok(1)
}

// Forever 70707 ActionBarFrameDocumentation.lua:74–89,1131–1141.
// ActionButtonUtil.lua:418–424 distinguishes no results from a list with a first slot.
#[cfg(ptr_forever_api)]
fn restrict_spell_slots_to_set(state: &LuaState, mut slots: Vec<u32>) -> Option<Vec<u32>> {
    use super::c_gamepad_ui::GAMEPAD_SET;
    let set = crate::lua_bridge::stack_val(state, 2);
    slots.retain(|&slot| slot_matches_set(slot, set));
    (set != GAMEPAD_SET || !slots.is_empty()).then_some(slots)
}

fn collect_sorted_spell_slots(sim: &SimState, spell_id: u32) -> Vec<u32> {
    let mut slots: Vec<_> = effective_spell_slots(sim, spell_id).collect();
    // Deterministic ascending order is simulator policy, not native ordering.
    slots.sort_unstable();
    slots
}

#[cfg(not(feature = "client-wrath"))]
fn find_assisted_combat_action_buttons(state: &mut LuaState) -> LuaResult<u32> {
    let mut slots: Vec<_> = assisted_slots(&*borrow_state(state)?).collect();
    if slots.is_empty() {
        state.push(Val::Nil);
        return Ok(1);
    }
    // Ascending order is simulator policy, not native ordering.
    slots.sort_unstable();
    let table = create_table(state);
    state.push(table);
    for (index, slot) in slots.into_iter().enumerate() {
        super::helpers::set_table_array(
            state,
            table,
            (index + 1) as i64,
            Val::Num(f64::from(slot)),
        );
    }
    Ok(1)
}

#[cfg(not(ptr_forever_api))]
fn has_spell_action_buttons(state: &mut LuaState) -> LuaResult<u32> {
    let has_slots =
        query_public_direct_spell_membership(state, "C_ActionBar.HasSpellActionButtons")?;
    state.push(Val::Bool(has_slots));
    Ok(1)
}

fn is_on_bar_or_special_bar(state: &mut LuaState) -> LuaResult<u32> {
    // AllowedWhenTainted is NOT AllowedWhenUntainted: retain the bounded public reader.
    // Native secret-input permission/result secrecy remain unmodeled.
    let spell_id = super::c_spell::read_public_spell_identifier_at(
        state,
        1,
        "C_ActionBar.IsOnBarOrSpecialBar",
    )?;
    let is_on_bar = match spell_id {
        Some(id) => {
            let sim = borrow_state(state)?;
            // INFERRED union of effective direct slots and special membership.
            effective_spell_slots(&sim, id).next().is_some() || is_on_special_bar(&sim, id)
        }
        None => false,
    };
    state.push(Val::Bool(is_on_bar));
    Ok(1)
}

#[cfg(not(ptr_forever_api))]
fn query_public_direct_spell_membership(state: &LuaState, api_name: &str) -> LuaResult<bool> {
    let spell_id = super::c_spell::read_public_spell_identifier_at(state, 1, api_name)?;
    match spell_id {
        Some(id) => {
            let sim = borrow_state(state)?;
            let has_slots = effective_spell_slots(&sim, id).next().is_some();
            Ok(has_slots)
        }
        None => Ok(false),
    }
}
