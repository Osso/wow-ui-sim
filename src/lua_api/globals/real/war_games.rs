//! War games: the list of the Mists PvP window (`Blizzard_PVPUI/Mists/Blizzard_PVPUI.lua:929-1150`)
//! and the requests. Native rules: clean room answer 534 for Mists, INFERRED for the other clients.

#[cfg(modern_retail_api)]
use crate::c_api::{
    c_pvp::rated_queues::group_size,
    helpers::{checked, push_false},
    number_argument::truncated_integer,
};
#[cfg(modern_retail_api)]
use crate::lua_api::globals::group_queries::relationships::is_group_leader;
#[cfg(modern_retail_api)]
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string_static};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use sim_data_profile::battleground_row::WarGameRow;
use sim_data_profile::war_games::WAR_GAMES;

/// `BattlemasterList` rows for all arenas and for the random battleground.
const RANDOM_ROWS: [u32; 2] = [6, 32];

/// The kinds of `BattlemasterList`: 0 and 1 on the classic clients, the instance types 3 and 4
/// in the 12.x tables. INFERRED: `GetWarGameTypeInfo` gives the kind of the table.
const FIRST_KIND: u8 = if cfg!(modern_retail_api) { 3 } else { 0 };

/// The rows of the last `UpdateWarGamesList` and what the player did with the list.
#[derive(Default)]
pub(crate) struct WarGames {
    rows: Vec<&'static WarGameRow>,
    battlegrounds_collapsed: bool,
    arenas_collapsed: bool,
    selected_id: Option<u32>,
}

#[derive(Clone, Copy)]
enum Line {
    Header { is_arena: bool, collapsed: bool },
    Row(&'static WarGameRow),
}

impl WarGames {
    fn lines(&self) -> Vec<Line> {
        let groups = [
            (false, self.battlegrounds_collapsed),
            (true, self.arenas_collapsed),
        ];
        groups
            .into_iter()
            .flat_map(|(is_arena, collapsed)| self.group_lines(is_arena, collapsed))
            .collect()
    }

    fn group_lines(&self, is_arena: bool, collapsed: bool) -> Vec<Line> {
        let rows = self.rows.iter().copied();
        let rows = rows.filter(|row| row.is_arena == is_arena);
        let mut lines: Vec<_> = rows.map(Line::Row).collect();
        if !lines.is_empty() {
            lines.insert(
                0,
                Line::Header {
                    is_arena,
                    collapsed,
                },
            );
        }
        if collapsed {
            lines.truncate(1);
        }
        lines
    }

    fn line(&self, index: i32) -> Option<Line> {
        let row = usize::try_from(index).ok()?.checked_sub(1)?;
        self.lines().get(row).copied()
    }

    /// Index of the selected row in the visible list; 0 without one.
    fn selected_index(&self) -> usize {
        self.lines()
            .iter()
            .position(|line| matches!(line, Line::Row(row) if Some(row.id) == self.selected_id))
            .map_or(0, |position| position + 1)
    }

    fn set_collapsed(&mut self, index: i32, collapsed: bool) {
        match self.line(index) {
            Some(Line::Header { is_arena: true, .. }) => self.arenas_collapsed = collapsed,
            Some(Line::Header { .. }) => self.battlegrounds_collapsed = collapsed,
            _ => {}
        }
    }
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "UpdateWarGamesList", update_list)?;
    LuaApiMut::register_function(lua, "GetNumWarGameTypes", count)?;
    LuaApiMut::register_function(lua, "GetWarGameTypeInfo", info)?;
    LuaApiMut::register_function(lua, "GetSelectedWarGameType", selected)?;
    LuaApiMut::register_function(lua, "SetSelectedWarGameType", select)?;
    LuaApiMut::register_function(lua, "ExpandWarGameHeader", expand)?;
    LuaApiMut::register_function(lua, "CollapseWarGameHeader", collapse)?;
    LuaApiMut::register_function(lua, "StartWarGame", start)?;
    LuaApiMut::register_function(lua, "StartWarGameByName", request_by_name)?;
    LuaApiMut::register_function(lua, "StartSpectatorWarGame", request_by_name)?;
    // Retail SlashCommandsOverrides.lua:242,270.
    #[cfg(modern_retail_api)]
    for name in [
        "StartSoloShuffleWarGameByName",
        "StartSpectatorSoloShuffleWarGame",
    ] {
        LuaApiMut::register_function(lua, name, request_by_name)?;
    }
    #[cfg(modern_retail_api)]
    {
        LuaApiMut::register_function(lua, "CanInitiateWarGame", can_initiate)?;
        // No war game starts here: no queue node and no war game in progress.
        LuaApiMut::register_function(lua, "GetWarGameQueueStatus", checked::<()>)?;
        LuaApiMut::register_function(lua, "IsWargame", push_false::<()>)?;
    }
    LuaApiMut::register_function(lua, "WarGameRespond", respond)?;
    Ok(())
}

