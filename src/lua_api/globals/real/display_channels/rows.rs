//! R88h137: display indices and joined slash-channel numbers are separate.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::{ChatChannel, SimState};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// Host-supplied display header; no native default header distribution is known.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ChatDisplayHeader {
    name: String,
    category: String,
    group: bool,
    collapsed: bool,
    count: Option<u32>,
    active: bool,
    channel_type: i32,
}

enum DisplayRow<'a> {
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

fn section_rows(sim: &SimState, group: bool) -> impl Iterator<Item = DisplayRow<'_>> {
    let headers = sim
        .scenario_observations
        .chat_display_headers
        .iter()
        .map(DisplayRow::Header);
    let joined = sim
        .chat_channels
        .iter()
        .enumerate()
        .map(|(index, channel)| DisplayRow::Joined(index + 1, channel));
    headers
        .chain(joined)
        .filter(move |row| row.is_group() == group)
}

fn display_rows(sim: &SimState) -> impl Iterator<Item = DisplayRow<'_>> {
    section_rows(sim, true).chain(section_rows(sim, false))
}

pub(crate) fn display_channel_at(sim: &SimState, index: usize) -> Option<&ChatChannel> {
    match display_rows(sim).nth(index)? {
        DisplayRow::Joined(_, channel) => Some(channel),
        DisplayRow::Header(_) => None,
    }
}

pub(crate) fn display_index_for_name(sim: &SimState, name: &str) -> Option<usize> {
    display_rows(sim).position(|row| match row {
        DisplayRow::Joined(_, channel) => channel.name.eq_ignore_ascii_case(name),
        DisplayRow::Header(_) => false,
    })
}

pub(crate) fn get_num_display_channels(state: &mut LuaState) -> LuaResult<u32> {
    let count = display_rows(&*borrow_state(state)?).count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub(crate) fn get_num_group_channels(state: &mut LuaState) -> LuaResult<u32> {
    let count = section_rows(&*borrow_state(state)?, true).count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

struct RowInfo {
    name: String,
    header: bool,
    collapsed: bool,
    channel_number: Option<usize>,
    count: Option<u32>,
    active: bool,
    category: String,
    channel_type: i32,
}

fn joined_info(number: usize, channel: &ChatChannel) -> RowInfo {
    const CUSTOM: i32 = 1; // ChatConstantsDocumentation.lua:48.
    // Wrath ChannelFrame.lua offers the custom-channel menu only for this category.
    let ungrouped = match cfg!(feature = "client-wrath") {
        true => "CHANNEL_CATEGORY_CUSTOM",
        false => "",
    };
    let category = if channel.display_group_type.is_some() {
        "CHANNEL_CATEGORY_GROUP"
    } else {
        ungrouped
    };
    let count = channel
        .display_count_override
        .unwrap_or(Some((channel.members.len() + 1) as u32));
    RowInfo {
        name: channel.name.clone(),
        header: false,
        collapsed: false,
        channel_number: Some(number),
        count,
        active: true,
        category: category.into(),
        channel_type: channel.display_group_type.unwrap_or(CUSTOM),
    }
}

fn header_info(header: &ChatDisplayHeader) -> RowInfo {
    RowInfo {
        name: header.name.clone(),
        header: true,
        collapsed: header.collapsed,
        channel_number: None,
        count: header.count,
        active: header.active,
        category: header.category.clone(),
        channel_type: header.channel_type,
    }
}

pub(crate) fn get_channel_display_info(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Num(index) = crate::lua_bridge::stack_val(state, 1) else {
        return Ok(0);
    };
    let Some(offset) = (index as usize).checked_sub(1) else {
        return Ok(0);
    };
    let row = display_rows(&*borrow_state(state)?)
        .nth(offset)
        .map(|row| match row {
            DisplayRow::Header(header) => header_info(header),
            DisplayRow::Joined(number, channel) => joined_info(number, channel),
        });
    let Some(row) = row else { return Ok(0) };
    Ok(push_row_info(state, row))
}

fn push_row_info(state: &mut LuaState, row: RowInfo) -> u32 {
    let name = create_string(state, &row.name);
    let category = create_string(state, &row.category);
    state.push(name);
    state.push(Val::Bool(row.header));
    state.push(Val::Bool(row.collapsed));
    state.push(row.channel_number.map_or(Val::Nil, |n| Val::Num(n as f64)));
    state.push(row.count.map_or(Val::Nil, |n| Val::Num(n.into())));
    state.push(Val::Bool(row.active));
    state.push(category);
    if cfg!(feature = "client-wrath") {
        // 3.3.5 ends with voiceEnabled and voiceActive; voice is not modeled.
        state.push(Val::Nil);
        state.push(Val::Nil);
        return 9;
    }
    state.push(Val::Num(row.channel_type.into()));
    8
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetChatDisplayHeaders", set_display_headers)?
        .set_function("SetChatChannelDisplayState", set_channel_display_state)?
        .set_function("SetChatChannelRosterCount", set_channel_roster_count)?
        .set_function("SetChatChannelAliases", set_channel_aliases)
}

fn set_display_headers(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let headers = serde_json::from_str(&json)
        .map_err(|err| runtime_error(format!("invalid chat display headers: {err}")))?;
    borrow_state_mut(state)?
        .scenario_observations
        .chat_display_headers = headers;
    Ok(0)
}

fn set_channel_display_state(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let joined_state = i32::from_stack(state, 2)?;
    let count = Option::<u32>::from_stack(state, 3)?;
    update_channel(state, &name, |channel| {
        channel.joined_state = joined_state;
        channel.display_count_override = Some(count);
    })
}

fn set_channel_roster_count(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let count = Option::<String>::from_stack(state, 2)?
        .map(|text| text.parse::<u64>())
        .transpose()
        .map_err(|err| runtime_error(format!("invalid full-width channel count: {err}")))?;
    update_channel(state, &name, |channel| {
        channel.roster_count_override = count
    })
}

fn set_channel_aliases(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let json = String::from_stack(state, 2)?;
    let aliases = serde_json::from_str(&json)
        .map_err(|err| runtime_error(format!("invalid channel aliases: {err}")))?;
    update_channel(state, &name, |channel| channel.name_aliases = aliases)
}

fn update_channel(
    state: &mut LuaState,
    name: &str,
    update: impl FnOnce(&mut ChatChannel),
) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let channel = sim
        .chat_channels
        .iter_mut()
        .find(|channel| channel.name == name)
        .ok_or_else(|| runtime_error("unknown joined channel"))?;
    update(channel);
    Ok(0)
}
