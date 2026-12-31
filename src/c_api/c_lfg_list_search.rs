//! C_LFGList search lifecycle and per-result metadata.
use crate::lua_api::SimState;
use crate::lua_api::globals::lfg_list::{
    defer_lfg_event_with_id, fire_event_with_args, fire_lfg_application_events,
    fire_search_result_updated,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_api::timer_layout;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn search(state: &mut LuaState) -> LuaResult<u32> {
    let category = i32::from_stack(state, 1)?;
    let filters = Option::<u32>::from_stack(state, 2)?.unwrap_or_default();
    retain_pending_searches(state)?;
    let ids = select_search_ids(&*borrow_state(state)?, category, filters);
    borrow_state_mut(state)?.lfg_search_result_ids = ids;
    let id = defer_lfg_event_with_id(
        state,
        dispatch_search_results,
        "C_LFGList.SearchResultsReady",
    )?;
    borrow_state_mut(state)?.lfg_search_timer_ids.push(id);
    Ok(0)
}

fn retain_pending_searches(state: &mut LuaState) -> LuaResult<()> {
    let pending = std::mem::take(&mut borrow_state_mut(state)?.lfg_search_timer_ids);
    let pending = pending
        .into_iter()
        .filter(|id| !matches!(timer_layout::get_timer_callback(state, *id), Val::Nil))
        .collect();
    borrow_state_mut(state)?.lfg_search_timer_ids = pending;
    Ok(())
}

// INFERRED: join listings with supplied activity categories and apply the
// same activity-filter intersection as GetAvailableActivities (R88h107).
fn select_search_ids(sim: &SimState, category: i32, filters: u32) -> Vec<u32> {
    let allowed_activities: std::collections::HashSet<_> = sim
        .lfg_activities
        .iter()
        .filter(|activity| activity.category_id == category)
        .filter(|activity| filters == 0 || activity.filters & filters != 0)
        .map(|activity| activity.activity_id)
        .collect();
    sim.world
        .premade_listings
        .iter()
        .filter(|listing| allowed_activities.contains(&listing.activity_id))
        .filter(|listing| {
            sim.lfg_search_text_filter
                .is_none_or(|filter| filter.matches(listing))
        })
        .map(|listing| listing.search_result_id)
        .collect()
}

fn dispatch_search_results(state: &mut LuaState) -> LuaResult<u32> {
    fire_event_with_args(state, "LFG_LIST_SEARCH_RESULTS_RECEIVED", Vec::new())?;
    Ok(0)
}

pub(crate) fn clear_search_results(state: &mut LuaState) -> LuaResult<u32> {
    let ids = {
        let mut sim = borrow_state_mut(state)?;
        sim.lfg_search_result_ids.clear();
        let ids = std::mem::take(&mut sim.lfg_search_timer_ids);
        sim.rilua_timers.retain(|timer| !ids.contains(&timer.id));
        ids
    };
    for id in ids {
        timer_layout::remove_timer_callback(state, id);
    }
    Ok(0)
}

/// An open application to a listing that is now full or delisted is declined too (INFERRED).
pub(crate) fn notify_listing_changed(state: &mut LuaState, result_id: u32) -> LuaResult<()> {
    if answer_application(state, result_id)? {
        return Ok(());
    }
    let is_result = borrow_state(state)?
        .lfg_search_result_ids
        .contains(&result_id);
    if is_result {
        fire_search_result_updated(state, result_id)?;
    }
    Ok(())
}

/// The simulated server answers an open application. False if its status does not change.
pub(crate) fn answer_application(state: &mut LuaState, result_id: u32) -> LuaResult<bool> {
    let answer = settle_application(&mut *borrow_state_mut(state)?, result_id);
    let Some((name, (new, old))) = answer else {
        return Ok(false);
    };
    fire_lfg_application_events(state, result_id, &name, [new, &old])?;
    Ok(true)
}

/// The name of the listing, the new status and the old status.
fn settle_application(
    sim: &mut SimState,
    result_id: u32,
) -> Option<(String, (&'static str, String))> {
    let mut listings = sim.world.premade_listings.iter();
    let listing = listings.find(|listing| listing.search_result_id == result_id)?;
    let status = listing.refusal().unwrap_or("applied");
    let mut applications = sim.lfg_applications.iter_mut();
    let application = applications.find(|entry| {
        entry.search_result_id == result_id && matches!(entry.status.as_str(), "none" | "applied")
    })?;
    if application.status == status {
        return None;
    }
    application.pending_status = None;
    let old = std::mem::replace(&mut application.status, status.into());
    Some((listing.name.clone(), (status, old)))
}

#[derive(Debug, Clone, Default)]
pub struct SearchMetadata {
    pub has_self: bool,
    pub quest_id: Option<u32>,
    pub scenario_id: Option<u32>,
    pub bnet_friends: Vec<String>,
    pub character_friends: Vec<String>,
    pub guild_mates: Vec<String>,
    pub defeated_encounters: Vec<String>,
    pub overall_dungeon_score: Option<f64>,
    pub best_dungeon_score: Option<DungeonScore>,
    pub dungeon_scores: Vec<DungeonScore>,
    pub pvp_ratings: Vec<PvpRating>,
}

#[derive(Debug, Clone, Copy)]
pub enum SearchTextFilter {
    Activity(u32),
    Quest(u32),
    Scenario(u32),
}

pub(crate) fn clear_search_text_fields(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.lfg_search_text_filter = None;
    if let Some(id) = find_search_editbox(state)? {
        crate::lua_api::frame::methods::text_attribute_event::set_frame_text_value(
            state,
            id,
            Some(String::new()),
            false,
        )?;
        // INFERRED (R88h105): a native clear refreshes the registered box's
        // text notification even when empty, allowing its original handler to
        // hide autocomplete. Delivery uses the existing editbox update pass.
        if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(id) {
            frame.mark_editbox_text_changed(Some(false));
        }
    }
    Ok(0)
}

fn find_search_editbox(state: &LuaState) -> LuaResult<Option<u64>> {
    const SEARCH_REFERENCE: &str = "LFGListSearchBox";
    let sim = borrow_state(state)?;
    let id = sim.widgets.iter_editbox_ids().find(|id| {
        sim.widgets.get(*id).is_some_and(|frame| {
            frame.editbox_secure_reference_key.as_deref() == Some(SEARCH_REFERENCE)
        })
    });
    Ok(id)
}

pub(crate) fn set_search_to_activity(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?.lfg_search_text_filter = Some(SearchTextFilter::Activity(id));
    Ok(0)
}

pub(crate) fn set_search_to_quest(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?.lfg_search_text_filter = Some(SearchTextFilter::Quest(id));
    Ok(0)
}

impl SearchTextFilter {
    pub fn matches(self, listing: &crate::lua_api::state_types::PremadeListing) -> bool {
        match self {
            Self::Activity(id) => listing.activity_id == id,
            Self::Quest(id) => listing.metadata.quest_id == Some(id),
            Self::Scenario(id) => listing.metadata.scenario_id == Some(id),
        }
    }
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DungeonScore {
    pub map_score: f64,
    pub map_name: String,
    pub best_run_level: i32,
    pub finished_success: bool,
    pub best_run_duration_ms: f64,
    pub best_level_increment: i32,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PvpRating {
    pub bracket: i32,
    pub rating: i32,
    pub activity_name: String,
    pub tier: i32,
}

pub(crate) fn publish(state: &mut LuaState, info: Val, metadata: &SearchMetadata) {
    table_set(state, info, "hasSelf", Val::Bool(metadata.has_self));
    if let Some(score) = metadata.overall_dungeon_score {
        table_set(state, info, "leaderOverallDungeonScore", Val::Num(score));
    }
    if let Some(score) = &metadata.best_dungeon_score {
        let best = create_table(state);
        table_set(state, info, "leaderBestDungeonScoreInfo", best);
        set_dungeon_score(state, best, score);
    }
    publish_dungeon_scores(state, info, &metadata.dungeon_scores);
    publish_pvp_ratings(state, info, &metadata.pvp_ratings);
}

fn publish_dungeon_scores(state: &mut LuaState, info: Val, scores: &[DungeonScore]) {
    let dungeons = create_table(state);
    table_set(state, info, "leaderDungeonScoreInfo", dungeons);
    for (index, score) in scores.iter().enumerate() {
        let row = create_table(state);
        super::helpers::set_table_array(state, dungeons, index as i64 + 1, row);
        set_dungeon_score(state, row, score);
    }
}

pub(crate) fn set_dungeon_score(state: &mut LuaState, row: Val, score: &DungeonScore) {
    for (key, value) in [
        ("mapScore", score.map_score),
        ("bestRunLevel", f64::from(score.best_run_level)),
        ("bestRunDurationMs", score.best_run_duration_ms),
        ("bestLevelIncrement", f64::from(score.best_level_increment)),
    ] {
        table_set(state, row, key, Val::Num(value));
    }
    let name = create_string(state, &score.map_name);
    table_set(state, row, "mapName", name);
    table_set(
        state,
        row,
        "finishedSuccess",
        Val::Bool(score.finished_success),
    );
}

fn publish_pvp_ratings(state: &mut LuaState, info: Val, ratings_info: &[PvpRating]) {
    let ratings = create_table(state);
    table_set(state, info, "leaderPvpRatingInfo", ratings);
    for (index, rating) in ratings_info.iter().enumerate() {
        let row = create_table(state);
        super::helpers::set_table_array(state, ratings, index as i64 + 1, row);
        set_pvp_rating(state, row, rating);
    }
}

pub(crate) fn set_pvp_rating(state: &mut LuaState, row: Val, rating: &PvpRating) {
    for (key, value) in [
        ("bracket", rating.bracket),
        ("rating", rating.rating),
        ("tier", rating.tier),
    ] {
        table_set(state, row, key, Val::Num(f64::from(value)));
    }
    let name = create_string(state, &rating.activity_name);
    table_set(state, row, "activityName", name);
}

// Retail original LFGList.lua:4573 treats a missing quest association as nil.
#[cfg(group_finder_api)]
pub(crate) fn activity_for_quest(state: &mut LuaState) -> LuaResult<u32> {
    let quest = i32::from_stack(state, 1)?;
    let id = borrow_state(state)?
        .quest_log_entries
        .activity_by_quest
        .get(&quest)
        .copied();
    state.push(id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
pub(crate) fn set_quest_activity(state: &mut LuaState) -> LuaResult<u32> {
    let quest = i32::from_stack(state, 1)?;
    let activity = Option::<u32>::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(activity) = activity {
        if !sim
            .lfg_activities
            .iter()
            .any(|row| row.activity_id == activity)
        {
            return Err(rilua::runtime_error("unknown quest group activity"));
        }
        sim.quest_log_entries
            .activity_by_quest
            .insert(quest, activity);
    } else {
        sim.quest_log_entries.activity_by_quest.remove(&quest);
    }
    Ok(0)
}

// Retail and Forever LFGListInfoDocumentation.lua:537. Request only; no moderation response.
pub(crate) fn report_advertisement(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if sim.lfg_search_result_ids.contains(&id)
        && sim
            .world
            .premade_listings
            .iter()
            .any(|row| row.search_result_id == id)
    {
        sim.lfg_advertisement_reports.push(id);
    }
    Ok(0)
}

// VERIFIED (R88h188): resolve a scenario row and publish its name to the registered box.
// INFERRED: scenario association filters the locally supplied listing catalog.
pub(crate) fn set_search_to_scenario(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let name = borrow_state(state)?
        .world
        .premade_scenario_names
        .get(&id)
        .cloned();
    let Some(name) = name else { return Ok(0) };
    let Some(box_id) = find_search_editbox(state)? else {
        return Ok(0);
    };
    borrow_state_mut(state)?.lfg_search_text_filter = Some(SearchTextFilter::Scenario(id));
    crate::lua_api::frame::methods::text_attribute_event::set_frame_text_value(
        state,
        box_id,
        Some(name),
        false,
    )?;
    Ok(0)
}

// INFERRED: original LFGListSearchEntryUtil_GetFriendList consumes three ordered name arrays.
pub(crate) fn search_result_friends(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let Some(metadata) = crate::lua_api::globals::lfg_list::premade_listing(state, id)
        .map(|listing| listing.metadata)
    else {
        return Ok(0);
    };
    for friends in [
        metadata.bnet_friends,
        metadata.character_friends,
        metadata.guild_mates,
    ] {
        let array = create_table(state);
        for (index, name) in friends.iter().filter(|name| !name.is_empty()).enumerate() {
            let value = create_string(state, name);
            super::helpers::set_table_array(state, array, index as i64 + 1, value);
        }
        state.push(array);
    }
    Ok(3)
}

pub(crate) fn accept_invite(state: &mut LuaState) -> LuaResult<u32> {
    respond_to_invite(state, "inviteaccepted")
}

pub(crate) fn decline_invite(state: &mut LuaState) -> LuaResult<u32> {
    respond_to_invite(state, "invitedeclined")
}

// VERIFIED (R88h188): pending choice is written before a result-update event.
fn respond_to_invite(state: &mut LuaState, status: &str) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    if record_pending_choice(state, id, status)? {
        fire_search_result_updated(state, id)?;
    }
    Ok(0)
}

fn record_pending_choice(state: &mut LuaState, id: u32, status: &str) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let Some(app) = sim.lfg_applications.iter_mut().find(|app| {
        app.search_result_id == id && app.status == "invited" && app.pending_status.is_none()
    }) else {
        return Ok(false);
    };
    app.pending_status = Some(status.to_owned());
    Ok(true)
}
