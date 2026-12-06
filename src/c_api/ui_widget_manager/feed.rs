//! Host feed operations mutate supplied state before synchronous consumer events.
use super::{
    BulletTextListRecord, ButtonHeaderRecord, CaptureBarRecord, CaptureZoneRecord,
    DiscreteProgressStepsRecord, DoubleIconAndTextRecord, DoubleStateIconRowRecord,
    DoubleStatusBarRecord, FillUpFramesRecord, HorizontalCurrenciesRecord, IconAndTextRecord,
    IconTextAndBackgroundRecord, IconTextAndCurrenciesRecord, ItemDisplayRecord,
    MapPinAnimationRecord, ProcessingUnit, ScenarioHeaderCurrenciesRecord,
    ScenarioHeaderDelvesRecord, ScenarioHeaderTimerRecord, SpacerRecord, SpellDisplayRecord,
    StackedResourceTrackerRecord, StatusBarRecord, TextColumnRowVisualizationInfo,
    TextWithStateRecord, TextWithSubtextRecord, TextureAndTextRecord, TextureAndTextRowRecord,
    TextureWithAnimationRecord, TugOfWarRecord, UnitPowerBarRecord, WidgetId, WidgetSetEntry,
    WidgetSetRecord, ZoneControlRecord,
};
use crate::lua_api::WowLuaEnv;
use crate::{Error, Result};
use rilua::LuaApiMut;

#[derive(Debug, Clone)]
pub enum WidgetVisualization {
    IconAndText(IconAndTextRecord),
    IconTextAndBackground(IconTextAndBackgroundRecord),
    IconTextAndCurrencies(IconTextAndCurrenciesRecord),
    HorizontalCurrencies(HorizontalCurrenciesRecord),
    ItemDisplay(ItemDisplayRecord),
    CaptureBar(CaptureBarRecord),
    StatusBar(StatusBarRecord),
    DoubleStatusBar(DoubleStatusBarRecord),
    DoubleStateIconRow(DoubleStateIconRowRecord),
    ZoneControl(ZoneControlRecord),
    CaptureZone(CaptureZoneRecord),
    TextureWithAnimation(TextureWithAnimationRecord),
    UnitPowerBar(UnitPowerBarRecord),
    FillUpFrames(FillUpFramesRecord),
    MapPinAnimation(MapPinAnimationRecord),
    TugOfWar(TugOfWarRecord),
    TextureAndText(TextureAndTextRecord),
    TextureAndTextRow(TextureAndTextRowRecord),
    TextWithState(TextWithStateRecord),
    TextWithSubtext(TextWithSubtextRecord),
    DoubleIconAndText(DoubleIconAndTextRecord),
    BulletTextList(BulletTextListRecord),
    TextColumnRow(TextColumnRowVisualizationInfo),
    SpellDisplay(SpellDisplayRecord),
    Spacer(SpacerRecord),
    StackedResourceTracker(StackedResourceTrackerRecord),
    ScenarioHeaderCurrencies(ScenarioHeaderCurrenciesRecord),
    ScenarioHeaderTimer(ScenarioHeaderTimerRecord),
    ScenarioHeaderDelves(ScenarioHeaderDelvesRecord),
    DiscreteProgressSteps(DiscreteProgressStepsRecord),
    ButtonHeader(ButtonHeaderRecord),
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    PreyHuntProgress(crate::c_api::c_prey::PreyHuntProgressWidget),
}

impl WidgetVisualization {
    fn widget_type(&self) -> u32 {
        match self {
            Self::IconAndText(_) => 0,
            Self::IconTextAndBackground(_) => 4,
            Self::IconTextAndCurrencies(_) => 7,
            Self::HorizontalCurrencies(_) => 9,
            Self::ItemDisplay(_) => 27,
            Self::CaptureBar(_) => 1,
            Self::StatusBar(_) => 2,
            Self::DoubleStatusBar(_) => 3,
            Self::DoubleStateIconRow(_) => 14,
            Self::ZoneControl(_) => 16,
            Self::CaptureZone(_) => 17,
            Self::TextureWithAnimation(_) => 18,
            Self::UnitPowerBar(_) => 23,
            Self::FillUpFrames(_) => 24,
            Self::MapPinAnimation(_) => 26,
            Self::TugOfWar(_) => 28,
            remaining => remaining.remaining_widget_type(),
        }
    }

