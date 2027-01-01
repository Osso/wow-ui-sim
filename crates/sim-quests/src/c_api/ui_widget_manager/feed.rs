//! Host feed operations mutate supplied state before synchronous consumer events.
use super::WidgetId;
use super::WidgetSetEntry;
use crate::{Error, Result};
pub use sim_base::c_api::ui_widget_manager::feed::WidgetVisualization;

pub fn validate_visualization(entry: &WidgetSetEntry, record: &WidgetVisualization) -> Result<()> {
    if entry.widget_type != record.widget_type() {
        return Err(Error::Other(
            "UI widget type does not match its visualization".into(),
        ));
    }
    Ok(())
}

pub fn upsert_membership(entries: &mut Vec<WidgetSetEntry>, entry: &WidgetSetEntry) {
    let key = WidgetId::from_number(entry.widget_id);
    if let Some(existing) = entries
        .iter_mut()
        .find(|item| WidgetId::from_number(item.widget_id) == key)
    {
        *existing = entry.clone();
    } else {
        entries.push(entry.clone());
    }
}

pub fn supply_visualization(
    sim: &mut crate::lua_api::SimState,
    id: f64,
    record: WidgetVisualization,
) {
    let key = WidgetId::from_number(id);
    clear_visualization_inputs(sim, key);
    insert_visualization(sim, key, record);
}

fn clear_visualization_inputs(sim: &mut crate::lua_api::SimState, key: WidgetId) {
    clear_primary_visualization_inputs(sim, key);
    sim.button_header_inputs.widgets.remove(&key);
}

fn clear_primary_visualization_inputs(sim: &mut crate::lua_api::SimState, key: WidgetId) {
    clear_first_visualization_inputs(sim, key);
    clear_second_visualization_inputs(sim, key);
}

fn clear_first_visualization_inputs(sim: &mut crate::lua_api::SimState, key: WidgetId) {
    let inputs = &mut sim.ui_widget_inputs;
    inputs.icon_and_text.remove(&key);
    inputs.icon_text_and_background.remove(&key);
    inputs.icon_text_and_currencies.remove(&key);
    inputs.horizontal_currencies.remove(&key);
    inputs.item_display.remove(&key);
    inputs.capture_bars.remove(&key);
    inputs.status_bars.remove(&key);
    inputs.double_status_bars.remove(&key);
    inputs.double_state_icons.remove(&key);
    inputs.zone_controls.remove(&key);
    inputs.capture_zones.remove(&key);
    inputs.textures_with_animation.remove(&key);
    inputs.unit_power_bars.remove(&key);
    inputs.fill_up_frames.remove(&key);
    inputs.map_pin_animations.remove(&key);
}

fn clear_second_visualization_inputs(sim: &mut crate::lua_api::SimState, key: WidgetId) {
    let inputs = &mut sim.ui_widget_inputs;
    inputs.tug_of_war.remove(&key);
    inputs.texture_and_text.remove(&key);
    inputs.texture_and_text_row.remove(&key);
    inputs.spacers.remove(&key);
    inputs.stacked_resources.remove(&key);
    inputs.scenario_currencies.remove(&key);
    inputs.scenario_timers.remove(&key);
    inputs.scenario_delves.remove(&key);
    inputs.spell_display.remove(&key);
    inputs.text_with_state.remove(&key);
    inputs.text_with_subtext.remove(&key);
    inputs.double_icon_and_text.remove(&key);
    inputs.discrete_progress_steps.remove(&key);
    inputs.bullet_text_lists.remove(&key);
    inputs.prey_hunt_progress.remove(&key);
    inputs.text_column_rows.remove(&key);
}

fn insert_visualization(
    sim: &mut crate::lua_api::SimState,
    key: WidgetId,
    record: WidgetVisualization,
) {
    let Some(record) = store_first_visualization_group(sim, key, record) else {
        return;
    };
    let Some(record) = store_second_visualization_group(sim, key, record) else {
        return;
    };
    let Some(record) = store_third_visualization_group(sim, key, record) else {
        return;
    };
    let Some(record) = store_fourth_visualization_group(sim, key, record) else {
        return;
    };
    let Some(record) = store_fifth_visualization_group(sim, key, record) else {
        return;
    };
    store_remaining_visualization(sim, key, record);
}

