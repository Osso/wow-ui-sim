//! Supplied campaign chapter associations.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Host-supplied chapter metadata (INFERRED from WarCampaignDocumentation.lua).
#[derive(Debug, Clone)]
pub struct CampaignChapterInfo {
    pub name: String,
    pub description: String,
    pub reward_quest_id: i32,
}

/// Host-supplied cause of a stalled campaign.
#[derive(Debug, Clone)]
pub struct CampaignFailureReason {
    pub text: String,
    pub quest_id: Option<i32>,
    pub map_id: Option<i32>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_CampaignInfo")?;
    table_set_rust_fn_static(state, ns, "GetChapterIDs", get_chapter_ids)?;
    table_set_rust_fn_static(state, ns, "GetCampaignID", get_campaign_id)?;
    table_set_rust_fn_static(state, ns, "GetCampaignInfo", get_campaign_info)?;
    table_set_rust_fn_static(state, ns, "GetState", get_state)?;
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        table_set_rust_fn_static(state, ns, "GetCampaignChapterInfo", get_chapter_info)?;
        table_set_rust_fn_static(state, ns, "GetCurrentChapterID", get_current_chapter_id)?;
        table_set_rust_fn_static(state, ns, "GetFailureReason", get_failure_reason)?;
    }
    Ok(())
}

fn get_chapter_ids(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let chapters = borrow_state(state)?
        .quest_log_entries
        .campaign_chapter_ids
        .get(&id)
        .cloned();
    let Some(chapters) = chapters else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let result = create_table(state);
    for (index, chapter) in chapters.iter().enumerate() {
        super::helpers::set_table_array(
            state,
            result,
            (index + 1) as i64,
            Val::Num(f64::from(*chapter)),
        );
    }
    state.push(result);
    Ok(1)
}

fn get_campaign_id(state: &mut LuaState) -> LuaResult<u32> {
    let quest = i32::from_stack(state, 1)?;
    let id = borrow_state(state)?
        .quest_log_entries
        .campaign_ids
        .get(&quest)
        .copied()
        .unwrap_or(0);
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

fn get_campaign_info(state: &mut LuaState) -> LuaResult<u32> {
    use super::c_quest_log::campaign_headers::build_campaign_info;

    let campaign_id = i32::from_stack(state, 1)?;
    // Associations alone do not establish a metadata record.
    let row = borrow_state(state)?
        .quest_log_entries
        .campaign_headers
        .find(campaign_id)
        .cloned();
    let info = row.map_or(Val::Nil, |row| build_campaign_info(state, &row));
    state.push(info);
    Ok(1)
}

fn get_state(state: &mut LuaState) -> LuaResult<u32> {
    let _campaign_id = i32::from_stack(state, 1)?;
    // Without Campaign rows and condition inputs, every query is a data miss.
    state.push(Val::Num(0.0));
    Ok(1)
}

// Retail and Forever WarCampaignDocumentation.lua:20, 80, 95, 157–177.
fn get_chapter_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let info = borrow_state(state)?
        .quest_log_entries
        .campaign_chapters
        .get(&id)
        .cloned();
    let Some(info) = info else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let result = create_table(state);
    let name = create_string(state, &info.name);
    let description = create_string(state, &info.description);
    table_set(state, result, "name", name);
    table_set(state, result, "description", description);
    table_set(
        state,
        result,
        "rewardQuestID",
        Val::Num(f64::from(info.reward_quest_id)),
    );
    state.push(result);
    Ok(1)
}

fn get_current_chapter_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let chapter = borrow_state(state)?
        .quest_log_entries
        .current_campaign_chapters
        .get(&id)
        .copied();
    state.push(chapter.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn get_failure_reason(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let reason = borrow_state(state)?
        .quest_log_entries
        .campaign_failures
        .get(&id)
        .cloned();
    let Some(reason) = reason else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let result = create_table(state);
    let text = create_string(state, &reason.text);
    table_set(state, result, "text", text);
    if let Some(id) = reason.quest_id {
        table_set(state, result, "questID", Val::Num(f64::from(id)));
    }
    if let Some(id) = reason.map_id {
        table_set(state, result, "mapID", Val::Num(f64::from(id)));
    }
    state.push(result);
    Ok(1)
}
