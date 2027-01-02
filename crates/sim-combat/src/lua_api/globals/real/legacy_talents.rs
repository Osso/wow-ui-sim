//! Legacy talent globals of the Vanilla, TBC and Wrath talent frames.
//!
//! Native 12340 cached talent-group selection (TalentInfo_Scripts.cpp:583–595).
//! Scenario-supplied Wrath rows replace the catalog of `c_api::classic_talents`.
use crate::c_api::classic_talents::{self, catalog};
#[cfg(feature = "client-wrath")]
use crate::lua_api::globals::real::texture_result::push_texture;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// Queries that every legacy talent frame calls. Vanilla and TBC define
/// `GetTalentInfo`, `GetTalentTabInfo` and `GetActiveTalentGroup` themselves in
/// Blizzard_DeprecatedSpecialization.
pub fn register_shared(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetNumTalentGroups", get_num_talent_groups)?;
    LuaApiMut::register_function(lua, "GetUnspentTalentPoints", get_unspent_talent_points)?;
    LuaApiMut::register_function(lua, "GetNumTalentTabs", get_num_talent_tabs)?;
    LuaApiMut::register_function(lua, "GetNumTalents", get_num_talents)?;
    LuaApiMut::register_function(lua, "GetTalentPrereqs", get_talent_prereqs)?;
    LuaApiMut::register_function(
        lua,
        "GetGroupPreviewTalentPointsSpent",
        get_group_preview_points,
    )?;
    super::legacy_talent_actions::register(lua)
}

#[cfg(feature = "client-wrath")]
pub fn register_wrath(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetActiveTalentGroup", get_active_talent_group)?;
    LuaApiMut::register_function(lua, "GetGlyphSocketInfo", get_glyph_socket_info)?;
    LuaApiMut::register_function(lua, "GetNumGlyphSockets", get_num_glyph_sockets)?;
    LuaApiMut::register_function(lua, "GetTalentTabInfo", get_talent_tab_info)?;
    LuaApiMut::register_function(lua, "GetTalentInfo", get_talent_info)?;
    register_shared(lua)
}

#[cfg(feature = "client-wrath")]
fn get_active_talent_group(state: &mut LuaState) -> LuaResult<u32> {
    let inspect = string_to_bool(state, stack_val(state, 1));
    let pet = string_to_bool(state, stack_val(state, 2));
    let group = {
        let sim = borrow_state(state)?;
        if inspect {
            sim.wrath_legacy.inspected_talent_group + 1
        } else if pet {
            1
        } else {
            classic_talents::active_group(&sim)
        }
    };
    state.push(Val::Num(group as f64));
    Ok(1)
}

