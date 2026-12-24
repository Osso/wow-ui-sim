//! Who query routing shared by the legacy and C_FriendList adapters.
//! Explicit response input and the current local Who-list query; no server.
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Debug, Default)]
pub struct WhoRouting {
    pub to_ui: bool,
    pub last_query: Option<String>,
    pub pending: Vec<String>,
    pub ui_results: Vec<String>,
    pub ui_query: Option<String>,
    pub excluded_classes: Vec<i32>,
    pub excluded_races: Vec<i32>,
    /// Last `C_FriendList.SortWho` order; `None` keeps the response order.
    pub sort: Option<WhoSort>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WhoSort {
    pub key: String,
    pub ascending: bool,
}

#[cfg(feature = "client-wrath")]
pub(crate) fn send_who(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    if route_who_response(state, None)? {
        borrow_state_mut(state)?
            .events
            .push_simple("WHO_LIST_UPDATE");
    }
    Ok(0)
}

fn route_who_response(state: &LuaState, destination: Option<bool>) -> LuaResult<bool> {
    let query = String::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.who_routing.last_query = Some(query.clone());
    let response = sim.who_routing.pending.clone();
    let to_ui = destination.unwrap_or(sim.who_routing.to_ui);
    if to_ui {
        sim.who_routing.ui_query = Some(query);
        sim.who_routing.ui_results = response;
    } else {
        sim.system_chat_log.extend(response);
    }
    Ok(to_ui)
}

pub(crate) fn register_c_friend_list(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    use crate::client_profile::ACTIVE;
    if !ACTIVE.ships_api_documentation() {
        return Ok(());
    }
    // Retail FriendListDocumentation.lua:320–330, 400–408;
    // Forever 70707 FriendListDocumentation.lua:330–343, 411–421;
    // Mists, Era, Anniversary :294, 368 (no third argument).
    crate::lua_bridge::table_set_rust_fn_static(state, namespace, "SendWho", c_send_who)?;
    crate::lua_bridge::table_set_rust_fn_static(state, namespace, "SortWho", sort_who)
}

/// `C_FriendList.SendWho(filter, origin?, filters?)`: the optional origin and
/// `SendWhoFilters` are validated; the query routes like the legacy global.
fn c_send_who(state: &mut LuaState) -> LuaResult<u32> {
    if !matches!(stack_val(state, 2), Val::Nil | Val::Num(_)) {
        return Err(runtime_error(
            "C_FriendList.SendWho: origin must be a number",
        ));
    }
    if !matches!(stack_val(state, 3), Val::Nil | Val::Table(_)) {
        return Err(runtime_error(
            "C_FriendList.SendWho: filters must be a SendWhoFilters table",
        ));
    }
    if !friend_list_available(state)? {
        return Ok(0);
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        read_who_exclusions(state)?;
    }
    if route_who_response(state, retail_origin_destination(state))? {
        notify_who_update(state)?;
    }
    Ok(0)
}

fn friend_list_available(state: &LuaState) -> LuaResult<bool> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    return Ok(crate::lua_api::methods::borrow_state(state)?.friend_list_manager_available);
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    {
        let _ = state;
        Ok(true)
    }
}

fn notify_who_update(state: &mut LuaState) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.uses_retail_model() {
        // INFERRED local response on next timer boundary; not native timing evidence (R88h160).
        crate::lua_api::timer_layout::defer_rust_event(
            state,
            dispatch_who_update,
            "who list response",
        )?;
    } else {
        dispatch_who_update(state)?;
    }
    Ok(())
}

fn dispatch_who_update(state: &mut LuaState) -> LuaResult<u32> {
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "WHO_LIST_UPDATE",
        &[],
    )?;
    Ok(0)
}

/// INFERRED: Retail's explicit Social origin targets the results panel;
/// Chat targets chat. Values from SocialConstantsDocumentation.lua:13–16.
fn retail_origin_destination(state: &LuaState) -> Option<bool> {
    if !crate::client_profile::ACTIVE.uses_retail_model() {
        return None;
    }
    match stack_val(state, 2) {
        Val::Num(1.0) => Some(true),
        Val::Num(2.0) => Some(false),
        _ => None,
    }
}

/// INFERRED local stock roster projection, not server search grammar.
pub(crate) fn matches_local_row(name: &str, area: &str, level: i32, query: &str) -> bool {
    if let Some((zone, levels)) = query
        .strip_prefix("z-\"")
        .and_then(|tag| tag.split_once('"'))
    {
        return area.eq_ignore_ascii_case(zone)
            && (levels.trim().is_empty() || level_matches(level, levels.trim()));
    }
    if let Some(exact) = query.strip_prefix("x-") {
        // WHO_TAG_EXACT: ItemRefHandlers.lua sends it for a player link.
        return name.eq_ignore_ascii_case(exact.trim_matches('"'));
    }
    if let Some(zone) = query.strip_prefix("z-") {
        return area.to_lowercase().contains(zone);
    }
    let name_filter = query.strip_prefix("n-").unwrap_or(query).trim_matches('"');
    name.to_lowercase().contains(name_filter)
}

