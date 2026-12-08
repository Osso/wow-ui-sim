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
    from_adventure_map: bool,
    auto_accept: bool,
    from_area_trigger: bool,
    portrait_display_id: u32,
    portrait_text: String,
    portrait_name: String,
    portrait_mount: Option<u32>,
    portrait_model_scene_id: Option<u32>,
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
    register_offer_dialog_globals(state)
}

fn register_offer_dialog_globals(state: &mut LuaState) -> LuaResult<()> {
    // Retail QuestFrame.lua:40–53 and Forever :42–55 read the current offer.
    // R88h132 verifies the native adventure-map flag; other values are supplied.
    for (name, handler) in [
        (
            "QuestIsFromAdventureMap",
            from_adventure_map as rilua::RustFn,
        ),
        ("QuestGetAutoAccept", auto_accept),
        ("QuestIsFromAreaTrigger", from_area_trigger),
    ] {
        table_set_rust_fn_static(state, state.global, name, handler)?;
    }
    if cfg!(feature = "client-retail") {
        table_set_rust_fn_static(state, state.global, "QuestFlagsPVP", pvp_offer)?;
        table_set_rust_fn_static(
            state,
            state.global,
            "GetQuestPortraitGiver",
            read_giver_portrait,
        )?;
    }
    Ok(())
}

fn active_offer_flag(
    state: &mut LuaState,
    field: impl FnOnce(&QuestOfferClassification) -> bool,
) -> LuaResult<u32> {
    let value = {
        let sim = borrow_state(state)?;
        sim.pending_quest_offer
            .as_ref()
            .and_then(|offer| {
                sim.quest_log_entries
                    .offer_classifications
                    .get(&offer.quest_id)
            })
            .is_some_and(field)
    };
    state.push(Val::Bool(value));
    Ok(1)
}

fn read_giver_portrait(state: &mut LuaState) -> LuaResult<u32> {
    // QuestFrame.lua:560–565 consumes zero display ID as absent portrait.
    let row = {
        let sim = borrow_state(state)?;
        sim.pending_quest_offer
            .as_ref()
            .and_then(|offer| {
                sim.quest_log_entries
                    .offer_classifications
                    .get(&offer.quest_id)
            })
            .cloned()
            .unwrap_or_default()
    };
    let text = crate::lua_api::methods::create_string(state, &row.portrait_text);
    let name = crate::lua_api::methods::create_string(state, &row.portrait_name);
    state.push(Val::Num(f64::from(row.portrait_display_id)));
    state.push(text);
    state.push(name);
    for id in [row.portrait_mount, row.portrait_model_scene_id] {
        state.push(id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    }
    Ok(5)
}

fn from_adventure_map(state: &mut LuaState) -> LuaResult<u32> {
    active_offer_flag(state, |row| row.from_adventure_map)
}

fn auto_accept(state: &mut LuaState) -> LuaResult<u32> {
    active_offer_flag(state, |row| row.auto_accept)
}

fn from_area_trigger(state: &mut LuaState) -> LuaResult<u32> {
    active_offer_flag(state, |row| row.from_area_trigger)
}

// VERIFIED (R88h223): one Boolean, with a local player and a clear player gate.
fn pvp_offer(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (R88h223): bit 13 of the current quest-flags word.
    const QUEST_FLAG_PVP: u32 = 8192;
    let value = {
        let sim = borrow_state(state)?;
        // INFERRED: project the current offer from the supplied quest-record flags.
        let flags = sim.pending_quest_offer.as_ref().and_then(|offer| {
            sim.quest_log_entries
                .abandon_record_flags
                .get(&offer.quest_id)
        });
        let gate_open = sim.player.present && !sim.player.quest_pvp_gate_blocked;
        gate_open && flags.is_some_and(|flags| flags & QUEST_FLAG_PVP != 0)
    };
    state.push(Val::Bool(value));
    Ok(1)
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