/// `CanInitiateWarGame(index) -> canInitiate, minPlayers, maxPlayers` (clean-room answer 651f).
/// INFERRED: the leader of a group with a permitted size can start the game.
#[cfg(modern_retail_api)]
fn can_initiate(state: &mut LuaState) -> LuaResult<u32> {
    let index = coerce_number(state, stack_val(state, 1)).unwrap_or(0.0);
    let index = truncated_integer(index)?;
    let (allowed, sizes) = {
        let sim = borrow_state(state)?;
        match sim.war_games.line(index) {
            Some(Line::Row(row)) => {
                let sizes = [f64::from(row.min_players), f64::from(row.max_players)];
                let size = f64::from(group_size(&sim));
                let fits = (sizes[0]..=sizes[1]).contains(&size);
                (fits && is_group_leader(&sim, "player"), sizes)
            }
            _ => (false, [0.0; 2]),
        }
    };
    state.push(Val::Bool(allowed));
    for size in sizes {
        state.push(Val::Num(size));
    }
    Ok(3)
}

/// The player condition of a row is not evaluated, as in the battleground list.
fn update_list(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let level = sim.player.level;
    sim.war_games.rows = WAR_GAMES
        .iter()
        .filter(|row| {
            let mut brackets = row.levels.iter();
            brackets.any(|&(low, high)| (low..=high).contains(&level))
        })
        .collect();
    Ok(0)
}

fn count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.war_games.lines().len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let line = borrow_state(state)?.war_games.line(index);
    match line {
        None => Ok(0),
        Some(Line::Header {
            is_arena,
            collapsed,
        }) => {
            let header = create_string_static(state, "header");
            state.push(header);
            state.push(Val::Num(if is_arena { 4.0 } else { 3.0 }));
            state.push(Val::Bool(collapsed));
            Ok(3)
        }
        Some(Line::Row(row)) => push_row(state, row),
    }
}

fn push_row(state: &mut LuaState, row: &'static WarGameRow) -> LuaResult<u32> {
    let name = create_string_static(state, row.name);
    state.push(name);
    let kind = u8::from(row.is_arena) + FIRST_KIND;
    state.push(Val::Num(f64::from(kind)));
    state.push(Val::Bool(false));
    state.push(Val::Num(row.id.into()));
    state.push(Val::Num(row.min_players.into()));
    state.push(Val::Num(row.max_players.into()));
    state.push(Val::Bool(RANDOM_ROWS.contains(&row.id)));
    state.push(match row.icon {
        0 => Val::Nil,
        icon => Val::Num(icon.into()),
    });
    for description in [row.short_description, row.long_description] {
        let description = match description {
            "" => Val::Nil,
            text => create_string_static(state, text),
        };
        state.push(description);
    }
    Ok(10)
}

fn selected(state: &mut LuaState) -> LuaResult<u32> {
    let index = borrow_state(state)?.war_games.selected_index();
    state.push(Val::Num(index as f64));
    Ok(1)
}

fn select(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(Line::Row(row)) = sim.war_games.line(index) {
        sim.war_games.selected_id = Some(row.id);
    }
    Ok(0)
}

fn expand(state: &mut LuaState) -> LuaResult<u32> {
    set_collapsed(state, false)
}

fn collapse(state: &mut LuaState) -> LuaResult<u32> {
    set_collapsed(state, true)
}

fn set_collapsed(state: &mut LuaState, collapsed: bool) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .war_games
        .set_collapsed(index, collapsed);
    Ok(0)
}

/// `StartWarGame(target, name)`: the request goes to the server and gives no local event.
fn start(state: &mut LuaState) -> LuaResult<u32> {
    let (Val::Str(_), Val::Str(_)) = (stack_val(state, 1), stack_val(state, 2)) else {
        return Ok(0);
    };
    let target = String::from_stack(state, 1)?;
    let has_target = existing_guid_for_unit(&*borrow_state(state)?, &target).is_some();
    if !has_target {
        dispatch_named_game_error(
            state,
            "LE_GAME_ERR_GENERIC_NO_TARGET",
            "ERR_GENERIC_NO_TARGET",
        )?;
    }
    Ok(0)
}

/// The slash commands `/wargame` and `/spectatorwargame` name the players; only the server
/// knows them. INFERRED: no local event, as for `StartWarGame`.
fn request_by_name(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// The answer goes to the server and gives no local event.
fn respond(state: &mut LuaState) -> LuaResult<u32> {
    match stack_val(state, 1) {
        Val::Nil => Err(runtime_error("Usage: WarGameRespond(accept)")),
        _ => Ok(0),
    }
}
