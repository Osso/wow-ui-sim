//! Host-supplied portrait presentation for the selected quest.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use super::{QuestLogIndexKind, classify_quest_log_index};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::c_api::helpers::read_untainted_signed32_argument;
use crate::client_profile::ACTIVE;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state_mut;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::LuaResult;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use rilua::Val;
use rilua::vm::state::LuaState;

#[derive(Debug, Clone)]
pub struct QuestLogPortrait {
    pub display_id: i32,
    pub text: String,
    pub name: String,
    pub mount_display_id: u32,
    pub model_scene_id: Option<u32>,
}

// R88h82 INFERRED: selected quest or explicit log-index lookup.
// Retail/PTR/Forever QuestLogDocumentation.lua:457–474.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn register(state: &mut LuaState, ns: super::LogNamespace) -> LuaResult<()> {
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(state, ns, "GetQuestLogPortraitGiver", get_portrait)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if ACTIVE.shares_retail_12_api() {
        builder.set_function("SetQuestPortraitGiver", set_portrait)
    } else {
        Ok(builder)
    }
}

fn set_portrait(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    if id <= 0 {
        return Err(rilua::runtime_error("quest ID must be positive"));
    }
    let display_id = Option::<i32>::from_stack(state, 2)?;
    let portrait = display_id
        .map(|display_id| read_portrait(state, display_id))
        .transpose()?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(portrait) = portrait {
        sim.quest_log_entries.portrait_givers.insert(id, portrait);
    } else {
        sim.quest_log_entries.portrait_givers.remove(&id);
    }
    Ok(0)
}

fn read_portrait(state: &LuaState, display_id: i32) -> LuaResult<QuestLogPortrait> {
    if display_id < -1 {
        return Err(rilua::runtime_error("invalid portrait display ID"));
    }
    Ok(QuestLogPortrait {
        display_id,
        text: String::from_stack(state, 3)?,
        name: String::from_stack(state, 4)?,
        mount_display_id: u32::from_stack(state, 5)?,
        model_scene_id: Option::<u32>::from_stack(state, 6)?,
    })
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn lookup(sim: &SimState, log_index: Option<i32>) -> Option<&QuestLogPortrait> {
    let log = &sim.quest_log_entries;
    let id = match log_index {
        Some(index) => match classify_quest_log_index(log, index)? {
            QuestLogIndexKind::Quest(index) => log.entries[index].quest_id,
            QuestLogIndexKind::Header | QuestLogIndexKind::Campaign(_) => return None,
        },
        None => i32::try_from(sim.selected_quest_log_id?).ok()?,
    };
    log.entries
        .iter()
        .any(|entry| entry.quest_id == id)
        .then_some(())?;
    log.portrait_givers.get(&id)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_portrait(state: &mut LuaState) -> LuaResult<u32> {
    let index = if matches!(stack_val(state, 1), Val::Nil) {
        None
    } else {
        Some(read_untainted_signed32_argument(
            state,
            1,
            "GetQuestLogPortraitGiver",
            "questLogIndex",
        )?)
    };
    let portrait = lookup(&*borrow_state(state)?, index).cloned();
    Ok(portrait.map_or(0, |portrait| push_portrait(state, portrait)))
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn get_offer_portrait(state: &mut LuaState) -> LuaResult<u32> {
    let portrait = {
        let sim = borrow_state(state)?;
        sim.pending_quest_offer.as_ref().and_then(|offer| {
            sim.quest_log_entries
                .portrait_givers
                .get(&offer.quest_id)
                .cloned()
        })
    };
    if let Some(portrait) = portrait {
        return Ok(push_portrait(state, portrait));
    }
    // Mainline/QuestFrame.lua:585–591 uses zero to omit the portrait.
    state.push(Val::Num(0.0));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn push_portrait(state: &mut LuaState, portrait: QuestLogPortrait) -> u32 {
    state.push(Val::Num(f64::from(portrait.display_id)));
    let text = create_string(state, &portrait.text);
    state.push(text);
    let name = create_string(state, &portrait.name);
    state.push(name);
    state.push(Val::Num(f64::from(portrait.mount_display_id)));
    state.push(
        portrait
            .model_scene_id
            .map_or(Val::Nil, |id| Val::Num(f64::from(id))),
    );
    5
}

// QuestMapFrame.lua:1008 (Retail), :1059 (Forever). No generated
// declaration for this legacy condition; INFERRED from the visible consumer.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn should_show(state: &mut LuaState) -> LuaResult<u32> {
    let show = lookup(&*borrow_state(state)?, None).is_some_and(|row| row.display_id != 0);
    state.push(Val::Bool(show));
    Ok(1)
}
