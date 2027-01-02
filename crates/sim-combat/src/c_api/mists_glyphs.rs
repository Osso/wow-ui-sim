use super::{ensure_namespace, talent_clear};
use crate::lua_api::SimState;
use crate::lua_api::game_data::CastRequest;
use crate::lua_api::globals::combat_verbs::targeting_cursor;
use crate::lua_api::globals::state_backed_queries::{
    dispatch_event_now, dispatch_named_game_error,
};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
pub(crate) use sim_base::c_api::mists_glyphs::Glyph;
pub(crate) use sim_base::c_api::mists_glyphs::MAJOR;
use sim_base::c_api::mists_glyphs::MINOR;
use sim_base::c_api::mists_glyphs::SOCKETS;
pub(crate) use sim_base::c_api::mists_glyphs::announce_selection;
pub(crate) use sim_base::c_api::mists_glyphs::glyph_by_id;
use sim_base::c_api::mists_glyphs::glyph_of_list_spell;
use sim_base::c_api::mists_glyphs::glyphs;
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;
use std::collections::BTreeSet;
/// Mists has no glyph of this type.
const PRIME: u32 = 4;
/// `GLYPH_FILTER_KNOWN` and `GLYPH_FILTER_UNKNOWN`.
const KNOWN: u32 = 8;
const UNKNOWN: u32 = 16;

/// A socket by its number from 1 to 6. `GLYPH_ID_*` of the stock files: odd is minor, even is major.
#[derive(Clone, Copy)]
pub struct Socket(usize);

impl Socket {
    pub fn from_number(number: f64) -> Option<Self> {
        let number = number as usize;
        (1..=SOCKETS).contains(&number).then_some(Self(number))
    }

    fn glyph_type(self) -> u32 {
        if self.0 % 2 == 1 { MINOR } else { MAJOR }
    }

    /// The pairs open at 25, 50 and 75: `SHOW_INSCRIPTION_LEVEL` and `GLYPH_SLOT_TOOLTIP1` and `2`.
    fn pair(self) -> usize {
        (self.0 - 1) / 2
    }

    fn is_enabled(self, sim: &SimState) -> bool {
        sim.player.level >= [25, 50, 75][self.pair()]
    }

    pub fn glyph(self, sim: &SimState) -> Option<&'static Glyph> {
        sim.mists_glyphs.sockets[self.0 - 1].and_then(glyph_by_id)
    }
}

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetNumGlyphSockets", get_num_glyph_sockets)?;
    LuaApiMut::register_function(lua, "GetGlyphSocketInfo", get_glyph_socket_info)?;
    LuaApiMut::register_function(lua, "GetGlyphClearInfo", talent_clear::get_glyph_clear_info)?;
    LuaApiMut::register_function(lua, "GlyphMatchesSocket", glyph_matches_socket)?;
    LuaApiMut::register_function(lua, "PlaceGlyphInSocket", place_glyph_in_socket)?;
    LuaApiMut::register_function(lua, "RemoveGlyphFromSocket", remove_glyph_from_socket)?;
    LuaApiMut::register_function(lua, "HasPendingGlyphCast", has_pending_glyph_cast)?;
    LuaApiMut::register_function(lua, "GetPendingGlyphInfo", get_pending_glyph_info)?;
    LuaApiMut::register_function(lua, "CastGlyph", cast_glyph)?;
    LuaApiMut::register_function(lua, "CastGlyphByID", cast_glyph_by_id)?;
    register_list(lua)?;
    let state = lua.state_mut();
    let namespace = ensure_namespace(state, "C_GlyphInfo")?;
    table_set_rust_fn_static(state, namespace, "GetGlyphInfoByID", get_glyph_info_by_id)?;
    table_set_rust_fn_static(state, namespace, "GetGlyphLink", get_glyph_link)
}

