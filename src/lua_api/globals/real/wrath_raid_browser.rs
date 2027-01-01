//! The Raid Browser of Wrath: the players that look for the searched raid, and the player's own
//! listing. Other players have no client here, so `A_Admin` supplies their listings.
//!
//! Consumer: `LFRFrame.lua:485-690`.

use crate::c_api::helpers::checked;
use crate::lua_api::SimState;
use crate::lua_api::globals::battlefield_lfg_probes::is_listed_for_raids;
use crate::lua_api::globals::group_queries::class_info;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val, runtime_error};
use std::cmp::Ordering;

#[derive(Debug, Default)]
pub struct RaidBrowser {
    searched_raid: Option<i32>,
    listings: Vec<RaidListing>,
    /// The sorted column and whether its order is reversed.
    sort: Option<(SortColumn, bool)>,
}

/// A player or, with members, the leader of a raid.
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct RaidListing {
    /// The raids for which the player is listed (`GetLFRChoiceOrder`).
    raids: Vec<i32>,
    name: String,
    level: i32,
    area_name: String,
    class_name: String,
    /// A key of `RAID_CLASS_COLORS`.
    class: String,
    comment: String,
    tank: bool,
    healer: bool,
    damage: bool,
    members: Vec<RaidMember>,
    encounters: Vec<Encounter>,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct RaidMember {
    name: String,
    level: i32,
    relationship: Option<Relationship>,
    class_name: String,
    area_name: String,
    comment: String,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
enum Relationship {
    Friend,
    Ignored,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Encounter {
    name: String,
    texture: String,
    killed: bool,
}

/// The `sortType` of a column button (`LFRFrame.xml:708-802`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortColumn {
    Name,
    Level,
    Class,
    Tank,
    Healer,
    Damage,
    Group,
}

impl SortColumn {
    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "name" => Self::Name,
            "level" => Self::Level,
            "class" => Self::Class,
            "tank" => Self::Tank,
            "healer" => Self::Healer,
            "damage" => Self::Damage,
            "group" => Self::Group,
            _ => return None,
        })
    }

    /// Names and classes from A, the highest level and the players with the role first.
    fn compare(self, left: &RaidListing, right: &RaidListing) -> Ordering {
        match self {
            Self::Name => left.name.cmp(&right.name),
            Self::Level => right.level.cmp(&left.level),
            Self::Class => left.class_name.cmp(&right.class_name),
            Self::Tank => right.tank.cmp(&left.tank),
            Self::Healer => right.healer.cmp(&left.healer),
            Self::Damage => right.damage.cmp(&left.damage),
            Self::Group => right.members.len().cmp(&left.members.len()),
        }
    }
}

const FUNCTIONS: &[(&str, RustFn)] = &[
    ("IsListedInLFR", is_listed),
    ("RefreshLFGList", |state| {
        checked::<()>(state)?;
        update_list(state)
    }),
    ("SearchLFGGetEncounterResults", encounter_result),
    ("SearchLFGGetJoinedID", searched_raid),
    ("SearchLFGGetNumResults", result_count),
    ("SearchLFGGetPartyResults", member_result),
    ("SearchLFGGetResults", search_result),
    ("SearchLFGJoin", search_raid),
    ("SearchLFGLeave", leave_search),
    ("SearchLFGSort", sort_results),
];

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    FUNCTIONS
        .iter()
        .try_for_each(|&(name, function)| LuaApiMut::register_function(lua, name, function))
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetRaidBrowserListings", supply)
}

/// `A_Admin.SetRaidBrowserListings(json)` replaces the listings of the other players.
fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let listings = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid raid listings: {error}")))?;
    borrow_state_mut(state)?.wrath_legacy.raid_browser.listings = listings;
    update_list(state)
}

fn update_list(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "UPDATE_LFG_LIST", &[])?;
    Ok(0)
}

fn is_listed(state: &mut LuaState) -> LuaResult<u32> {
    let listed = is_listed_for_raids(&*borrow_state(state)?);
    state.push(Val::Bool(listed));
    Ok(1)
}

/// `SearchLFGJoin(typeID, lfgID)`.
fn search_raid(state: &mut LuaState) -> LuaResult<u32> {
    let (_, raid) = <(i32, i32)>::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .wrath_legacy
        .raid_browser
        .searched_raid = Some(raid);
    update_list(state)
}

fn leave_search(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .wrath_legacy
        .raid_browser
        .searched_raid = None;
    update_list(state)
}

fn searched_raid(state: &mut LuaState) -> LuaResult<u32> {
    let raid = borrow_state(state)?.wrath_legacy.raid_browser.searched_raid;
    state.push(raid.map_or(Val::Nil, |raid| Val::Num(f64::from(raid))));
    Ok(1)
}

