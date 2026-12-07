//! Supplied deadly-debuff warning records, separate from the aura instances that use them.
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Clone, Debug)]
pub struct DeadlyDebuffInfo {
    warning_text: String,
    priority: f64,
    critical_time_remaining_ms: Option<f64>,
    critical_stacks: Option<f64>,
    sound_kit_id: Option<u32>,
    condition_met: bool,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Forever SpellDocumentation.lua:106,1162; Retail :82 (same record).
    let ns = super::ensure_namespace(state, "C_Spell")?;
    table_set_rust_fn_static(state, ns, "GetDeadlyDebuffInfo", deadly_debuff_info)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetDeadlyDebuffInfo", supply_deadly_debuff_info)
}

fn supply_deadly_debuff_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let info = DeadlyDebuffInfo {
        warning_text: String::from_stack(state, 2)?,
        priority: f64::from_stack(state, 3)?,
        critical_time_remaining_ms: Option::from_stack(state, 4)?,
        critical_stacks: Option::from_stack(state, 5)?,
        sound_kit_id: Option::from_stack(state, 6)?,
        condition_met: Option::from_stack(state, 7)?.unwrap_or(true),
    };
    borrow_state_mut(state)?.deadly_debuff_info.insert(id, info);
    Ok(0)
}

fn deadly_debuff_info(state: &mut LuaState) -> LuaResult<u32> {
    let id =
        super::c_spell::read_public_spell_identifier_at(state, 1, "C_Spell.GetDeadlyDebuffInfo")?;
    let Some(info) = find_warning(state, id)? else {
        return Ok(0);
    };
    let row = create_table(state);
    let warning = create_string(state, &info.warning_text);
    table_set(state, row, "warningText", warning);
    table_set(state, row, "priority", Val::Num(info.priority));
    for (key, number) in [
        (
            "criticalTimeRemainingMs",
            positive_threshold(info.critical_time_remaining_ms),
        ),
        ("criticalStacks", positive_threshold(info.critical_stacks)),
        ("soundKitID", info.sound_kit_id.map(f64::from)),
    ] {
        if let Some(number) = number {
            table_set(state, row, key, Val::Num(number));
        }
    }
    state.push(row);
    Ok(1)
}

fn find_warning(state: &LuaState, id: Option<u32>) -> LuaResult<Option<DeadlyDebuffInfo>> {
    let sim = borrow_state(state)?;
    if !sim.player.present {
        return Ok(None);
    }
    let row = id.and_then(|id| sim.deadly_debuff_info.get(&id));
    Ok(row.filter(|row| row.condition_met).cloned())
}

fn positive_threshold(value: Option<f64>) -> Option<f64> {
    value.filter(|number| *number > 0.0)
}