fn register_list(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetNumGlyphs", get_num_glyphs)?;
    LuaApiMut::register_function(lua, "GetGlyphInfo", get_glyph_info)?;
    LuaApiMut::register_function(lua, "GetSelectedGlyphSpellIndex", get_selected_index)?;
    LuaApiMut::register_function(lua, "IsGlyphFlagSet", is_glyph_flag_set)?;
    LuaApiMut::register_function(lua, "ToggleGlyphFilter", toggle_glyph_filter)?;
    LuaApiMut::register_function(lua, "SetGlyphFilter", set_glyph_filter)?;
    LuaApiMut::register_function(lua, "SetGlyphNameFilter", set_glyph_name_filter)
}

fn get_num_glyph_sockets(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(SOCKETS as f64));
    Ok(1)
}

/// A socket argument that is no number gives the usage error; a number outside 1 to 6 is no socket.
fn socket_argument(state: &LuaState, function: &str) -> LuaResult<Option<Socket>> {
    match stack_val(state, 1) {
        Val::Num(number) => Ok(Socket::from_number(number)),
        _ => Err(plain_usage_error(
            state,
            &format!("Usage: {function}(socketID)"),
        )),
    }
}

/// `GetGlyphSocketInfo(socket, talentGroup, isInspect, unit)`: enabled, type, tooltip index, spell,
/// icon, glyph ID. There is one talent group, and an inspected player has no glyphs here.
fn get_glyph_socket_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(socket) = socket_argument(state, "GetGlyphSocketInfo")? else {
        return Ok(0);
    };
    let is_inspect = matches!(stack_val(state, 3), Val::Bool(true));
    let (enabled, glyph) = {
        let sim = borrow_state(state)?;
        let glyph = socket.glyph(&sim).filter(|_| !is_inspect);
        (socket.is_enabled(&sim), glyph)
    };
    state.push(Val::Bool(enabled));
    state.push(Val::Num(f64::from(socket.glyph_type())));
    state.push(Val::Num(socket.pair() as f64));
    let glyph = glyph.filter(|_| enabled);
    for value in [
        glyph.map(|g| g.spell_id),
        glyph.map(|g| g.icon),
        glyph.map(|g| g.id),
    ] {
        state.push(value.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
    }
    Ok(6)
}

/// The glyph whose spell waits for a socket.
fn pending(state: &LuaState) -> LuaResult<Option<&'static Glyph>> {
    Ok(targeting_cursor::waiting_spell(state)?.and_then(glyph_of_list_spell))
}

fn has_pending_glyph_cast(state: &mut LuaState) -> LuaResult<u32> {
    let has_pending = pending(state)?.is_some();
    state.push(Val::Bool(has_pending));
    Ok(1)
}

/// The name of the glyph that waits for a socket.
fn get_pending_glyph_info(state: &mut LuaState) -> LuaResult<u32> {
    let name = match pending(state)? {
        Some(glyph) => create_string(state, glyph.name()),
        None => Val::Nil,
    };
    state.push(name);
    Ok(1)
}

/// True for a socket of the type, also if it is closed or another socket has the glyph. Another type
/// gives no value.
fn glyph_matches_socket(state: &mut LuaState) -> LuaResult<u32> {
    let socket = socket_argument(state, "GlyphMatchesSocket")?;
    let matches = match (socket, pending(state)?) {
        (Some(socket), Some(glyph)) if socket.glyph_type() != glyph.glyph_type => return Ok(0),
        (socket, glyph) => socket.is_some() && glyph.is_some(),
    };
    state.push(Val::Bool(matches));
    Ok(1)
}

/// `CastGlyph(index)` of a row of the list. INFERRED: a glyph that a socket has gives the error of
/// `PlaceGlyphInSocket` and does not wait.
fn cast_glyph(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let row = row_at(&*borrow_state(state)?, index);
    if let Some(Row::Glyph(glyph)) = row {
        if borrow_state(state)?.mists_glyphs.is_in_socket(glyph) {
            report_refusal(state, UNIQUE_GLYPH)?;
        } else {
            start_cast(state, glyph)?;
        }
    }
    Ok(0)
}