fn store_first_visualization_group(
    sim: &mut crate::lua_api::SimState,
    key: WidgetId,
    record: WidgetVisualization,
) -> Option<WidgetVisualization> {
    match record {
        WidgetVisualization::IconTextAndBackground(record) => store_visualization_record(
            &mut sim.ui_widget_inputs.icon_text_and_background,
            key,
            record,
        ),
        WidgetVisualization::IconTextAndCurrencies(record) => store_visualization_record(
            &mut sim.ui_widget_inputs.icon_text_and_currencies,
            key,
            record,
        ),
        WidgetVisualization::HorizontalCurrencies(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.horizontal_currencies, key, record)
        }
        WidgetVisualization::ItemDisplay(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.item_display, key, record)
        }
        WidgetVisualization::CaptureBar(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.capture_bars, key, record)
        }
        record => Some(record),
    }
}

fn store_second_visualization_group(
    sim: &mut crate::lua_api::SimState,
    key: WidgetId,
    record: WidgetVisualization,
) -> Option<WidgetVisualization> {
    match record {
        WidgetVisualization::StatusBar(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.status_bars, key, record)
        }
        WidgetVisualization::DoubleStatusBar(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.double_status_bars, key, record)
        }
        WidgetVisualization::DoubleStateIconRow(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.double_state_icons, key, record)
        }
        WidgetVisualization::ZoneControl(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.zone_controls, key, record)
        }
        WidgetVisualization::CaptureZone(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.capture_zones, key, record)
        }
        WidgetVisualization::TextureWithAnimation(record) => store_visualization_record(
            &mut sim.ui_widget_inputs.textures_with_animation,
            key,
            record,
        ),
        record => Some(record),
    }
}

fn store_third_visualization_group(
    sim: &mut crate::lua_api::SimState,
    key: WidgetId,
    record: WidgetVisualization,
) -> Option<WidgetVisualization> {
    match record {
        WidgetVisualization::UnitPowerBar(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.unit_power_bars, key, record)
        }
        WidgetVisualization::FillUpFrames(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.fill_up_frames, key, record)
        }
        WidgetVisualization::MapPinAnimation(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.map_pin_animations, key, record)
        }
        WidgetVisualization::TugOfWar(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.tug_of_war, key, record)
        }
        WidgetVisualization::TextureAndText(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.texture_and_text, key, record)
        }
        WidgetVisualization::TextureAndTextRow(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.texture_and_text_row, key, record)
        }
        record => Some(record),
    }
}

fn store_fourth_visualization_group(
    sim: &mut crate::lua_api::SimState,
    key: WidgetId,
    record: WidgetVisualization,
) -> Option<WidgetVisualization> {
    match record {
        WidgetVisualization::TextWithState(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.text_with_state, key, record)
        }
        WidgetVisualization::TextWithSubtext(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.text_with_subtext, key, record)
        }
        WidgetVisualization::DoubleIconAndText(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.double_icon_and_text, key, record)
        }
        WidgetVisualization::BulletTextList(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.bullet_text_lists, key, record)
        }
        WidgetVisualization::TextColumnRow(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.text_column_rows, key, record)
        }
        WidgetVisualization::SpellDisplay(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.spell_display, key, record)
        }
        record => Some(record),
    }
}

fn store_fifth_visualization_group(
    sim: &mut crate::lua_api::SimState,
    key: WidgetId,
    record: WidgetVisualization,
) -> Option<WidgetVisualization> {
    match record {
        WidgetVisualization::Spacer(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.spacers, key, record)
        }
        WidgetVisualization::StackedResourceTracker(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.stacked_resources, key, record)
        }
        WidgetVisualization::ScenarioHeaderCurrencies(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.scenario_currencies, key, record)
        }
        WidgetVisualization::ScenarioHeaderTimer(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.scenario_timers, key, record)
        }
        WidgetVisualization::ScenarioHeaderDelves(record) => {
            store_visualization_record(&mut sim.ui_widget_inputs.scenario_delves, key, record)
        }
        WidgetVisualization::DiscreteProgressSteps(record) => store_visualization_record(
            &mut sim.ui_widget_inputs.discrete_progress_steps,
            key,
            record,
        ),
        record => Some(record),
    }
}

fn store_remaining_visualization(
    sim: &mut crate::lua_api::SimState,
    key: WidgetId,
    record: WidgetVisualization,
) {
    match record {
        WidgetVisualization::IconAndText(record) => {
            sim.ui_widget_inputs.icon_and_text.insert(key, record);
        }
        WidgetVisualization::ButtonHeader(record) => {
            sim.button_header_inputs.widgets.insert(key, record);
        }
        WidgetVisualization::PreyHuntProgress(record) => {
            sim.ui_widget_inputs.prey_hunt_progress.insert(key, record);
        }
        _ => unreachable!("prior groups store all other visualizations"),
    }
}

fn store_visualization_record<T>(
    map: &mut std::collections::HashMap<WidgetId, T>,
    key: WidgetId,
    record: T,
) -> Option<WidgetVisualization> {
    map.insert(key, record);
    None
}
