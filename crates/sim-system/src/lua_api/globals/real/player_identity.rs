use crate::lua_api::game_data::{RACE_DATA, class_info_by_index};
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

#[cfg(not(feature = "client-wrath"))]
pub const FACTION_GROUP_FLAG_1: u32 = 1;
#[cfg(not(feature = "client-wrath"))]
pub const FACTION_GROUP_FLAG_2: u32 = 2;
#[cfg(not(feature = "client-wrath"))]
pub const FACTION_GROUP_FLAG_4: u32 = 4;

// VERIFIED Retail (pr46-49-decomp-answers.md §R88ap part A.2); Forever is INFERRED
// "R88g9 (native evidence pending)". Native flag priority:
// flag 4 returns 0, flag 2 returns 1, flag 1 returns 0, otherwise -1.
#[cfg(not(feature = "client-wrath"))]
pub fn faction_group_from_flags(flags: u32) -> i32 {
    if flags & FACTION_GROUP_FLAG_4 != 0 {
        0
    } else if flags & FACTION_GROUP_FLAG_2 != 0 {
        1
    } else if flags & FACTION_GROUP_FLAG_1 != 0 {
        0
    } else {
        -1
    }
}

pub fn get_realm_name(state: &mut LuaState) -> LuaResult<u32> {
    let realm = borrow_state(state)?.player.realm_or_default().to_owned();
    let realm = create_string(state, &realm);
    state.push(realm);
    Ok(1)
}

// ConnectionDocumentation.lua:95 (Retail, Forever).
// INFERRED: the selected realm is the player's realm in this simulator.
pub fn selected_realm_name(state: &mut LuaState) -> LuaResult<u32> {
    get_realm_name(state)
}

pub(crate) fn normalized_realm_name(sim: &crate::lua_api::SimState) -> String {
    sim.player
        .realm_or_default()
        .chars()
        .filter(|character| !character.is_whitespace() && *character != '-')
        .collect()
}

pub fn get_normalized_realm_name(state: &mut LuaState) -> LuaResult<u32> {
    let realm = normalized_realm_name(&*borrow_state(state)?);
    let realm = create_string(state, &realm);
    state.push(realm);
    Ok(1)
}

pub fn get_player_info_by_guid(state: &mut LuaState) -> LuaResult<u32> {
    let guid = Option::<String>::from_stack(state, 1)?;
    if guid.as_deref() != Some(borrow_state(state)?.player.guid.as_str()) {
        state.push(Val::Nil);
        return Ok(1);
    }

    let (localized_class, english_class, localized_race, english_race, sex, name, realm) = {
        let sim = borrow_state(state)?;
        let (localized_class, english_class, _) = class_info_by_index(sim.player.class_index);
        let race_index = sim.player.race_index.min(RACE_DATA.len().saturating_sub(1));
        let (localized_race, english_race, _) = RACE_DATA[race_index];
        (
            localized_class,
            english_class,
            localized_race,
            english_race,
            sim.player.sex,
            sim.player.name.clone(),
            sim.player.realm_or_default().to_owned(),
        )
    };

    let localized_class = create_string(state, localized_class);
    let english_class = create_string(state, english_class);
    let localized_race = create_string(state, localized_race);
    let english_race = create_string(state, english_race);
    let name = create_string(state, &name);
    let realm = create_string(state, &realm);

    state.push(localized_class);
    state.push(english_class);
    state.push(localized_race);
    state.push(english_race);
    state.push(Val::Num(sex as f64));
    state.push(name);
    state.push(realm);
    Ok(7)
}

#[cfg(feature = "player-cast-durations")]
pub fn unit_name_from_guid(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    if guid != borrow_state(state)?.player.guid {
        return Ok(0);
    }
    let (name, realm) = {
        let sim = borrow_state(state)?;
        (
            sim.player.name.clone(),
            sim.player.realm_or_default().to_owned(),
        )
    };
    let name = create_string(state, &name);
    let realm = create_string(state, &realm);
    state.push(name);
    state.push(realm);
    Ok(2)
}

#[cfg(feature = "player-cast-durations")]
pub fn unit_class_from_guid(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    if guid != borrow_state(state)?.player.guid {
        return Ok(0);
    }
    let (localized, token, id) = class_info_by_index(borrow_state(state)?.player.class_index);
    let localized = create_string(state, localized);
    let token = create_string(state, token);
    state.push(localized);
    state.push(token);
    state.push(Val::Num(id as f64));
    Ok(3)
}

#[cfg(modern_retail_api)]
pub fn regional_unique_names_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.player.regional_unique_names_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(modern_retail_api)]
pub fn can_port_graveyard(state: &mut LuaState) -> LuaResult<u32> {
    let available = borrow_state(state)?.player.can_port_graveyard;
    state.push(Val::Bool(available));
    Ok(1)
}