fn get_num_talent_groups(state: &mut LuaState) -> LuaResult<u32> {
    let inspect = string_to_bool(state, stack_val(state, 1));
    let pet = string_to_bool(state, stack_val(state, 2));
    let count = {
        let sim = borrow_state(state)?;
        other_group_count(&sim, inspect, pet)
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

#[cfg(feature = "client-wrath")]
fn other_group_count(sim: &crate::lua_api::state::SimState, inspect: bool, pet: bool) -> u32 {
    let counts = &sim.wrath_legacy.talent_group_counts;
    if inspect {
        counts.inspected
    } else if pet {
        u32::from(counts.pet_tab_present && counts.pet_tab_count != 0)
    } else {
        classic_talents::group_count(sim)
    }
}

/// Vanilla and TBC have no pet talents, and no inspected talents are modeled.
#[cfg(not(feature = "client-wrath"))]
fn other_group_count(sim: &crate::lua_api::state::SimState, inspect: bool, pet: bool) -> u32 {
    if inspect || pet {
        0
    } else {
        classic_talents::group_count(sim)
    }
}

// Wrath consumers: Blizzard_GlyphUI.lua:65 and Blizzard_TalentUI.lua:499.
// Signatures: data/third-party/warcraft-wiki/patch-api/sources/3.1.0-api-changes.txt:24,34.
// Return semantics follow the aso 3.3.5a decompilation comparison; absent
// scenario inputs are empty or zero, not a native initialization claim.
fn selected_group(state: &LuaState, index: i32) -> LuaResult<u32> {
    match stack_val(state, index) {
        Val::Num(value) => Ok(value as u32),
        _ => Ok(classic_talents::active_group(&*borrow_state(state)?)),
    }
}

#[cfg(feature = "client-wrath")]
fn get_glyph_socket_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = match stack_val(state, 1) {
        Val::Num(value) if (1.0..=6.0).contains(&value) => value as u32,
        Val::Num(_) => return Ok(0),
        _ => {
            return Err(rilua::runtime_error(
                "GetGlyphSocketInfo expects a numeric index",
            ));
        }
    };
    let group = selected_group(state, 2)?;
    let socket = borrow_state(state)?
        .wrath_glyph_sockets
        .get(&(group, index))
        .cloned();
    let Some(socket) = socket else {
        return Ok(0);
    };
    push_glyph_socket_info(state, &socket);
    Ok(4)
}

#[cfg(feature = "client-wrath")]
fn push_glyph_socket_info(state: &mut LuaState, socket: &crate::lua_api::state::WrathGlyphSocket) {
    let has_glyph = socket.glyph_spell_id.is_some();
    state.push(if socket.enabled {
        Val::Num(1.0)
    } else {
        Val::Nil
    });
    state.push(
        socket
            .glyph_type
            .map_or(Val::Nil, |value| Val::Num(value as f64)),
    );
    state.push(
        socket
            .glyph_spell_id
            .filter(|_| has_glyph)
            .map_or(Val::Nil, |value| Val::Num(value as f64)),
    );
    let icon = socket.icon.as_deref().filter(|_| has_glyph);
    let icon = icon.map_or(Val::Nil, |value| {
        Val::Str(state.gc.intern_string(value.as_bytes()))
    });
    state.push(icon);
}

#[cfg(feature = "client-wrath")]
fn get_num_glyph_sockets(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(6.0));
    Ok(1)
}

fn get_unspent_talent_points(state: &mut LuaState) -> LuaResult<u32> {
    let inspect = string_to_bool(state, stack_val(state, 1));
    let pet = string_to_bool(state, stack_val(state, 2));
    let points = if inspect || pet {
        // No inspected or pet group is supplied in this scenario model.
        0
    } else {
        let group = selected_group(state, 3)?;
        classic_talents::unspent_points(&*borrow_state(state)?, group)
    };
    state.push(Val::Num(points as f64));
    Ok(1)
}

// Wrath show consumers: TalentFrameBase.lua:118,139,163,195,526,568,573.
// Signatures: 3.1.0-api-changes.txt:25-27,32; 2.3.0-api-changes.txt:86,88.
// Return shapes follow the aso 3.3.5a comparison (TalentInfo_Scripts.cpp:48–164,271–457).
// Inspect and pet inputs are not supplied by this scenario model.
fn one_based_index(state: &LuaState, index: i32) -> LuaResult<Option<u32>> {
    match stack_val(state, index) {
        Val::Num(value) if value >= 1.0 => Ok(Some(value as u32)),
        Val::Num(_) => Ok(None),
        _ => Err(rilua::runtime_error(
            "Wrath talent query requires a numeric index",
        )),
    }
}

#[cfg(feature = "client-wrath")]
fn push_string(state: &mut LuaState, value: &str) {
    let string = state.gc.intern_string(value.as_bytes());
    state.push(Val::Str(string));
}

#[cfg(feature = "client-wrath")]
fn push_optional_string(state: &mut LuaState, value: Option<&str>) {
    match value {
        Some(value) => push_string(state, value),
        None => state.push(Val::Nil),
    }
}

fn push_flag(state: &mut LuaState, value: bool) {
    state.push(if value { Val::Num(1.0) } else { Val::Nil });
}

fn is_other_unit(state: &LuaState, inspect: i32, pet: i32) -> bool {
    string_to_bool(state, stack_val(state, inspect)) || string_to_bool(state, stack_val(state, pet))
}

