//! INFERRED: scenario-supplied owned item and pending spell eligibility.
use std::collections::HashSet;

use crate::c_api::item_location::{ItemSlot, read_numeric_item_slot};
use crate::c_api::item_spell::item_equip::{ensure_identity, identity_at};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnedItemContext {
    can_scrap: bool,
    can_view_powers: bool,
    corrupted: bool,
    corruption_related: bool,
    corruption_resistant: bool,
    conversion_output_icon: Option<u32>,
    target_spell_id: Option<i32>,
    matches_bonus_tree: bool,
    matches_enchanting: bool,
    matches_track_jump: bool,
    #[serde(skip)]
    item_condition_spells: HashSet<i32>,
}

impl OwnedItemContext {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) fn set_spell_item_condition(&mut self, spell_id: i32, matches: bool) {
        if matches {
            self.item_condition_spells.insert(spell_id);
        } else {
            self.item_condition_spells.remove(&spell_id);
        }
    }

    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    pub(crate) fn matches_spell_item_condition(&self, spell_id: i32) -> bool {
        self.item_condition_spells.contains(&spell_id)
    }
}

pub(super) fn register(state: &mut LuaState, item: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        ("CanScrapItem", can_scrap as rilua::RustFn),
        ("CanViewItemPowers", can_view_powers),
        ("DoesItemMatchBonusTreeReplacement", matches_bonus_tree),
        ("DoesItemMatchTargetEnchantingSpell", matches_enchanting),
        ("DoesItemMatchTrackJump", matches_track_jump),
        ("IsItemCorrupted", corrupted),
        ("IsItemCorruptionRelated", corruption_related),
        ("IsItemCorruptionResistant", corruption_resistant),
        ("GetItemConversionOutputIcon", conversion_output_icon),
        ("IsItemSpecificToPlayerClass", class_specific),
    ] {
        table_set_rust_fn_static(state, item, name, function)?;
    }
    Ok(())
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetOwnedItemContext", supply_context)
}

fn supply_context(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_numeric_item_slot(state, stack_val(state, 1))
        .ok_or_else(|| runtime_error("SetOwnedItemContext: expected an occupied item location"))?;
    let input: OwnedItemContext = serde_json::from_str(&String::from_stack(state, 2)?)
        .map_err(|err| runtime_error(format!("SetOwnedItemContext: {err}")))?;
    let mut sim = borrow_state_mut(state)?;
    let id = ensure_identity(&mut sim, slot)
        .ok_or_else(|| runtime_error("SetOwnedItemContext: expected an occupied item location"))?;
    let context = sim.owned_item_context.entry(id).or_default();
    *context = OwnedItemContext {
        item_condition_spells: std::mem::take(&mut context.item_condition_spells),
        ..input
    };
    Ok(0)
}

fn context_at(sim: &SimState, slot: ItemSlot) -> Option<&OwnedItemContext> {
    identity_at(sim, slot).and_then(|id| sim.owned_item_context.get(&id))
}

pub(crate) fn matches_target_spell(
    sim: &SimState,
    slot: ItemSlot,
    spell_id: Option<i32>,
    select: impl FnOnce(&OwnedItemContext, i32) -> bool,
) -> bool {
    spell_id
        .zip(context_at(sim, slot))
        .is_some_and(|(spell, context)| select(context, spell))
}

fn project_context<T>(
    state: &mut LuaState,
    project: impl FnOnce(&SimState, ItemSlot) -> T,
) -> LuaResult<Option<T>> {
    let location = stack_val(state, 1);
    let Some(slot) = read_numeric_item_slot(state, location) else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    Ok(Some(project(&sim, slot)))
}

fn push_flag(
    state: &mut LuaState,
    select: impl FnOnce(&OwnedItemContext) -> bool,
) -> LuaResult<u32> {
    let value = project_context(state, |sim, slot| context_at(sim, slot).is_some_and(select))?;
    state.push(Val::Bool(value.unwrap_or(false)));
    Ok(1)
}

fn push_target_flag(
    state: &mut LuaState,
    select: impl FnOnce(&OwnedItemContext) -> bool,
) -> LuaResult<u32> {
    let value = project_context(state, |sim, slot| {
        let spell_id = sim.pending_target_spell.spell_id();
        matches_target_spell(sim, slot, spell_id, |context, spell| {
            context.target_spell_id == Some(spell) && select(context)
        })
    })?;
    state.push(Val::Bool(value.unwrap_or(false)));
    Ok(1)
}

macro_rules! project_flag {
    ($name:ident, $project:ident) => {
        fn $name(state: &mut LuaState) -> LuaResult<u32> {
            $project(state, |record| record.$name)
        }
    };
}
project_flag!(can_scrap, push_flag);
project_flag!(can_view_powers, push_flag);
project_flag!(corrupted, push_flag);
project_flag!(corruption_related, push_flag);
project_flag!(corruption_resistant, push_flag);
project_flag!(matches_bonus_tree, push_target_flag);
project_flag!(matches_track_jump, push_target_flag);

/// INFERRED: an item fits an enchanting spell by its class, subclass and slot. A supplied answer counts too.
fn matches_enchanting(state: &mut LuaState) -> LuaResult<u32> {
    let fits = project_context(state, |sim, slot| {
        let spell = sim.pending_target_spell.enchanting_spell();
        spell.zip(slot.item_id(sim)).is_some_and(|(spell, item)| {
            crate::spell_requirements::item_fits_spell(sim, spell, item)
        })
    })?;
    if fits == Some(true) {
        state.push(Val::Bool(true));
        return Ok(1);
    }
    push_target_flag(state, |record| record.matches_enchanting)
}

fn conversion_output_icon(state: &mut LuaState) -> LuaResult<u32> {
    let icon = project_context(state, |sim, slot| {
        context_at(sim, slot).and_then(|record| record.conversion_output_icon)
    })?
    .flatten();
    state.push(icon.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

// INFERRED: an item restricted to exactly the player's class is class specific.
fn class_specific(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let item = crate::c_api::item_spell::parse_item_id_key(state, value);
    let class = borrow_state(state)?.player.class_index;
    let mask = u32::try_from(class - 1)
        .ok()
        .and_then(|shift| 1_i32.checked_shl(shift));
    let rows = sim_data::item_spec_inputs::ITEMS;
    let specific = item
        .and_then(|id| rows.binary_search_by_key(&id, |row| row.0).ok())
        .is_some_and(|index| mask == Some(rows[index].4));
    state.push(Val::Bool(specific));
    Ok(1)
}
