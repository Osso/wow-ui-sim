//! Ordered, host-supplied campaign headers for the quest-log refresh.

use std::collections::HashSet;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state_mut, create_string, create_table, table_set};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use serde::Deserialize;

// Retail 70783 QuestInfoSharedDocumentation.lua:15.
const CAMPAIGN_CLASSIFICATION: f64 = 2.0;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CampaignHeader {
    pub(super) id: i32,
    pub(super) name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    ui_texture_kit: String,
    #[serde(default)]
    is_war_campaign: bool,
    #[serde(default)]
    uses_normal_quest_icons: bool,
    #[serde(default)]
    is_container_campaign: bool,
    #[serde(default)]
    sort_as_normal_quest: bool,
    #[serde(default)]
    hide_future_chapters: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct CampaignHeaders {
    staged: Vec<CampaignHeader>,
    pub(super) visible: Vec<CampaignHeader>,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::WowForever | ClientProfile::Ptr
    ) {
        return builder.set_function("SetQuestCampaignHeaders", stage_headers);
    }
    Ok(builder)
}

fn stage_headers(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let rows: Vec<CampaignHeader> = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetQuestCampaignHeaders: {error}")))?;
    let mut ids = HashSet::new();
    for row in &rows {
        if row.id <= 0 || row.name.trim().is_empty() || !ids.insert(row.id) {
            return Err(runtime_error(
                "SetQuestCampaignHeaders: expected distinct positive IDs and nonempty names",
            ));
        }
    }
    borrow_state_mut(state)?
        .quest_log_entries
        .campaign_headers
        .staged = rows;
    Ok(0)
}

pub(super) fn update_campaign_headers(state: &mut LuaState) -> LuaResult<u32> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let headers = &mut sim.quest_log_entries.campaign_headers;
        let changed = headers.visible != headers.staged;
        if changed {
            headers.visible.clone_from(&headers.staged);
        }
        changed
    };
    // INFERRED: refresh the original Lua panel after the replacement, not once per row.
    if changed {
        dispatch_event_now(state, "QUEST_LOG_UPDATE", &[])?;
    }
    Ok(0)
}

pub(super) fn write_log_fields(state: &mut LuaState, table: Val, row: &CampaignHeader) {
    let title = create_string(state, &row.name);
    table_set(state, table, "title", title);
    table_set(state, table, "campaignID", Val::Num(row.id.into()));
    table_set(state, table, "headerSortKey", Val::Num(row.id.into()));
    table_set(
        state,
        table,
        "questClassification",
        Val::Num(CAMPAIGN_CLASSIFICATION),
    );
    table_set(state, table, "useMinimalHeader", Val::Bool(true));
    table_set(
        state,
        table,
        "sortAsNormalQuest",
        Val::Bool(row.sort_as_normal_quest),
    );
}

pub(crate) fn build_campaign_info(state: &mut LuaState, row: &CampaignHeader) -> Val {
    let table = create_table(state);
    for (key, value) in [
        ("name", &row.name),
        ("description", &row.description),
        ("uiTextureKit", &row.ui_texture_kit),
    ] {
        let value = create_string(state, value);
        table_set(state, table, key, value);
    }
    for (key, value) in [
        ("isWarCampaign", row.is_war_campaign),
        ("usesNormalQuestIcons", row.uses_normal_quest_icons),
        ("isContainerCampaign", row.is_container_campaign),
        ("sortAsNormalQuest", row.sort_as_normal_quest),
        ("hideFutureChapters", row.hide_future_chapters),
    ] {
        table_set(state, table, key, Val::Bool(value));
    }
    table
}

impl CampaignHeaders {
    pub(crate) fn visible_count(&self) -> usize {
        self.visible.len()
    }

    pub(crate) fn find(&self, id: i32) -> Option<&CampaignHeader> {
        self.visible.iter().find(|row| row.id == id)
    }
}