/// The player class tab, unless the scenario supplies this group.
fn default_tab(
    state: &LuaState,
    group: u32,
    index: u32,
) -> LuaResult<Option<&'static catalog::Tab>> {
    let sim = borrow_state(state)?;
    let supplied = sim.wrath_talent_tabs.keys().any(|(g, _)| *g == group)
        || sim.wrath_talent_rows.keys().any(|(g, _)| *g == group);
    if supplied || group > classic_talents::group_count(&sim) {
        return Ok(None);
    }
    Ok(catalog::class_tab(classic_talents::class_id(&sim), index))
}

fn get_num_talent_tabs(state: &mut LuaState) -> LuaResult<u32> {
    let count = if is_other_unit(state, 1, 2) {
        0
    } else {
        let sim = borrow_state(state)?;
        let group = classic_talents::active_group(&sim);
        let supplied = sim
            .wrath_talent_tabs
            .keys()
            .filter(|(g, _)| *g == group)
            .count();
        let class_tabs = catalog::class_tabs(classic_talents::class_id(&sim)).count();
        drop(sim);
        if default_tab(state, group, 1)?.is_some() {
            class_tabs
        } else {
            supplied
        }
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

#[cfg(feature = "client-wrath")]
fn get_talent_tab_info(state: &mut LuaState) -> LuaResult<u32> {
    let tab = one_based_index(state, 1)?;
    let group = selected_group(state, 4)?;
    let record = if is_other_unit(state, 2, 3) {
        None
    } else {
        let sim = borrow_state(state)?;
        tab.and_then(|tab| sim.wrath_talent_tabs.get(&(group, tab)).cloned())
    };
    if record.is_none() && !is_other_unit(state, 2, 3) {
        if let Some(tab) = tab
            .and_then(|index| default_tab(state, group, index).transpose())
            .transpose()?
        {
            push_default_tab_info(state, group, tab)?;
            return Ok(5);
        }
    }
    let Some(record) = record else {
        for value in [Val::Nil, Val::Nil, Val::Num(0.0), Val::Nil, Val::Num(0.0)] {
            state.push(value);
        }
        return Ok(5);
    };
    push_string(state, &record.name);
    push_optional_string(state, record.icon.as_deref());
    state.push(Val::Num(record.points_spent as f64));
    push_string(state, &record.background);
    state.push(Val::Num(record.preview_points_spent as f64));
    Ok(5)
}

#[cfg(feature = "client-wrath")]
fn push_default_tab_info(state: &mut LuaState, group: u32, tab: &catalog::Tab) -> LuaResult<()> {
    use classic_talents::Ranks;
    let (spent, total) = {
        let sim = borrow_state(state)?;
        let talents = &sim.classic_talents;
        (
            talents.points_in_tab(group, tab, Ranks::Learned),
            talents.points_in_tab(group, tab, Ranks::Preview),
        )
    };
    push_string(state, tab.name);
    push_texture(state, tab.icon);
    state.push(Val::Num(spent as f64));
    push_string(state, tab.background);
    state.push(Val::Num((total - spent) as f64));
    Ok(())
}

fn get_num_talents(state: &mut LuaState) -> LuaResult<u32> {
    let tab = one_based_index(state, 1)?;
    let count = if is_other_unit(state, 2, 3) {
        0
    } else {
        let sim = borrow_state(state)?;
        let group = classic_talents::active_group(&sim);
        let supplied = tab
            .and_then(|tab| sim.wrath_talent_rows.get(&(group, tab)))
            .map_or(0, Vec::len);
        drop(sim);
        match tab {
            Some(index) => {
                default_tab(state, group, index)?.map_or(supplied, |tab| tab.talents.len())
            }
            None => 0,
        }
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn supplied_rows(state: &LuaState) -> LuaResult<Vec<crate::lua_api::state::WrathTalentRow>> {
    let Some(tab) = one_based_index(state, 1)? else {
        return Ok(Vec::new());
    };
    if is_other_unit(state, 3, 4) {
        return Ok(Vec::new());
    }
    let group = selected_group(state, 5)?;
    if default_tab(state, group, tab)?.is_some() {
        return Ok(classic_talents::rows(&*borrow_state(state)?, group, tab));
    }
    Ok(borrow_state(state)?
        .wrath_talent_rows
        .get(&(group, tab))
        .cloned()
        .unwrap_or_default())
}

#[cfg(feature = "client-wrath")]
fn get_talent_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = one_based_index(state, 2)?;
    let rows = supplied_rows(state)?;
    let row = index.and_then(|index| rows.get((index - 1) as usize));
    let Some(row) = row else {
        for value in [
            Val::Nil,
            Val::Nil,
            Val::Num(1.0),
            Val::Num(1.0),
            Val::Num(0.0),
            Val::Num(0.0),
            Val::Num(0.0),
            Val::Nil,
            Val::Num(0.0),
            Val::Nil,
        ] {
            state.push(value);
        }
        return Ok(10);
    };
    push_string(state, &row.name);
    let tab = one_based_index(state, 1)?;
    let group = selected_group(state, 5)?;
    let default_icon = match (tab, index) {
        (Some(tab), Some(index)) if !is_other_unit(state, 3, 4) => default_tab(state, group, tab)?
            .and_then(|tab| tab.talents.get((index - 1) as usize))
            .map(|talent| talent.icon),
        _ => None,
    };
    if let Some(icon) = default_icon {
        push_texture(state, icon);
    } else {
        push_optional_string(state, row.icon.as_deref());
    }
    state.push(Val::Num(row.tier as f64));
    state.push(Val::Num(row.column as f64));
    state.push(Val::Num(row.rank as f64));
    state.push(Val::Num(row.max_rank as f64));
    push_flag(state, row.exceptional);
    push_flag(state, row.meets_prereq);
    state.push(Val::Num(row.preview_rank as f64));
    push_flag(state, row.meets_preview_prereq);
    Ok(10)
}

fn get_talent_prereqs(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = one_based_index(state, 2)? else {
        return Ok(0);
    };
    let rows = supplied_rows(state)?;
    let Some(row) = rows.get((index - 1) as usize) else {
        return Ok(0);
    };
    let mut count = 0;
    for prerequisite in row.prerequisites.iter().take(3) {
        let Some(target) = prerequisite
            .talent_index
            .checked_sub(1)
            .and_then(|i| rows.get(i as usize))
        else {
            continue;
        };
        state.push(Val::Num(target.tier as f64));
        state.push(Val::Num(target.column as f64));
        push_flag(state, target.rank >= prerequisite.required_rank);
        push_flag(state, target.preview_rank >= prerequisite.required_rank);
        count += 4;
    }
    Ok(count)
}

fn get_group_preview_points(state: &mut LuaState) -> LuaResult<u32> {
    let points = if string_to_bool(state, stack_val(state, 1)) {
        0
    } else {
        let group = selected_group(state, 2)?;
        let sim = borrow_state(state)?;
        let supplied: u32 = sim
            .wrath_talent_tabs
            .iter()
            .filter(|((g, _), _)| *g == group)
            .map(|(_, tab)| tab.preview_points_spent)
            .sum();
        supplied + sim.classic_talents.pending_points(group)
    };
    state.push(Val::Num(points as f64));
    Ok(1)
}

/// LoadXML StringToBOOL, not Lua truthiness and not numeric-string coercion.
fn string_to_bool(state: &LuaState, value: Val) -> bool {
    match value {
        Val::Bool(value) => value,
        Val::Num(value) => value as i32 != 0,
        Val::Str(reference) => {
            let Some(string) = state.gc.string_arena.get(reference) else {
                return false;
            };
            let bytes = string.data();
            matches!(bytes.first(), Some(b'1'..=b'9' | b'T' | b'Y' | b't' | b'y'))
                || bytes.eq_ignore_ascii_case(b"on")
                || bytes.eq_ignore_ascii_case(b"enabled")
        }
        _ => false,
    }
}
