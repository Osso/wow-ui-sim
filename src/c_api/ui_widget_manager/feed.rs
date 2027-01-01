//! Host feed operations mutate supplied state before synchronous consumer events.
use super::ProcessingUnit;
use super::WidgetId;
use super::WidgetSetEntry;
use super::WidgetSetRecord;
use crate::lua_api::WowLuaEnv;
use crate::{Error, Result};
use rilua::LuaApiMut;
pub use sim_base::c_api::ui_widget_manager::feed::WidgetVisualization;
pub(super) use sim_quests::c_api::ui_widget_manager::feed::supply_visualization;
use sim_quests::c_api::ui_widget_manager::feed::upsert_membership;
use sim_quests::c_api::ui_widget_manager::feed::validate_visualization;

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
