//! INFERRED (R88h122): quest classifications supplied by the host, independent
//! of log membership. The original map offers and quest tooltip use these fields.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct QuestOfferClassification {
    quest_type: Option<i32>,
    trivial: bool,
    ignores_account_completed_filtering: bool,
    contains_first_time_rep_bonus: bool,
    display_time_remaining: bool,
    #[cfg(feature = "client-wowforever")]
    pub(crate) from_adventure_map: bool,
    #[cfg(feature = "client-wowforever")]
    pub(crate) from_area_trigger: bool,
    #[cfg(feature = "client-wowforever")]
    pub(crate) auto_accept: bool,
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        ("GetQuestType", quest_type as rilua::vm::closure::RustFn),
        ("IsQuestTrivial", is_trivial),
        (
            "QuestIgnoresAccountCompletedFiltering",
            ignores_account_filter,
        ),
        (
            "QuestContainsFirstTimeRepBonusForPlayer",
            contains_first_time_rep_bonus,
        ),
        ("ShouldDisplayTimeRemaining", display_time_remaining),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetQuestOfferClassification", set_classification)
}

fn set_classification(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    if id <= 0 {
        return Err(runtime_error(
            "SetQuestOfferClassification: expected positive quest ID",
        ));
    }
    let json = String::from_stack(state, 2)?;
    let classification = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetQuestOfferClassification: {error}")))?;
    borrow_state_mut(state)?
        .quest_log_entries
        .offer_classifications
        .insert(id, classification);
    Ok(0)
}

fn query(
    state: &mut LuaState,
    field: impl FnOnce(QuestOfferClassification) -> Val,
) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let classification = borrow_state(state)?
        .quest_log_entries
        .offer_classifications
        .get(&id)
        .cloned()
        .unwrap_or_default();
    state.push(field(classification));
    Ok(1)
}

fn quest_type(state: &mut LuaState) -> LuaResult<u32> {
    query(state, |row| {
        row.quest_type
            .map_or(Val::Nil, |id| Val::Num(f64::from(id)))
    })
}

fn is_trivial(state: &mut LuaState) -> LuaResult<u32> {
    query(state, |row| Val::Bool(row.trivial))
}

fn ignores_account_filter(state: &mut LuaState) -> LuaResult<u32> {
    query(state, |row| {
        Val::Bool(row.ignores_account_completed_filtering)
    })
}

fn contains_first_time_rep_bonus(state: &mut LuaState) -> LuaResult<u32> {
    query(state, |row| Val::Bool(row.contains_first_time_rep_bonus))
}

fn display_time_remaining(state: &mut LuaState) -> LuaResult<u32> {
    query(state, |row| Val::Bool(row.display_time_remaining))
}

#[test]
fn quest_offer_classifications_are_independent() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetQuestOfferClassification(990011, '{"questType":1,"trivial":true,"containsFirstTimeRepBonus":true}')
        A_Admin.SetQuestOfferClassification(990012, '{"questType":2,"ignoresAccountCompletedFiltering":true,"displayTimeRemaining":true}')
        assert(C_QuestLog.GetQuestType(990011) == 1 and C_QuestLog.GetQuestType(990012) == 2)
        assert(C_QuestLog.GetQuestType(990013) == nil)
        assert(C_QuestLog.IsQuestTrivial(990011) and not C_QuestLog.IsQuestTrivial(990012))
        assert(not C_QuestLog.QuestIgnoresAccountCompletedFiltering(990011) and C_QuestLog.QuestIgnoresAccountCompletedFiltering(990012))
        assert(C_QuestLog.QuestContainsFirstTimeRepBonusForPlayer(990011) and not C_QuestLog.QuestContainsFirstTimeRepBonusForPlayer(990012))
        assert(not C_QuestLog.ShouldDisplayTimeRemaining(990011) and C_QuestLog.ShouldDisplayTimeRemaining(990012))
    "#).unwrap();
}
