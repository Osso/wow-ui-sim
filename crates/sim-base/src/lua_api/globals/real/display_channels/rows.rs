use crate::lua_api::state::{ChatChannel, SimState};

/// Host-supplied display header; no native default header distribution is known.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChatDisplayHeader {
    pub name: String,
    pub category: String,
    group: bool,
    pub collapsed: bool,
    pub count: Option<u32>,
    pub active: bool,
    pub channel_type: i32,
}

pub enum DisplayRow<'a> {
    Header(&'a ChatDisplayHeader),
    Joined(usize, &'a ChatChannel),
}

impl DisplayRow<'_> {
    fn is_group(&self) -> bool {
        match self {
            Self::Header(header) => header.group,
            Self::Joined(_, channel) => channel.display_group_type.is_some(),
        }
    }
}

pub fn section_rows(sim: &SimState, group: bool) -> impl Iterator<Item = DisplayRow<'_>> {
    let headers = sim.chat_display_headers.iter().map(DisplayRow::Header);
    let joined = sim
        .chat_channels
        .iter()
        .enumerate()
        .map(|(index, channel)| DisplayRow::Joined(index + 1, channel));
    headers
        .chain(joined)
        .filter(move |row| row.is_group() == group)
}

pub fn display_rows(sim: &SimState) -> impl Iterator<Item = DisplayRow<'_>> {
    section_rows(sim, true).chain(section_rows(sim, false))
}

pub fn display_channel_at(sim: &SimState, index: usize) -> Option<&ChatChannel> {
    match display_rows(sim).nth(index)? {
        DisplayRow::Joined(_, channel) => Some(channel),
        DisplayRow::Header(_) => None,
    }
}