fn cast_glyph_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let class_id = borrow_state(state)?.player.class_index;
    if let Some(glyph) = glyph_by_id(id).filter(|glyph| glyph.class_id == class_id) {
        start_cast(state, glyph)?;
    }
    Ok(0)
}

/// The spell waits on the cursor for a socket, as another spell waits for its unit.
fn start_cast(state: &mut LuaState, glyph: &Glyph) -> LuaResult<()> {
    targeting_cursor::cancel(state)?;
    targeting_cursor::start(state, &CastRequest::of_spell(glyph.list_spell))?;
    announce_selection(state)
}

const SOCKET_LOCKED: &str = "SPELL_FAILED_GLYPH_SOCKET_LOCKED";
const INVALID_GLYPH: &str = "SPELL_FAILED_INVALID_GLYPH";
const UNIQUE_GLYPH: &str = "SPELL_FAILED_UNIQUE_GLYPH";

fn report_refusal(state: &mut LuaState, text: &str) -> LuaResult<()> {
    dispatch_named_game_error(state, "LE_GAME_ERR_SPELL_FAILED_S", text)
}

/// `PlaceGlyphInSocket(socket)`: true when the waiting glyph is in the socket now. No value when the
/// old glyph of the socket cannot be cleared.
fn place_glyph_in_socket(state: &mut LuaState) -> LuaResult<u32> {
    let Some(socket) = socket_argument(state, "PlaceGlyphInSocket")? else {
        return Ok(0);
    };
    let is_placed = match pending(state)? {
        Some(glyph) => place_glyph(state, socket, glyph)?,
        None => Some(false),
    };
    let Some(is_placed) = is_placed else {
        return Ok(0);
    };
    state.push(Val::Bool(is_placed));
    Ok(1)
}

/// The answer of `PlaceGlyphInSocket`, with its events.
fn place_glyph(state: &mut LuaState, socket: Socket, glyph: &Glyph) -> LuaResult<Option<bool>> {
    let placement = place(&mut *borrow_state_mut(state)?, socket, glyph);
    match placement {
        Placement::Added => finish_placement(state, "GLYPH_ADDED", socket)?,
        Placement::Replaced(bags) => {
            talent_clear::publish(state, bags)?;
            finish_placement(state, "GLYPH_UPDATED", socket)?;
        }
        Placement::Refused(text) => {
            report_refusal(state, text)?;
            return Ok(Some(false));
        }
        Placement::NotCleared => return Ok(None),
    }
    Ok(Some(true))
}

fn finish_placement(state: &mut LuaState, event: &str, socket: Socket) -> LuaResult<()> {
    targeting_cursor::finish_in_socket(state)?;
    dispatch_event_now(state, event, &[Val::Num(socket.0 as f64)])?;
    announce_selection(state)
}

