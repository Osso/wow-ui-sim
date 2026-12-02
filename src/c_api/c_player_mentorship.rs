//! Retail mentorship criteria and player observations (R88h136).

use super::helpers::set_table_array;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
use crate::lua_bridge::{FromStack, IntoStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Mentorship {
    level: Option<u32>,
    required_achievements: Vec<u32>,
    optional_achievements: Vec<u32>,
    optional_completion_count: u32,
    newcomer: bool,
    restricted: bool,
    status: u32,
}

impl Default for Mentorship {
    fn default() -> Self {
        Self {
            level: None,
            required_achievements: Vec::new(),
            optional_achievements: Vec::new(),
            optional_completion_count: 0,
            newcomer: false,
            restricted: true,
            status: 0,
        }
    }
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_PlayerMentorship")?;
    table_set_rust_fn_static(state, namespace, "GetMentorLevelRequirement", mentor_level)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetMentorRequirements",
        mentor_requirements,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsActivePlayerConsideredNewcomer",
        is_newcomer,
    )?;
    table_set_rust_fn_static(state, namespace, "IsMentorRestricted", is_restricted)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetPlayerMentorship", supply_mentorship)
}

fn supply_mentorship(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let input: Mentorship = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid mentorship observation: {error}")))?;
    if input.status > 2 {
        return Err(runtime_error("invalid PlayerMentorshipStatus"));
    }
    if input.optional_completion_count as usize > input.optional_achievements.len() {
        return Err(runtime_error(
            "optional mentor completion count exceeds the list length",
        ));
    }
    borrow_state_mut(state)?.world.mentorship = input;
    Ok(0)
}

fn mentor_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = borrow_state(state)?.world.mentorship.level;
    level.into_stack(state)
}

fn mentor_requirements(state: &mut LuaState) -> LuaResult<u32> {
    let requirements = borrow_state(state)?.world.mentorship.clone();
    push_achievement_ids(state, &requirements.required_achievements);
    push_achievement_ids(state, &requirements.optional_achievements);
    state.push(Val::Num(f64::from(requirements.optional_completion_count)));
    Ok(3)
}

fn push_achievement_ids(state: &mut LuaState, ids: &[u32]) {
    let array = create_table(state);
    state.push(array);
    for (index, &id) in ids.iter().enumerate() {
        set_table_array(state, array, index as i64 + 1, Val::Num(f64::from(id)));
    }
}

fn is_newcomer(state: &mut LuaState) -> LuaResult<u32> {
    let newcomer = borrow_state(state)?.world.mentorship.newcomer;
    newcomer.into_stack(state)
}

fn is_restricted(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = borrow_state(state)?.world.mentorship.restricted;
    restricted.into_stack(state)
}
