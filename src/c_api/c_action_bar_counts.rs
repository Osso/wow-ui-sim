//! The count of an action slot: its item, or the casts of its spell. See
//! `docs/specs/action-count-outputs.md`. Formatter domains and privacy policies are inferred.

use super::action_macros::{MacroTarget, action_target, clear_slot};
use super::action_slot::{self, SlotQuery, read_action_slot};
use super::charge_state::{cooldowns_are_restricted, read_charge_state};
use super::helpers::parse_replacement;
use super::item_count::{action_item_count, reagent_casts, stacks};
use super::item_spell::item_charges::last_charge_destroys;
use super::item_spell::{selected_use_spell, taught_spell};
use crate::client_profile::ACTIVE;
use crate::lua_api::SimState;
use crate::lua_api::globals::spellbook_data::player_knows_spell;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::stack_val;
use rilua::table_security::{unwrap_secret, wrap_host_secret_number, wrap_host_secret_string};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::BTreeSet;

const DISPLAY_API: &str = "C_ActionBar.GetActionDisplayCount";
const USE_API: &str = "C_ActionBar.GetActionUseCount";

pub(crate) fn get_action_use_count(state: &mut LuaState) -> LuaResult<u32> {
    authenticate_argument(state, USE_API, 1)?;
    let Some(slot) = read_action_slot(state, &action_slot::USE_COUNT)? else {
        return Ok(0);
    };
    let number = f64::from(ActionCount::of_slot(state, slot)?.count);
    let restricted = cooldowns_are_restricted(&*borrow_state(state)?);
    let result = if restricted {
        wrap_host_secret_number(state, number)
    } else {
        Val::Num(number)
    };
    state.push(result);
    Ok(1)
}

pub(crate) fn get_action_display_count(state: &mut LuaState) -> LuaResult<u32> {
    // Authenticate all original stack roots before parsing or copying strings.
    authenticate_argument(state, DISPLAY_API, 1)?;
    let maximum_value = authenticate_argument(state, DISPLAY_API, 2)?;
    let replacement_value = authenticate_argument(state, DISPLAY_API, 3)?;
    let slot = read_action_slot(state, &action_slot::DISPLAY_COUNT)?;
    let maximum = parse_maximum(maximum_value, DISPLAY_API)?;
    let replacement = parse_replacement(state, replacement_value, DISPLAY_API)?;
    // VERIFIED (answer 224): the client reads all arguments before it checks the slot range.
    let Some(slot) = slot else {
        return Ok(0);
    };
    let action = ActionCount::of_slot(state, slot)?;
    let (display, restricted) = {
        let sim = borrow_state(state)?;
        let text = action.text(&sim, maximum, &replacement);
        (text, cooldowns_are_restricted(&sim))
    };
    let result = if restricted {
        wrap_host_secret_string(state, &display)
    } else {
        create_string(state, &display)
    };
    state.push(result);
    Ok(1)
}

fn authenticate_argument(state: &LuaState, api: &str, position: i32) -> LuaResult<Val> {
    unwrap_secret(state, stack_val(state, position)).map_err(|_| {
        runtime_error(format!(
            "{api}: argument {position} requires an untainted caller"
        ))
    })
}

pub(crate) fn parse_maximum(value: Val, api: &str) -> LuaResult<f64> {
    match value {
        Val::Nil => Ok(9999.0),
        Val::Num(number) if number.is_finite() => Ok(number),
        _ => Err(runtime_error(format!(
            "{api}: argument 2 requires a finite number or nil"
        ))),
    }
}

/// What the count of a slot reads. VERIFIED on Retail and Mists (clean room answers 308 and 309),
/// INFERRED: PTR and Forever as Retail, the others as Mists.
#[derive(Default)]
struct ActionCount {
    consumable: bool,
    stackable: bool,
    /// The one count that the client stores for the slot.
    count: u32,
    /// The spell whose charges the slot shows.
    spell: Option<u32>,
}

impl ActionCount {
    fn of_slot(state: &mut LuaState, slot: u32) -> LuaResult<Self> {
        let target = action_target(state, slot)?;
        let sim = borrow_state(state)?;
        Ok(match target {
            Some(MacroTarget::Item(item_id)) => Self::of_item(&sim, item_id),
            Some(MacroTarget::Spell(spell_id)) => Self::of_spell(&sim, slot, spell_id),
            Some(MacroTarget::EquipmentSet(_)) | None => Self::default(),
        })
    }

    fn of_item(sim: &SimState, item_id: u32) -> Self {
        let spell = selected_use_spell(item_id).map(|(spell, _)| spell);
        let uses_reagents = spell.is_some_and(|spell| reagent_casts(sim, spell).is_some());
        // VERIFIED: only Retail tests for a toy that the player has.
        let is_toy = ACTIVE.shares_retail_12_api() && is_owned_toy(sim, item_id);
        let count = if is_toy {
            1
        } else {
            action_item_count(sim, item_id)
        };
        Self {
            consumable: is_ammunition(sim, item_id)
                || last_charge_destroys(item_id)
                || uses_reagents,
            stackable: !is_toy && stacks(sim, item_id),
            count: shown_count(count),
            spell,
        }
    }

