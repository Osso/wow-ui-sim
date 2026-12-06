//! Explicit text widget set observation supplied before a tooltip is opened.
use super::{TextWithStateRecord, UiWidgetInputs, WidgetId, WidgetSetEntry, WidgetSetRecord};
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::{LuaResult, runtime_error, vm::state::LuaState};
use serde::Deserialize;

// Pinned UIWidgetManager documentation: Enum.UIWidgetVisualizationType.TextWithState.
const TEXT_WITH_STATE: u32 = 8;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TextWidgetSet {
    layout_direction: u32,
    vertical_padding: f64,
    widgets: Vec<TextWidget>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TextWidget {
    widget_id: u32,
    visualization: TextWithStateRecord,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetUIWidgetTextSet", set_text_widget_set)
}

fn set_text_widget_set(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let input = String::from_stack(state, 2)?;
    let record: TextWidgetSet = serde_json::from_str(&input)
        .map_err(|error| runtime_error(format!("SetUIWidgetTextSet: {error}")))?;
    {
        let mut sim = borrow_state_mut(state)?;
        replace_text_set(&mut sim.ui_widget_inputs, id, record);
    }
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "UPDATE_ALL_UI_WIDGETS",
        &[],
    )?;
    Ok(0)
}

fn replace_text_set(inputs: &mut UiWidgetInputs, id: u32, record: TextWidgetSet) {
    let widgets = record
        .widgets
        .into_iter()
        .map(|row| {
            let widget_id = f64::from(row.widget_id);
            inputs
                .text_with_state
                .insert(WidgetId::from_number(widget_id), row.visualization);
            WidgetSetEntry {
                widget_id,
                widget_type: TEXT_WITH_STATE,
                unit_token: None,
            }
        })
        .collect();
    inputs.sets.insert(
        WidgetId::from_number(f64::from(id)),
        WidgetSetRecord {
            layout_direction: record.layout_direction,
            vertical_padding: record.vertical_padding,
            widgets,
        },
    );
}