    fn remaining_widget_type(&self) -> u32 {
        match self {
            Self::TextureAndText(_) => 12,
            Self::TextureAndTextRow(_) => 15,
            Self::TextWithState(_) => 8,
            Self::TextWithSubtext(_) => 25,
            Self::DoubleIconAndText(_) => 5,
            Self::BulletTextList(_) => 10,
            Self::TextColumnRow(_) => 21,
            Self::SpellDisplay(_) => 13,
            Self::Spacer(_) => 22,
            Self::StackedResourceTracker(_) => 6,
            Self::ScenarioHeaderCurrencies(_) => 11,
            Self::ScenarioHeaderTimer(_) => 20,
            Self::ScenarioHeaderDelves(_) => 29,
            Self::DiscreteProgressSteps(_) => 19,
            Self::ButtonHeader(_) => 30,
            #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
            Self::PreyHuntProgress(_) => 31,
            _ => unreachable!("primary widget type already matched"),
        }
    }
}

impl WowLuaEnv {
    /// Replace/remove set membership, then reconcile registered containers.
    /// Visualization records survive membership removal for independent lookup.
    pub fn replace_ui_widget_set(
        &self,
        set_id: f64,
        record: Option<WidgetSetRecord>,
    ) -> Result<()> {
        {
            let mut sim = self.state.borrow_mut();
            let key = WidgetId::from_number(set_id);
            if let Some(record) = record {
                sim.ui_widget_inputs.sets.insert(key, record);
            } else {
                sim.ui_widget_inputs.sets.remove(&key);
            }
        }
        self.fire_event("UPDATE_ALL_UI_WIDGETS")
    }

    /// Supply a visualization and activate/update its membership before notification.
    pub fn update_ui_widget(
        &self,
        set_id: f64,
        entry: WidgetSetEntry,
        record: WidgetVisualization,
    ) -> Result<()> {
        self.update_ui_widget_for_unit(set_id, entry, record, false)
    }

    /// Supply a GUID-attached visualization and notify registered GUID consumers.
    pub fn update_ui_widget_for_guid(
        &self,
        set_id: f64,
        entry: WidgetSetEntry,
        record: WidgetVisualization,
    ) -> Result<()> {
        if entry.unit_token.is_none() {
            return Err(Error::Other("GUID widget update requires a GUID".into()));
        }
        self.update_ui_widget_for_unit(set_id, entry, record, true)
    }

    fn update_ui_widget_for_unit(
        &self,
        set_id: f64,
        entry: WidgetSetEntry,
        record: WidgetVisualization,
        is_guid: bool,
    ) -> Result<()> {
        validate_visualization(&entry, &record)?;
        let deliver;
        {
            let mut sim = self.state.borrow_mut();
            let set = sim
                .ui_widget_inputs
                .sets
                .get_mut(&WidgetId::from_number(set_id))
                .ok_or_else(|| Error::Other("UI widget update requires a supplied set".into()))?;
            upsert_membership(&mut set.widgets, &entry);
            if let Some(unit) = &entry.unit_token {
                let context = &mut sim.ui_widget_inputs.unit_context;
                let key = if is_guid {
                    ProcessingUnit::Guid(unit.clone())
                } else {
                    ProcessingUnit::Token(unit.clone())
                };
                let id = WidgetId::from_number(entry.widget_id);
                context.unit_widget_ids.insert(id);
                context.unit_visualizations.insert((key, id), record);
                deliver = context.registrations.contains(&(unit.clone(), is_guid));
            } else {
                supply_visualization(&mut sim, entry.widget_id, record);
                deliver = true;
            }
        }
        if deliver {
            self.fire_ui_widget_update(set_id, &entry, is_guid)?;
        }
        Ok(())
    }

