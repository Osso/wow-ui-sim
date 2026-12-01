//! INFERRED local quest-line catalog and map-cache request contract (R88h143).

use rilua::{LuaResult, Val, vm::state::LuaState};
use serde::Deserialize;

use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::event::{Event, EventArg};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_static,
};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};

use super::{ids_table, valid_position};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct QuestLine {
    #[serde(rename = "questIDs")]
    quest_ids: Vec<i32>,
    #[serde(default)]
    name: String,
    #[serde(default)]
    complete: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct QuestLineOffer {
    #[serde(rename = "mapID")]
    map_id: i32,
    #[serde(rename = "questID")]
    quest_id: i32,
    #[serde(rename = "questLineID")]
    quest_line_id: i32,
    quest_name: String,
    x: f64,
    y: f64,
    #[serde(default)]
    account_completed: bool,
    #[serde(default)]
    force_visible: bool,
    #[serde(default)]
    ignore_account_filter: bool,
    #[serde(default)]
    presentation: OfferPresentation,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct OfferPresentation {
    hidden: bool,
    legendary: bool,
    local_story: bool,
    daily: bool,
    campaign: bool,
    important: bool,
    combat_ally: bool,
    meta: bool,
    displayable: bool,
    floor_location: Option<i32>,
}

impl QuestLineOffer {
    pub(super) fn valid(&self) -> bool {
        self.map_id > 0
            && self.quest_id > 0
            && self.quest_line_id > 0
            && self
                .presentation
                .floor_location
                .is_none_or(|floor| (0..=2).contains(&floor))
            && valid_position(self.x, self.y)
    }
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let table = ensure_namespace(state, "C_QuestLine")?;
    let methods: &[(&str, rilua::RustFn)] = &[
        ("GetAvailableQuestLines", available_offers),
        ("GetForceVisibleQuests", forced_quest_ids),
        ("GetQuestLineInfo", quest_line_info),
        ("GetQuestLineQuests", line_quests),
        ("IsComplete", line_complete),
        (
            "QuestLineIgnoresAccountCompletedFiltering",
            ignores_account_filter,
        ),
        ("RequestQuestLinesForMap", request_map),
    ];
    for &(name, function) in methods {
        table_set_rust_fn_static(state, table, name, function)?;
    }
    Ok(())
}

fn request_map(state: &mut LuaState) -> LuaResult<u32> {
    let map = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let model = &mut sim.quest_log_entries.map_observations;
    let has_response = model.offers.iter().any(|offer| offer.map_id == map);
    if has_response && model.loaded_offer_maps.insert(map) {
        sim.events.push(Event {
            name: "QUESTLINE_UPDATE".into(),
            args: vec![EventArg::Boolean(false)],
        });
    }
    Ok(0)
}

fn available_offers(state: &mut LuaState) -> LuaResult<u32> {
    let map = i32::from_stack(state, 1)?;
    let offers: Vec<_> = {
        let sim = borrow_state(state)?;
        let log = &sim.quest_log_entries;
        log.map_observations
            .offers
            .iter()
            .filter(|offer| {
                offer.map_id == map && !offer.force_visible && offer.presentation.displayable
            })
            .filter(|_| log.map_observations.loaded_offer_maps.contains(&map))
            .map(|offer| project_offer(log, offer))
            .collect()
    };
    let table = create_table(state);
    for (index, offer) in (1..).zip(&offers) {
        let row = push_offer(state, offer);
        set_table_array(state, table, index, row);
    }
    state.push(table);
    Ok(1)
}

fn forced_quest_ids(state: &mut LuaState) -> LuaResult<u32> {
    let map = i32::from_stack(state, 1)?;
    let ids: Vec<_> = {
        let sim = borrow_state(state)?;
        let model = &sim.quest_log_entries.map_observations;
        model
            .offers
            .iter()
            .filter(|offer| offer.map_id == map && offer.force_visible)
            .filter(|_| model.loaded_offer_maps.contains(&map))
            .map(|offer| offer.quest_id)
            .collect()
    };
    let table = ids_table(state, ids);
    state.push(table);
    Ok(1)
}

fn quest_line_info(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    let map = Option::<i32>::from_stack(state, 2)?;
    let displayable = Option::<bool>::from_stack(state, 3)?.unwrap_or(false);
    let row = {
        let sim = borrow_state(state)?;
        let log = &sim.quest_log_entries;
        log.map_observations
            .offers
            .iter()
            .find(|offer| {
                offer.quest_id == quest_id
                    && map.is_none_or(|map| map == offer.map_id)
                    && (!displayable || offer.presentation.displayable)
            })
            .map(|offer| project_offer(log, offer))
    };
    let value = row
        .as_ref()
        .map_or(Val::Nil, |offer| push_offer(state, offer));
    state.push(value);
    Ok(1)
}

struct QuestLineProjection {
    offer: QuestLineOffer,
    line_name: String,
    in_progress: bool,
}

fn project_offer(
    log: &crate::lua_api::state::QuestLogState,
    offer: &QuestLineOffer,
) -> QuestLineProjection {
    QuestLineProjection {
        line_name: log
            .map_observations
            .lines
            .get(&offer.quest_line_id)
            .map(|line| line.name.clone())
            .unwrap_or_default(),
        in_progress: log
            .entries
            .iter()
            .any(|quest| quest.quest_id == offer.quest_id),
        offer: offer.clone(),
    }
}

fn push_offer(state: &mut LuaState, info: &QuestLineProjection) -> Val {
    // QuestLineInfoDocumentation.lua: QuestLineFloorLocation.Same.
    const SAME_FLOOR: i32 = 2;
    let offer = &info.offer;
    let row = create_table(state);
    for (key, value) in [
        ("questLineName", &info.line_name),
        ("questName", &offer.quest_name),
    ] {
        let value = create_string(state, value);
        table_set_static(state, row, key, value);
    }
    for (key, value) in [
        ("questLineID", f64::from(offer.quest_line_id)),
        ("questID", f64::from(offer.quest_id)),
        ("startMapID", f64::from(offer.map_id)),
        ("x", offer.x),
        ("y", offer.y),
        (
            "floorLocation",
            f64::from(offer.presentation.floor_location.unwrap_or(SAME_FLOOR)),
        ),
    ] {
        table_set_static(state, row, key, Val::Num(value));
    }
    push_offer_flags(state, row, info);
    row
}

fn push_offer_flags(state: &mut LuaState, row: Val, info: &QuestLineProjection) {
    let flags = &info.offer.presentation;
    for (key, value) in [
        ("isHidden", flags.hidden),
        ("isLegendary", flags.legendary),
        ("isLocalStory", flags.local_story),
        ("isDaily", flags.daily),
        ("isCampaign", flags.campaign),
        ("isImportant", flags.important),
        ("isCombatAllyQuest", flags.combat_ally),
        ("isMeta", flags.meta),
        ("isAccountCompleted", info.offer.account_completed),
        ("inProgress", info.in_progress),
        ("isQuestStart", true),
    ] {
        table_set_static(state, row, key, Val::Bool(value));
    }
}

fn line_quests(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let ids = borrow_state(state)?
        .quest_log_entries
        .map_observations
        .lines
        .get(&id)
        .map(|line| line.quest_ids.clone())
        .unwrap_or_default();
    let table = ids_table(state, ids);
    state.push(table);
    Ok(1)
}

fn line_complete(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let complete = borrow_state(state)?
        .quest_log_entries
        .map_observations
        .lines
        .get(&id)
        .is_some_and(|line| line.complete);
    state.push(Val::Bool(complete));
    Ok(1)
}

fn ignores_account_filter(state: &mut LuaState) -> LuaResult<u32> {
    let map = i32::from_stack(state, 1)?;
    let line = i32::from_stack(state, 2)?;
    let ignored = {
        let sim = borrow_state(state)?;
        let model = &sim.quest_log_entries.map_observations;
        model.lines.contains_key(&line)
            && model.offers.iter().any(|offer| {
                offer.map_id == map && offer.quest_line_id == line && offer.ignore_account_filter
            })
    };
    state.push(Val::Bool(ignored));
    Ok(1)
}