enum Placement {
    Added,
    /// The bags that the reagent for the old glyph came from.
    Replaced(BTreeSet<i32>),
    /// The client string of the error.
    Refused(&'static str),
    /// The old glyph stays: the socket is closed, or the player has no reagent.
    NotCleared,
}

/// INFERRED: a refused glyph takes no reagent and leaves the old glyph.
fn place(sim: &mut SimState, socket: Socket, glyph: &Glyph) -> Placement {
    let is_filled = socket.glyph(sim).is_some();
    if !socket.is_enabled(sim) {
        return if is_filled {
            Placement::NotCleared
        } else {
            Placement::Refused(SOCKET_LOCKED)
        };
    }
    if socket.glyph_type() != glyph.glyph_type {
        return Placement::Refused(INVALID_GLYPH);
    }
    if sim.mists_glyphs.is_in_socket(glyph) {
        return Placement::Refused(UNIQUE_GLYPH);
    }
    let placement = match is_filled.then(|| talent_clear::pay_for_glyph(sim)) {
        Some(Some(bags)) => Placement::Replaced(bags),
        Some(None) => return Placement::NotCleared,
        None => Placement::Added,
    };
    set_glyph(sim, socket, Some(glyph.id));
    placement
}

/// Without the reagent of `GetGlyphClearInfo` nothing changes.
fn remove_glyph_from_socket(state: &mut LuaState) -> LuaResult<u32> {
    let Some(socket) = socket_argument(state, "RemoveGlyphFromSocket")? else {
        return Ok(0);
    };
    let bags = remove(&mut *borrow_state_mut(state)?, socket);
    if let Some(bags) = bags {
        talent_clear::publish(state, bags)?;
        dispatch_event_now(state, "GLYPH_REMOVED", &[Val::Num(socket.0 as f64)])?;
    }
    Ok(0)
}

fn remove(sim: &mut SimState, socket: Socket) -> Option<BTreeSet<i32>> {
    socket.glyph(sim)?;
    let bags = talent_clear::pay_for_glyph(sim)?;
    set_glyph(sim, socket, None);
    Some(bags)
}

/// The glyph can replace a spell of an action slot.
fn set_glyph(sim: &mut SimState, socket: Socket, glyph: Option<u32>) {
    sim.mists_glyphs.sockets[socket.0 - 1] = glyph;
    sim.usability_watch.mark_dirty();
}

/// A row of the glyph list: the header of a group with its type, or a glyph.
enum Row {
    Header(u32),
    Glyph(&'static Glyph),
}

/// The two headers with their visible glyphs. No filter hides a header.
fn visible_rows(sim: &SimState) -> Vec<Row> {
    let group_rows = |group| {
        let glyphs = class_glyphs(sim, group).filter(move |glyph| is_visible(sim, glyph));
        std::iter::once(Row::Header(group)).chain(glyphs.map(Row::Glyph))
    };
    [MAJOR, MINOR].into_iter().flat_map(group_rows).collect()
}

/// The visible rows, then the hidden ones. `GetGlyphInfo` reads both.
fn rows(sim: &SimState) -> Vec<Row> {
    let mut rows = visible_rows(sim);
    let glyphs = [MAJOR, MINOR].into_iter();
    let glyphs = glyphs.flat_map(|group| class_glyphs(sim, group));
    rows.extend(
        glyphs
            .filter(|glyph| !is_visible(sim, glyph))
            .map(Row::Glyph),
    );
    rows
}

/// The glyphs of the class in one group, by name.
fn class_glyphs(sim: &SimState, group: u32) -> impl Iterator<Item = &'static Glyph> + use<> {
    let class_id = sim.player.class_index;
    let in_group = |glyph: &&Glyph| glyph.class_id == class_id && glyph.glyph_type == group;
    let mut listed: Vec<_> = glyphs().iter().filter(in_group).collect();
    listed.sort_by_key(|glyph| glyph.name());
    listed.into_iter()
}

/// The simulator has no glyph that the player did not learn, so `KNOWN` admits each one.
fn is_visible(sim: &SimState, glyph: &Glyph) -> bool {
    let filter = &sim.mists_glyphs;
    let has_name = || glyph.name().to_lowercase().contains(&filter.name_filter);
    filter.has(glyph.glyph_type) && filter.has(KNOWN) && has_name()
}

fn row_at(sim: &SimState, index: u32) -> Option<Row> {
    let index = (index as usize).checked_sub(1)?;
    rows(sim).into_iter().nth(index)
}

fn get_num_glyphs(state: &mut LuaState) -> LuaResult<u32> {
    let count = visible_rows(&*borrow_state(state)?).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// `GetGlyphInfo(index)`: name, type, known, icon, glyph ID, link, subtext. A header has the name
/// `header`, its type and its filter flag.
fn get_glyph_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let row = row_at(&*borrow_state(state)?, index);
    match row {
        Some(Row::Header(group)) => {
            let name = create_string(state, "header");
            let group = Val::Num(f64::from(group));
            push_all(state, &[name, group, group])
        }
        Some(Row::Glyph(glyph)) => {
            let name = create_string(state, glyph.name());
            state.push(name);
            // VERIFIED: the client takes the index of the row for that of a socket.
            let link = create_string(state, &glyph.link(index as usize - 1));
            let fields = [
                Val::Num(f64::from(glyph.glyph_type)),
                Val::Bool(true),
                Val::Num(f64::from(glyph.icon)),
                Val::Num(f64::from(glyph.id)),
                link,
            ];
            push_all(state, &fields)?;
            let subtext = create_string(state, glyph.subtext());
            state.push(subtext);
            Ok(7)
        }
        None => Ok(0),
    }
}

fn push_all(state: &mut LuaState, values: &[Val]) -> LuaResult<u32> {
    for &value in values {
        state.push(value);
    }
    Ok(values.len() as u32)
}

/// The row of the glyph that waits for a socket.
fn get_selected_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = match pending(state)? {
        Some(pending) => {
            let rows = rows(&*borrow_state(state)?);
            let mut rows = rows.iter();
            rows.position(|row| matches!(row, Row::Glyph(glyph) if glyph.id == pending.id))
        }
        None => None,
    };
    state.push(index.map_or(Val::Nil, |index| Val::Num(index as f64 + 1.0)));
    Ok(1)
}