    /// Remove only the supplied unit's record and notify its registered container.
    pub fn remove_ui_widget_for_unit(
        &self,
        set_id: f64,
        widget_id: f64,
        unit: ProcessingUnit,
    ) -> Result<bool> {
        let (entry, deliver, is_guid) = {
            let mut sim = self.state.borrow_mut();
            let id = WidgetId::from_number(widget_id);
            let Some(mut entry) = sim
                .ui_widget_inputs
                .sets
                .get(&WidgetId::from_number(set_id))
                .and_then(|set| {
                    set.widgets
                        .iter()
                        .find(|entry| WidgetId::from_number(entry.widget_id) == id)
                })
                .cloned()
            else {
                return Ok(false);
            };
            let context = &mut sim.ui_widget_inputs.unit_context;
            if context
                .unit_visualizations
                .remove(&(unit.clone(), id))
                .is_none()
            {
                return Ok(false);
            }
            let (name, is_guid) = match unit {
                ProcessingUnit::Token(name) => (name, false),
                ProcessingUnit::Guid(name) => (name, true),
            };
            let deliver = context.registrations.contains(&(name.clone(), is_guid));
            let has_other_units = context
                .unit_visualizations
                .keys()
                .any(|(_, key)| *key == id);
            if !has_other_units {
                if let Some(set) = sim
                    .ui_widget_inputs
                    .sets
                    .get_mut(&WidgetId::from_number(set_id))
                {
                    set.widgets
                        .retain(|entry| WidgetId::from_number(entry.widget_id) != id);
                }
            }
            entry.unit_token = Some(name);
            (entry, deliver, is_guid)
        };
        if deliver {
            self.fire_ui_widget_update(set_id, &entry, is_guid)?;
        }
        Ok(true)
    }

    /// Remove membership without deleting a record shared by other containers.
    pub fn remove_ui_widget(&self, set_id: f64, widget_id: f64) -> Result<bool> {
        let removed = {
            let mut sim = self.state.borrow_mut();
            let Some(set) = sim
                .ui_widget_inputs
                .sets
                .get_mut(&WidgetId::from_number(set_id))
            else {
                return Ok(false);
            };
            let previous_count = set.widgets.len();
            let key = WidgetId::from_number(widget_id);
            set.widgets
                .retain(|entry| WidgetId::from_number(entry.widget_id) != key);
            set.widgets.len() != previous_count
        };
        if removed {
            self.fire_event("UPDATE_ALL_UI_WIDGETS")?;
        }
        Ok(removed)
    }

    fn fire_ui_widget_update(
        &self,
        set_id: f64,
        entry: &WidgetSetEntry,
        is_guid: bool,
    ) -> Result<()> {
        let mut event_entry = entry.clone();
        if is_guid {
            event_entry.unit_token = Some(String::new());
        }
        let (payload, saved_top) = {
            let mut lua = self.lua.borrow_mut();
            let state = lua.state_mut();
            let saved_top = state.top;
            let payload = super::queries::build_widget_info(state, set_id, &event_entry);
            state.push(payload);
            (payload, saved_top)
        };
        let result = self.fire_event_with_args("UPDATE_UI_WIDGET", &[payload]);
        self.lua.borrow_mut().state_mut().top = saved_top;
        result
    }
}

fn validate_visualization(entry: &WidgetSetEntry, record: &WidgetVisualization) -> Result<()> {
    if entry.widget_type != record.widget_type() {
        return Err(Error::Other(
            "UI widget type does not match its visualization".into(),
        ));
    }
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    if matches!(record, WidgetVisualization::PreyHuntProgress(_)) {
        let id = entry.widget_id;
        if id <= 0.0 || id > u32::MAX as f64 || !id.is_finite() || id.fract() != 0.0 {
            return Err(Error::Other(
                "Prey widgetID must be a positive integer".into(),
            ));
        }
    }
    Ok(())
}

fn upsert_membership(entries: &mut Vec<WidgetSetEntry>, entry: &WidgetSetEntry) {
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

fn supply_visualization(sim: &mut crate::lua_api::SimState, id: f64, record: WidgetVisualization) {
    let key = WidgetId::from_number(id);
    clear_visualization_inputs(sim, key);
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    clear_prey_visualization_inputs(sim, id);
    insert_visualization(sim, id, key, record);
}

fn clear_visualization_inputs(sim: &mut crate::lua_api::SimState, key: WidgetId) {
    clear_primary_visualization_inputs(sim, key);
    sim.button_header_inputs.widgets.remove(&key);
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn clear_prey_visualization_inputs(sim: &mut crate::lua_api::SimState, id: f64) {
    if id > 0.0 && id <= u32::MAX as f64 && id.fract() == 0.0 {
        sim.prey_inputs.widgets.remove(&(id as u32));
    }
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
    inputs.text_column_rows.remove(&key);
}

fn insert_visualization(
    sim: &mut crate::lua_api::SimState,
    id: f64,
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
    store_remaining_visualization(sim, id, key, record);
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
    _id: f64,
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
        #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
        WidgetVisualization::PreyHuntProgress(record) => {
            sim.prey_inputs.widgets.insert(_id as u32, record);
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
