//! Host prey selection. No quest choice is synthesized.
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Debug, Default)]
pub struct PreyInputs {
    pub active_quest: Option<u32>,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let quests = super::ensure_namespace(state, "C_QuestLog")?;
    table_set_rust_fn_static(state, quests, "GetActivePreyQuest", active_quest)
}
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetActivePreyQuest", set_active_quest)
}

fn set_active_quest(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = Option::<u32>::from_stack(state, 1)?;
    crate::lua_api::methods::borrow_state_mut(state)?
        .prey_inputs
        .active_quest = id;
    Ok(0)
}

fn active_quest(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: a host selection requires an existing quest-log entry; abandonment
    // cannot expose an obsolete prey ID. No inference from quest title/tag.
    let id = {
        let sim = borrow_state(state)?;
        sim.prey_inputs.active_quest.filter(|id| {
            sim.quest_log_entries
                .entries
                .iter()
                .any(|q| q.quest_id as u32 == *id)
        })
    };
    let Some(id) = id else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}
