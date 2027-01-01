use super::CombatLogValue;
use crate::c_api::c_combat_log::{flag_word, object_matches_filter};

pub struct EventFilter {
    pub events: Option<String>,
    pub source: Endpoint,
    pub destination: Endpoint,
}

pub enum Endpoint {
    Any,
    Flags(u32),
    Guid(String),
    Invalid,
}

pub fn matches_entry(filters: &[EventFilter], entry: &[CombatLogValue]) -> bool {
    filters.is_empty() || filters.iter().any(|filter| filter.matches(entry))
}

/// Positions of source GUID, source flags, destination GUID and destination flags after
/// time and event. The 3.3.5 record has neither `hideCaster` nor raid flags.
const ENDPOINT_POSITIONS: [usize; 4] = if cfg!(feature = "client-wrath") {
    [2, 4, 5, 7]
} else {
    [3, 5, 7, 9]
};

impl EventFilter {
    fn matches(&self, entry: &[CombatLogValue]) -> bool {
        let event = match entry.get(1) {
            Some(CombatLogValue::String(event)) => Some(event.as_str()),
            _ => None,
        };
        let event_matches = self.events.as_ref().is_none_or(|events| {
            events
                .split(',')
                .any(|candidate| !candidate.is_empty() && Some(candidate) == event)
        });
        let [source, source_flags, destination, destination_flags] =
            ENDPOINT_POSITIONS.map(|position| entry.get(position));
        event_matches
            && self.source.matches(source, source_flags)
            && self.destination.matches(destination, destination_flags)
    }
}

impl Endpoint {
    fn matches(&self, guid: Option<&CombatLogValue>, flags: Option<&CombatLogValue>) -> bool {
        match self {
            Self::Any => true,
            Self::Invalid => false,
            Self::Guid(expected) => {
                matches!(guid, Some(CombatLogValue::String(guid)) if guid == expected)
            }
            Self::Flags(mask) => match flags {
                Some(CombatLogValue::Number(flags)) => flag_word(*flags as i64)
                    .is_some_and(|flags| object_matches_filter(*mask, flags)),
                _ => false,
            },
        }
    }
}
