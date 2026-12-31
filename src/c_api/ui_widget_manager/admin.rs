//! `A_Admin.SetUIWidgetSet`: supplies one widget set with the records of its widgets.
use super::{WidgetSetEntry, WidgetSetRecord, WidgetVisualization, feed};
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::{LuaResult, runtime_error, vm::state::LuaState};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SuppliedSet {
    layout_direction: u32,
    vertical_padding: f64,
    widgets: Vec<SuppliedWidget>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SuppliedWidget {
    #[serde(rename = "widgetID")]
    widget_id: u32,
    visualization: WidgetVisualization,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetUIWidgetSet", set_widget_set)
}

fn set_widget_set(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let input = String::from_stack(state, 2)?;
    let set: SuppliedSet = serde_json::from_str(&input)
        .map_err(|error| runtime_error(format!("SetUIWidgetSet: {error}")))?;
    replace_set(&mut *borrow_state_mut(state)?, id, set);
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "UPDATE_ALL_UI_WIDGETS",
        &[],
    )?;
    Ok(0)
}

fn replace_set(sim: &mut SimState, id: u32, set: SuppliedSet) {
    let mut widgets = Vec::with_capacity(set.widgets.len());
    for widget in set.widgets {
        let widget_id = f64::from(widget.widget_id);
        widgets.push(WidgetSetEntry {
            widget_id,
            widget_type: widget.visualization.widget_type(),
            unit_token: None,
        });
        feed::supply_visualization(sim, widget_id, widget.visualization);
    }
    let record = WidgetSetRecord {
        layout_direction: set.layout_direction,
        vertical_padding: set.vertical_padding,
        widgets,
    };
    let key = super::WidgetId::from_number(f64::from(id));
    sim.ui_widget_inputs.sets.insert(key, record);
}
