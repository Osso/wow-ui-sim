//! The Knowledge Base of the Wrath help window. It is a service of Blizzard, so the simulator has no
//! article: each load request ends with its failure event, and the window shows its own error text.

use super::{Aliases, Functions, flag};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::timer_layout::defer_rust_event;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) const FUNCTIONS: Functions = &[
    ("KBSetup_BeginLoading", begin_setup),
    ("KBSetup_IsLoaded", is_loaded),
    ("KBSetup_GetArticleHeaderCount", count),
    ("KBSetup_GetArticleHeaderData", no_data),
    ("KBSetup_GetTotalArticleCount", count),
    ("KBSetup_GetCategoryCount", count),
    ("KBSetup_GetCategoryData", no_data),
    ("KBSetup_GetSubCategoryCount", count),
    ("KBSetup_GetSubCategoryData", no_data),
    ("KBQuery_BeginLoading", begin_query),
    ("KBQuery_GetArticleHeaderCount", count),
    ("KBQuery_GetArticleHeaderData", no_data),
    ("KBQuery_GetTotalArticleCount", count),
    ("KBArticle_BeginLoading", begin_article),
    ("KBArticle_GetData", no_data),
    ("KBSystem_GetMOTD", no_text),
    ("KBSystem_GetServerNotice", no_text),
    // The help window sends the kind of a lag report; no service receives it.
    ("GMReportLag", no_data),
];
pub(super) const ALIASES: Aliases = &[];

fn begin_setup(state: &mut LuaState) -> LuaResult<u32> {
    defer_rust_event(state, fail_setup, "KNOWLEDGE_BASE_SETUP_LOAD_FAILURE")?;
    Ok(0)
}

fn fail_setup(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "KNOWLEDGE_BASE_SETUP_LOAD_FAILURE", &[])?;
    Ok(0)
}

fn begin_query(state: &mut LuaState) -> LuaResult<u32> {
    defer_rust_event(state, fail_query, "KNOWLEDGE_BASE_QUERY_LOAD_FAILURE")?;
    Ok(0)
}

fn fail_query(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "KNOWLEDGE_BASE_QUERY_LOAD_FAILURE", &[])?;
    Ok(0)
}

fn begin_article(state: &mut LuaState) -> LuaResult<u32> {
    defer_rust_event(state, fail_article, "KNOWLEDGE_BASE_ARTICLE_LOAD_FAILURE")?;
    Ok(0)
}

fn fail_article(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "KNOWLEDGE_BASE_ARTICLE_LOAD_FAILURE", &[])?;
    Ok(0)
}

fn is_loaded(state: &mut LuaState) -> LuaResult<u32> {
    state.push(flag(false));
    Ok(1)
}

fn count(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

fn no_text(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    Ok(1)
}

fn no_data(_: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}
