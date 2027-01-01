pub mod filters;
use filters::EventFilter;

#[derive(Clone, Debug, PartialEq)]
pub enum CombatLogValue {
    Nil,
    Boolean(bool),
    Number(f64),
    String(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct CombatLogEntry {
    pub values: Vec<CombatLogValue>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CombatLogMessage {
    pub text: String,
    pub color: [f64; 3],
    pub newest: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CombatLogHistory {
    pub entries: Vec<CombatLogEntry>,
    pub current_index: Option<usize>,
    pub retention_time: f64,
    pub filtered_events_enabled: bool,
    pub message_limit: i64,
    pub created_messages: std::collections::VecDeque<CombatLogMessage>,
}

impl Default for CombatLogHistory {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            current_index: None,
            retention_time: 300.0,
            filtered_events_enabled: false,
            message_limit: 300,
            created_messages: std::collections::VecDeque::new(),
        }
    }
}

impl CombatLogHistory {
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    pub fn current_entry_values(&self) -> Option<&[CombatLogValue]> {
        self.entries
            .get(self.current_index?)
            .map(|entry| entry.values.as_slice())
    }

    pub fn seek_backward(&mut self, end: usize, skip: usize, filters: &[EventFilter]) -> bool {
        self.current_index = self.entries[..end]
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, entry)| filters::matches_entry(filters, &entry.values))
            .nth(skip)
            .map(|(index, _)| index);
        self.current_index.is_some()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.current_index = None;
    }
}
