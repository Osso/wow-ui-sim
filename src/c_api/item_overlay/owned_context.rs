//! INFERRED: scenario-supplied owned item and pending spell eligibility.
use crate::c_api::item_location::read_numeric_item_slot;
use crate::c_api::item_spell::item_equip::{ensure_identity, identity_at};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Debug, Clone, Default, serde::Deserialize)]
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
    sim.owned_item_context.insert(id, input);
    Ok(0)
}

fn read_context(state: &mut LuaState) -> LuaResult<Option<OwnedItemContext>> {
    let location = stack_val(state, 1);
    let Some(slot) = read_numeric_item_slot(state, location) else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    Ok(identity_at(&sim, slot)
        .and_then(|id| sim.owned_item_context.get(&id))
        .cloned())
}

fn push_flag(
    state: &mut LuaState,
    select: impl FnOnce(OwnedItemContext) -> bool,
) -> LuaResult<u32> {
    let value = read_context(state)?.is_some_and(select);
    state.push(Val::Bool(value));
    Ok(1)
}

fn push_target_flag(
    state: &mut LuaState,
    select: impl FnOnce(OwnedItemContext) -> bool,
) -> LuaResult<u32> {
    let active_spell = borrow_state(state)?.pending_target_spell.spell_id();
    push_flag(state, |record| {
        active_spell.is_some() && active_spell == record.target_spell_id && select(record)
    })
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
project_flag!(matches_enchanting, push_target_flag);
project_flag!(matches_track_jump, push_target_flag);

fn conversion_output_icon(state: &mut LuaState) -> LuaResult<u32> {
    let icon = read_context(state)?.and_then(|record| record.conversion_output_icon);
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
