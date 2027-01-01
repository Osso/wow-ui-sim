//! User-approved simulator default; native registration behavior is not established.
use std::collections::{HashMap, HashSet};

use super::{WidgetId, WidgetVisualization};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ProcessingUnit {
    Token(String),
    Guid(String),
}

#[derive(Debug, Default)]
pub struct WidgetUnitContext {
    pub registrations: HashSet<(String, bool)>,
    pub guid_registration_counts: HashMap<String, usize>,
    pub processing_unit: Option<ProcessingUnit>,
    pub unit_visualizations: HashMap<(ProcessingUnit, WidgetId), WidgetVisualization>,
    pub unit_widget_ids: HashSet<WidgetId>,
}