    /// A supplied use count stands for the casts that the reagents permit, so its spell is
    /// consumable too.
    fn of_spell(sim: &SimState, slot: u32, spell_id: u32) -> Self {
        let supplied = sim.action_use_counts.get(&slot);
        let casts = supplied
            .filter(|input| input.spell_id == spell_id)
            .map(|input| input.count)
            .or_else(|| reagent_casts(sim, spell_id).map(shown_count));
        Self {
            consumable: casts.is_some(),
            stackable: false,
            count: casts.unwrap_or(0),
            spell: Some(spell_id),
        }
    }

    /// The text of the button. The client also shows a count above 0 of a slot without an item;
    /// here such a count comes from reagents, so the slot is consumable.
    fn text(&self, sim: &SimState, maximum: f64, replacement: &str) -> String {
        if self.consumable || self.stackable {
            return format_display_count(Some(self.count), maximum, replacement);
        }
        let charges =
            read_charge_state(sim, self.spell).and_then(|charge| charge.displayed_count());
        charges.map_or_else(String::new, |charges| charges.to_string())
    }
}

fn shown_count(count: i64) -> u32 {
    u32::try_from(count.max(0)).unwrap_or(u32::MAX)
}

/// The inventory types of ammunition (24) and thrown weapons (25); INFERRED names.
fn is_ammunition(sim: &SimState, item_id: u32) -> bool {
    let types: &[u8] = if ACTIVE.shares_retail_12_api() {
        &[25]
    } else {
        &[24, 25]
    };
    let item = sim.item_info(item_id);
    item.is_some_and(|item| types.contains(&item.inventory_type))
}

fn is_owned_toy(sim: &SimState, item_id: u32) -> bool {
    let mut toys = sim.world.toys.iter();
    toys.any(|toy| toy.item_id == item_id && toy.is_collected)
}

/// The global `GetActionCount` of the original Wrath client.
pub(crate) fn get_action_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = match stack_val(state, 1) {
        Val::Num(slot) if slot >= 0.0 => ActionCount::of_slot(state, slot as u32)?.count,
        _ => 0,
    };
    state.push(Val::Num(f64::from(count)));
    Ok(1)
}

pub(crate) fn is_consumable_action(state: &mut LuaState) -> LuaResult<u32> {
    push_slot_test(state, &action_slot::CONSUMABLE, |count| count.consumable)
}

pub(crate) fn is_stackable_action(state: &mut LuaState) -> LuaResult<u32> {
    push_slot_test(state, &action_slot::STACKABLE, |count| count.stackable)
}

fn push_slot_test(
    state: &mut LuaState,
    query: &SlotQuery,
    test: fn(&ActionCount) -> bool,
) -> LuaResult<u32> {
    let Some(slot) = read_action_slot(state, query)? else {
        return Ok(0);
    };
    let result = test(&ActionCount::of_slot(state, slot)?);
    state.push(Val::Bool(result));
    Ok(1)
}

/// The count or the charges of the items changed: their slots, also those of a macro, are read again.
/// VERIFIED on Retail and Mists (clean room answer 308, C and E).
pub(crate) fn refresh_item_slots(state: &mut LuaState, items: &BTreeSet<u32>) -> LuaResult<()> {
    if items.is_empty() {
        return Ok(());
    }
    for (slot, item_id) in item_slots(state, items)? {
        show_learned_spell(&mut *borrow_state_mut(state)?, slot, item_id);
        let argument = Val::Num(f64::from(slot));
        dispatch_event_now(state, "ACTIONBAR_SLOT_CHANGED", &[argument])?;
    }
    Ok(())
}

fn item_slots(state: &mut LuaState, items: &BTreeSet<u32>) -> LuaResult<Vec<(u32, u32)>> {
    let mut candidates: Vec<u32> = {
        let sim = borrow_state(state)?;
        let macros = sim.action_macros.keys();
        sim.action_collections
            .keys()
            .chain(macros)
            .copied()
            .collect()
    };
    candidates.sort_unstable();
    let mut slots = Vec::new();
    for slot in candidates {
        if let Some(MacroTarget::Item(item_id)) = action_target(state, slot)?
            && items.contains(&item_id)
        {
            slots.push((slot, item_id));
        }
    }
    Ok(slots)
}

/// VERIFIED (answer 308, C): after the last item that is no weapon, the slot changes to the spell
/// that the item teaches, if the player knows it. A macro keeps its slot.
fn show_learned_spell(sim: &mut SimState, slot: u32, item_id: u32) {
    const WEAPON_CLASS: u8 = 2;
    let is_weapon = sim
        .item_info(item_id)
        .is_some_and(|item| item.item_class == Some(WEAPON_CLASS));
    if is_weapon || sim.action_macros.contains_key(&slot) || action_item_count(sim, item_id) > 0 {
        return;
    }
    if let Some(spell_id) = taught_spell(item_id)
        && player_knows_spell(sim, spell_id)
    {
        clear_slot(sim, slot);
        sim.action_bars.insert(slot, spell_id);
    }
}

pub(crate) fn format_display_count(
    quantity: Option<u32>,
    maximum: f64,
    replacement: &str,
) -> String {
    let Some(quantity) = quantity else {
        return String::new();
    };
    if f64::from(quantity) > maximum {
        return replacement.to_owned();
    }
    quantity.to_string()
}