/// INFERRED: WHO_TAG_CLASS, WHO_TAG_RACE and standalone level ranges
/// select the corresponding local roster fields. Other queries retain the
/// original name and zone matching; Forever keeps its structured exclusions.
pub(crate) fn matches_retail_typed_filter(
    class: &str,
    race: &str,
    level: i32,
    query: &str,
) -> Option<bool> {
    if let Some(class_filter) = query.strip_prefix("c-") {
        return Some(matches_class_and_level(class, level, class_filter));
    }
    if let Some(race_filter) = query.strip_prefix("r-") {
        return Some(race.to_lowercase().contains(race_filter.trim_matches('"')));
    }
    parse_level_range(query).map(|range| range.contains(&level))
}

// INFERRED: class plus trailing range intersects the two local predicates.
// Native grammar UNKNOWN (R88h220). Warcraft Wiki's Who List documents
// combined c-"Priest" 30-40 syntax: https://warcraft.wiki.gg/wiki/Who_list
// Preserve the simulator's existing unquoted class selector as well.
fn matches_class_and_level(class: &str, level: i32, filter: &str) -> bool {
    let (class_filter, range) = filter
        .rsplit_once(' ')
        .and_then(|(name, levels)| Some((name, parse_level_range(levels)?)))
        .map_or((filter, None), |(name, range)| (name, Some(range)));
    class
        .to_lowercase()
        .contains(class_filter.trim_matches('"'))
        && range.is_none_or(|range| range.contains(&level))
}

fn level_matches(level: i32, levels: &str) -> bool {
    parse_level_range(levels).is_some_and(|range| range.contains(&level))
}

fn parse_level_range(levels: &str) -> Option<std::ops::RangeInclusive<i32>> {
    let (low, high) = levels.split_once('-')?;
    Some(low.parse::<i32>().ok()?..=high.parse::<i32>().ok()?)
}

/// `C_FriendList.SortWho(sorting, ascending?)` reorders the current results
/// and queues `WHO_LIST_UPDATE`. INFERRED from the Retail column header
/// (`FriendsFrame.lua:2729-2733`), which sorts without refreshing itself.
/// INFERRED: without `ascending`, repeating the current key reverses the
/// order and a new key sorts ascending.
pub(crate) fn sort_who(state: &mut LuaState) -> LuaResult<u32> {
    let key = String::from_stack(state, 1)?;
    let ascending = match stack_val(state, 2) {
        Val::Nil => None,
        Val::Bool(flag) => Some(flag),
        _ => {
            return Err(runtime_error(
                "C_FriendList.SortWho: ascending must be a boolean",
            ));
        }
    };
    if !friend_list_available(state)? {
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    let routing = &mut sim.who_routing;
    let ascending = ascending.unwrap_or_else(
        || !matches!(&routing.sort, Some(sort) if sort.key == key && sort.ascending),
    );
    routing.sort = Some(WhoSort { key, ascending });
    if crate::client_profile::ACTIVE.uses_retail_model() {
        drop(sim);
        notify_who_update(state)?;
    } else {
        sim.events.push_simple("WHO_LIST_UPDATE");
    }
    Ok(0)
}

/// INFERRED: Forever WhoList.lua:301–315 builds exclusion arrays.
fn read_who_exclusions(state: &mut LuaState) -> LuaResult<()> {
    let filters = stack_val(state, 3);
    let classes = read_filter_ids(state, filters, "classIDs")?;
    let races = read_filter_ids(state, filters, "raceIDs")?;
    let mut sim = borrow_state_mut(state)?;
    sim.who_routing.excluded_classes = classes;
    sim.who_routing.excluded_races = races;
    Ok(())
}

fn read_filter_ids(state: &mut LuaState, filters: Val, key: &str) -> LuaResult<Vec<i32>> {
    if filters == Val::Nil {
        return Ok(Vec::new());
    }
    let value = crate::lua_api::methods::table_get(state, filters, key);
    if value == Val::Nil {
        return Ok(Vec::new());
    }
    let Val::Table(reference) = value else {
        return Err(runtime_error(
            "C_FriendList.SendWho: filter IDs must be an array",
        ));
    };
    let table = state
        .gc
        .tables
        .get(reference)
        .ok_or_else(|| runtime_error("Who filter array collected"))?;
    (1..=table.len(&state.gc.string_arena))
        .map(|index| match table.get_int(index as i64) {
            Val::Num(id) if id.fract() == 0.0 => Ok(id as i32),
            _ => Err(runtime_error(
                "C_FriendList.SendWho: filter ID must be an integer",
            )),
        })
        .collect()
}
