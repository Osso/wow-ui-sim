//! Forever and PTR player-link names and tutorial-start choice submissions.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) const SURNAME_SEPARATOR: &str = " ";
pub(super) const LINK_SEPARATOR: &str = "-";

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Forever NameUtilDocumentation.lua:11 and TutorialDocumentation.lua:28.
    let names = super::ensure_namespace(state, "C_NameUtil")?;
    table_set_rust_fn_static(
        state,
        names,
        "ReplaceSurnameSeparatorWithLinkSeparator",
        link_name,
    )?;
    let tutorial = super::ensure_namespace(state, "C_Tutorial")?;
    table_set_rust_fn_static(
        state,
        tutorial,
        "SendTutorialStartButtonTelem",
        submit_tutorial_choice,
    )
}

fn link_name(state: &mut LuaState) -> LuaResult<u32> {
    let full_name = String::from_stack(state, 1)?;
    let link_name = full_name.replacen(SURNAME_SEPARATOR, LINK_SEPARATOR, 1);
    let value = create_string(state, &link_name);
    state.push(value);
    Ok(1)
}

fn submit_tutorial_choice(state: &mut LuaState) -> LuaResult<u32> {
    let skip = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.tutorial_start_choices.push(skip);
    Ok(0)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("GetTutorialStartChoices", tutorial_choices)
}

fn tutorial_choices(state: &mut LuaState) -> LuaResult<u32> {
    let choices = borrow_state(state)?.tutorial_start_choices.clone();
    let result = create_table(state);
    for (index, skip) in choices.into_iter().enumerate() {
        super::helpers::set_table_array(state, result, index as i64 + 1, Val::Bool(skip));
    }
    state.push(result);
    Ok(1)
}
