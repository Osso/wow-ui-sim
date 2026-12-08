//! INFERRED R88h128: supplied weekly island queue and scouting card presentation.
use super::ui_widget_manager::{TextureAndTextRecord, WidgetId, WidgetSetEntry, WidgetSetRecord};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::{LuaResult, RustFn, Val, runtime_error, vm::state::LuaState};
use serde::Deserialize;

const ISLAND_CARD_SET: f64 = 127.0;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Difficulty {
    difficulty_id: u32,
    preview_reward_quest_id: u32,
}

#[derive(Debug)]
pub(crate) struct IslandsQueueState {
    max_group_size: u32,
    weekly_quest_id: Option<u32>,
    difficulties: Vec<Difficulty>,
    requested_rewards: Vec<u32>,
    queue_requests: Vec<u32>,
}

impl Default for IslandsQueueState {
    fn default() -> Self {
        // INFERRED scenario: historical Island Expeditions use three players;
        // the weekly rotation and real difficulty records remain unknown.
        Self {
            max_group_size: 3,
            weekly_quest_id: None,
            difficulties: Vec::new(),
            requested_rewards: Vec::new(),
            queue_requests: Vec::new(),
        }
    }
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_IslandsQueue")?;
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
        table_set_rust_fn_static(state, ns, "QueueForIsland", queue_for_island)?;
    }
    // IslandsQueueUIDocumentation.lua:10–60.
    for (name, handler) in [
        ("GetIslandDifficultyInfo", read_difficulties as RustFn),
        ("GetIslandsMaxGroupSize", read_max_group_size),
        ("GetIslandsWeeklyQuestID", read_weekly_quest),
        ("RequestPreloadRewardData", request_reward),
        ("CloseIslandsQueueScreen", close_screen),
    ] {
        table_set_rust_fn_static(state, ns, name, handler)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = builder
        .set_function("SetIslandsQueueScenario", supply)?
        .set_function("GetIslandRewardRequests", reward_requests)?;
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
        return builder.set_function("GetIslandQueueRequests", queue_requests);
    }
    Ok(builder)
}

fn read_optional_json<T: serde::de::DeserializeOwned + Default>(
    state: &LuaState,
    index: i32,
) -> LuaResult<T> {
    match Option::<String>::from_stack(state, index)? {
        Some(json) => serde_json::from_str(&json)
            .map_err(|error| runtime_error(format!("invalid island presentation data: {error}"))),
        None => Ok(T::default()),
    }
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let max_group_size = u32::from_stack(state, 1)?;
    let weekly_quest_id = Option::<u32>::from_stack(state, 2)?;
    let difficulties = read_optional_json(state, 3)?;
    let cards: Vec<IslandCard> = read_optional_json(state, 4)?;
    if max_group_size == 0 || cards.len() > 3 {
        return Err(runtime_error("invalid island group size or card count"));
    }
    {
        let mut sim = borrow_state_mut(state)?;
        sim.islands_queue = IslandsQueueState {
            max_group_size,
            weekly_quest_id,
            difficulties,
            requested_rewards: Vec::new(),
            queue_requests: Vec::new(),
        };
        supply_cards(&mut sim.ui_widget_inputs, cards);
    }
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "UPDATE_ALL_UI_WIDGETS",
        &[],
    )?;
    Ok(0)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct IslandCard {
    widget_id: u32,
    text: String,
    frame_texture_kit: String,
    texture_kit: String,
}

fn supply_cards(inputs: &mut super::ui_widget_manager::UiWidgetInputs, cards: Vec<IslandCard>) {
    let mut widgets = Vec::new();
    for (index, card) in cards.into_iter().enumerate() {
        let widget_id = f64::from(card.widget_id);
        widgets.push(WidgetSetEntry {
            widget_id,
            widget_type: 12,
            unit_token: None,
        });
        inputs
            .texture_and_text
            .insert(WidgetId::from_number(widget_id), card_record(card, index));
    }
    inputs.sets.insert(
        WidgetId::from_number(ISLAND_CARD_SET),
        WidgetSetRecord {
            layout_direction: 2,
            vertical_padding: 0.0,
            widgets,
        },
    );
}

fn card_record(card: IslandCard, index: usize) -> TextureAndTextRecord {
    // Authored presentation input: normal-scale, visible static TextureAndText.
    TextureAndTextRecord {
        shown_state: 1,
        text: card.text,
        tooltip: String::new(),
        tooltip_loc: 0,
        text_size_type: 2,
        text_format_type: 0,
        update_anim_type: 0,
        widget_size_setting: 0.0,
        texture_kit: card.texture_kit,
        frame_texture_kit: card.frame_texture_kit,
        has_timer: false,
        order_index: index as f64,
        widget_tag: String::new(),
        in_anim_type: 0,
        out_anim_type: 0,
        widget_scale: 0,
        layout_direction: 0,
        model_scene_layer: 0,
        scripted_animation_effect_id: 0.0,
    }
}

fn read_difficulties(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::{create_table, create_table_with_fields};
    let rows = borrow_state(state)?.islands_queue.difficulties.clone();
    let list = create_table(state);
    for (index, row) in rows.iter().enumerate() {
        let info = create_table_with_fields(
            state,
            &[
                ("difficultyId", Val::Num(f64::from(row.difficulty_id))),
                (
                    "previewRewardQuestId",
                    Val::Num(f64::from(row.preview_reward_quest_id)),
                ),
            ],
        );
        super::helpers::set_table_array(state, list, index as i64 + 1, info);
    }
    state.push(list);
    Ok(1)
}

fn read_max_group_size(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.islands_queue.max_group_size;
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

fn read_weekly_quest(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.islands_queue.weekly_quest_id;
    state.push(id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn request_reward(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .islands_queue
        .requested_rewards
        .push(id);
    Ok(0)
}

// INFERRED (IslandsQueueUIDocumentation.lua:42): retain only supplied difficulty requests.
fn queue_for_island(state: &mut LuaState) -> LuaResult<u32> {
    let difficulty = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let island = &mut sim.islands_queue;
    if island
        .difficulties
        .iter()
        .any(|row| row.difficulty_id == difficulty)
    {
        island.queue_requests.push(difficulty);
    }
    Ok(0)
}

fn queue_requests(state: &mut LuaState) -> LuaResult<u32> {
    let requests = borrow_state(state)?.islands_queue.queue_requests.clone();
    push_requests(state, requests)
}

fn reward_requests(state: &mut LuaState) -> LuaResult<u32> {
    let requests = borrow_state(state)?.islands_queue.requested_rewards.clone();
    push_requests(state, requests)
}

fn push_requests(state: &mut LuaState, requests: Vec<u32>) -> LuaResult<u32> {
    let result = crate::lua_api::methods::create_table(state);
    state.push(result);
    for (index, quest_id) in requests.into_iter().enumerate() {
        super::helpers::set_table_array(
            state,
            result,
            (index + 1) as i64,
            Val::Num(quest_id.into()),
        );
    }
    Ok(1)
}

fn close_screen(state: &mut LuaState) -> LuaResult<u32> {
    let id = crate::lua_api::globals::enum_data::PLAYER_INTERACTION_TYPE
        .1
        .iter()
        .position(|name| *name == "IslandQueue")
        .ok_or_else(|| runtime_error("IslandQueue interaction missing"))?;
    super::c_player_interaction_manager::clear_interaction_type(state, id as i32)?;
    Ok(0)
}