/// INFERRED: a second click on the same column reverses its order.
fn sort_results(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    if let Some(column) = SortColumn::from_name(&name) {
        let sort = &mut borrow_state_mut(state)?.wrath_legacy.raid_browser.sort;
        let reversed = matches!(*sort, Some((last, false)) if last == column);
        *sort = Some((column, reversed));
    }
    update_list(state)
}

/// The listings for the searched raid in the order of the window.
fn results(sim: &SimState) -> Vec<RaidListing> {
    let browser = &sim.wrath_legacy.raid_browser;
    let Some(raid) = browser.searched_raid else {
        return Vec::new();
    };
    let own = is_listed_for_raids(sim).then(|| own_listing(sim));
    let mut rows: Vec<_> = own
        .iter()
        .chain(&browser.listings)
        .filter(|row| row.raids.contains(&raid))
        .cloned()
        .collect();
    if let Some((column, reversed)) = browser.sort {
        rows.sort_by(|left, right| {
            let order = column.compare(left, right);
            if reversed { order.reverse() } else { order }
        });
    }
    rows
}

/// The window grays this row out (`LFRFrame.lua`, `name == UnitName("player")`).
fn own_listing(sim: &SimState) -> RaidListing {
    let (class_name, class, _) = class_info(sim.player.class_index);
    RaidListing {
        raids: sim
            .lfg_queued_dungeons
            .values()
            .flatten()
            .copied()
            .collect(),
        name: sim.player.name.clone(),
        level: sim.player.level,
        area_name: sim.world.zone_name.clone(),
        class_name: class_name.to_owned(),
        class: class.to_owned(),
        comment: sim.lfg_comment.clone(),
        tank: sim.lfg_roles.tank,
        healer: sim.lfg_roles.healer,
        damage: sim.lfg_roles.dps,
        ..Default::default()
    }
}

fn result_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = results(&*borrow_state(state)?).len();
    // The shown rows and all rows. INFERRED: the limit of the server is not modeled.
    state.push(Val::Num(count as f64));
    state.push(Val::Num(count as f64));
    Ok(2)
}

fn read_listing(state: &LuaState) -> LuaResult<Option<RaidListing>> {
    let index = i32::from_stack(state, 1)?;
    let rows = results(&*borrow_state(state)?);
    Ok(pick(rows, index))
}

fn pick<T>(rows: Vec<T>, index: i32) -> Option<T> {
    let index = usize::try_from(index - 1).ok()?;
    rows.into_iter().nth(index)
}

fn search_result(state: &mut LuaState) -> LuaResult<u32> {
    let Some(row) = read_listing(state)? else {
        return Ok(0);
    };
    let killed = row.encounters.iter().filter(|row| row.killed).count();
    let texts = [
        &row.name,
        &row.area_name,
        &row.class_name,
        &row.comment,
        &row.class,
    ];
    let [name, area_name, class_name, comment, class] =
        texts.map(|text| create_string(state, text));
    for value in [
        name,
        Val::Num(row.level.into()),
        area_name,
        class_name,
        comment,
        Val::Num(row.members.len() as f64),
        // The status is UNKNOWN; no stock file reads it.
        Val::Nil,
        class,
        Val::Num(row.encounters.len() as f64),
        Val::Num(killed as f64),
        // INFERRED: the row of a raid is its leader.
        Val::Bool(!row.members.is_empty()),
        Val::Bool(row.tank),
        Val::Bool(row.healer),
        Val::Bool(row.damage),
    ] {
        state.push(value);
    }
    Ok(14)
}

fn member_result(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 2)?;
    let member = read_listing(state)?.and_then(|row| pick(row.members, index));
    let Some(member) = member else {
        return Ok(0);
    };
    let texts = [
        &member.name,
        &member.class_name,
        &member.area_name,
        &member.comment,
    ];
    let [name, class_name, area_name, comment] = texts.map(|text| create_string(state, text));
    let relationship = match member.relationship {
        Some(Relationship::Friend) => create_string(state, "friend"),
        Some(Relationship::Ignored) => create_string(state, "ignored"),
        None => Val::Nil,
    };
    for value in [
        name,
        Val::Num(member.level.into()),
        relationship,
        class_name,
        area_name,
        comment,
    ] {
        state.push(value);
    }
    Ok(6)
}

fn encounter_result(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 2)?;
    let encounter = read_listing(state)?.and_then(|row| pick(row.encounters, index));
    let Some(encounter) = encounter else {
        return Ok(0);
    };
    for text in [&encounter.name, &encounter.texture] {
        let text = create_string(state, text);
        state.push(text);
    }
    state.push(Val::Bool(encounter.killed));
    Ok(3)
}