fn is_glyph_flag_set(state: &mut LuaState) -> LuaResult<u32> {
    let flag = u32::from_stack(state, 1)?;
    let is_set = borrow_state(state)?.mists_glyphs.has(flag);
    state.push(Val::Bool(is_set));
    Ok(1)
}

fn toggle_glyph_filter(state: &mut LuaState) -> LuaResult<u32> {
    let flag = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?.mists_glyphs.toggle(flag);
    Ok(0)
}

/// `SetGlyphFilter(known, unknown, choice)`: choice 1 for major, 2 for minor, 4 for all types.
fn set_glyph_filter(state: &mut LuaState) -> LuaResult<u32> {
    let flag_of = |index, flag| {
        if stack_val(state, index).is_truthy() {
            flag
        } else {
            0
        }
    };
    let status = flag_of(1, KNOWN) | flag_of(2, UNKNOWN);
    let types = match u32::from_stack(state, 3)? {
        1 => MAJOR,
        2 => MINOR,
        3 => PRIME,
        4 => MAJOR | MINOR | PRIME,
        _ => 0,
    };
    borrow_state_mut(state)?.mists_glyphs.filters = status | types;
    Ok(0)
}

/// INFERRED: a part of the name, without regard to case.
fn set_glyph_name_filter(state: &mut LuaState) -> LuaResult<u32> {
    let text = String::from_stack(state, 1)?;
    borrow_state_mut(state)?.mists_glyphs.name_filter = text.to_lowercase();
    Ok(0)
}

/// `C_GlyphInfo.GetGlyphInfoByID(glyphID)`: name, type, known, icon, spell, link.
fn get_glyph_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let Some(glyph) = glyph_by_id(u32::from_stack(state, 1)?) else {
        return Ok(0);
    };
    let is_known = glyph.class_id == borrow_state(state)?.player.class_index;
    let name = create_string(state, glyph.name());
    state.push(name);
    // INFERRED: the link of the first socket of the type.
    let link = create_string(
        state,
        &glyph.link(if glyph.glyph_type == MINOR { 0 } else { 1 }),
    );
    let fields = [
        Val::Num(f64::from(glyph.glyph_type)),
        Val::Bool(is_known),
        Val::Num(f64::from(glyph.icon)),
        Val::Num(f64::from(glyph.spell_id)),
        link,
    ];
    push_all(state, &fields)?;
    Ok(6)
}

/// `C_GlyphInfo.GetGlyphLink(socket, glyphID)`: an empty string without the socket or the glyph.
fn get_glyph_link(state: &mut LuaState) -> LuaResult<u32> {
    let socket = u32::from_stack(state, 1)? as usize;
    let glyph = Option::<u32>::from_stack(state, 2)?.and_then(glyph_by_id);
    let link = match (socket.checked_sub(1), glyph) {
        (Some(index), Some(glyph)) => glyph.link(index),
        _ => String::new(),
    };
    let link = create_string(state, &link);
    state.push(link);
    Ok(1)
}
