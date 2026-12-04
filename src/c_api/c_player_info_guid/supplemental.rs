//! INFERRED player queries using the unit roster and supplied character facts.
//! Retail PlayerLocationDocumentation.lua:26,43,58,73,88,103;
//! Forever:26,43,59,74,89,104; both profile's
//! PlayerInfoDocumentation.lua:11,39,224,248,277,313.

use crate::lua_api::game_data::class_info_by_index;
use crate::lua_api::globals::{
    group_queries::relationships::unit_is_connected_in_state,
    targeting_verbs::resolve_unit_snapshot,
    unit_misc::{existing_guid_for_unit, unit_token_for_guid},
    unit_probes::resolve_unit_is_player,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, table_get, val_to_string,
};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

#[derive(Debug, Clone, Copy, Default)]
pub struct RemotePlayerIdentity {
    pub race_id: Option<u32>,
    pub sex: Option<i32>,
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    #[cfg(feature = "client-retail")]
    table_set_rust_fn_static(state, state.global, "UnitIsSameServer", unit_is_same_server)?;
    register_location_queries(state, namespace)?;
    register_character_queries(state, namespace)
}

fn register_location_queries(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for (name, method) in [
        ("GetClass", get_class as rilua::RustFn),
        ("GetName", get_name),
        ("GetRace", get_race),
        ("GetSex", get_sex),
        ("IsConnected", is_connected),
        ("UnitIsSameServer", is_same_server),
    ] {
        table_set_rust_fn_static(state, namespace, name, method)?;
    }
    Ok(())
}

fn register_character_queries(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for (name, method) in [
        (
            "CanPlayerEnterChromieTime",
            can_enter_chromie_time as rilua::RustFn,
        ),
        ("IsPlayerInChromieTime", in_chromie_time),
        ("CanUseItem", can_use_item),
        ("IsDisplayRaceNative", is_display_race_native),
        ("IsMirrorImage", is_mirror_image),
        ("IsReturningCharacter", is_returning_character),
    ] {
        table_set_rust_fn_static(state, namespace, name, method)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetRemotePlayerIdentity", set_remote_identity)?
        .set_function("SetPlayerChromieEligibility", set_chromie_eligibility)?
        .set_function("SetPlayerPresentation", set_presentation)?
        .set_function("SetReturningCharacter", set_returning_character)
}

fn set_remote_identity(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let race_id = Option::<u32>::from_stack(state, 2)?;
    let sex = Option::<i32>::from_stack(state, 3)?;
    if server_id(&guid).is_none() {
        return Err(runtime_error("expected Player GUID"));
    }
    borrow_state_mut(state)?
        .remote_player_identity
        .insert(guid, RemotePlayerIdentity { race_id, sex });
    Ok(0)
}

fn set_chromie_eligibility(state: &mut LuaState) -> LuaResult<u32> {
    let eligible = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.player.chromie_time_eligible = eligible;
    Ok(0)
}

fn set_presentation(state: &mut LuaState) -> LuaResult<u32> {
    let displayed_race = Option::<u32>::from_stack(state, 1)?;
    let mirror_image = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    sim.player.displayed_race_id = displayed_race;
    sim.player.mirror_image = mirror_image;
    Ok(0)
}

fn set_returning_character(state: &mut LuaState) -> LuaResult<u32> {
    let returning = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.player.returning_character = returning;
    Ok(0)
}

struct ResolvedLocation {
    token: Option<String>,
    guid: Option<String>,
}

pub(crate) fn player_location_guid(state: &mut LuaState) -> LuaResult<Option<String>> {
    Ok(read_location(state)?.guid)
}

fn read_location(state: &mut LuaState) -> LuaResult<ResolvedLocation> {
    let location = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    if matches!(location, Val::Nil) {
        return Ok(ResolvedLocation {
            token: None,
            guid: None,
        });
    }
    if !matches!(location, Val::Table(_)) {
        return Err(runtime_error("expected PlayerLocation table"));
    }
    let unit = read_location_field(state, location, "unit")?;
    let guid = read_location_field(state, location, "guid")?;
    let sim = borrow_state(state)?;
    Ok(resolve_location(&sim, unit, guid))
}

fn read_location_field(
    state: &mut LuaState,
    location: Val,
    key: &str,
) -> LuaResult<Option<String>> {
    let value = table_get(state, location, key);
    let value = rilua::table_security::unwrap_secret(state, value)?;
    Ok(val_to_string(state, value))
}

fn resolve_location(
    sim: &SimState,
    unit: Option<String>,
    guid: Option<String>,
) -> ResolvedLocation {
    let token = unit.or_else(|| guid.as_deref().and_then(|id| unit_token_for_guid(sim, id)));
    let token = token.filter(|unit| {
        resolve_unit_is_player(sim, unit) && (unit != "player" || sim.player.present)
    });
    let guid = token
        .as_ref()
        .and_then(|unit| existing_guid_for_unit(sim, unit))
        .or(guid);
    ResolvedLocation { token, guid }
}

fn get_class(state: &mut LuaState) -> LuaResult<u32> {
    let location = read_location(state)?;
    let class_index = {
        let sim = borrow_state(state)?;
        location
            .token
            .as_deref()
            .and_then(|token| resolve_unit_snapshot(&sim, token))
            .map(|snapshot| snapshot.class_index)
    };
    let Some(index) = class_index else {
        for _ in 0..3 {
            state.push(Val::Nil);
        }
        return Ok(3);
    };
    let (name, filename, id) = class_info_by_index(index);
    let name = create_string(state, name);
    let filename = create_string(state, filename);
    state.push(name);
    state.push(filename);
    state.push(Val::Num(f64::from(id)));
    Ok(3)
}

fn get_name(state: &mut LuaState) -> LuaResult<u32> {
    let location = read_location(state)?;
    let name = {
        let sim = borrow_state(state)?;
        location
            .token
            .as_deref()
            .and_then(|token| resolve_unit_snapshot(&sim, token))
            .map(|snapshot| snapshot.name)
    };
    let value = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(value);
    Ok(1)
}

fn identity(sim: &SimState, location: &ResolvedLocation) -> RemotePlayerIdentity {
    if location.token.as_deref() == Some("player") {
        return RemotePlayerIdentity {
            race_id: Some((sim.player.race_index + 1) as u32),
            sex: Some(sim.player.sex),
        };
    }
    location
        .guid
        .as_ref()
        .and_then(|guid| sim.remote_player_identity.get(guid))
        .copied()
        .unwrap_or_default()
}

fn get_race(state: &mut LuaState) -> LuaResult<u32> {
    let location = read_location(state)?;
    let race = identity(&*borrow_state(state)?, &location).race_id;
    state.push(race.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn get_sex(state: &mut LuaState) -> LuaResult<u32> {
    let location = read_location(state)?;
    let sex = identity(&*borrow_state(state)?, &location).sex;
    state.push(sex.map_or(Val::Nil, |sex| Val::Num(f64::from(sex))));
    Ok(1)
}

fn is_connected(state: &mut LuaState) -> LuaResult<u32> {
    let location = read_location(state)?;
    let connected = {
        let sim = borrow_state(state)?;
        location
            .token
            .as_deref()
            .map(|token| unit_is_connected_in_state(&sim, token))
    };
    state.push(connected.map_or(Val::Nil, Val::Bool));
    Ok(1)
}

fn server_id(guid: &str) -> Option<u32> {
    let mut fields = guid.split('-');
    if fields.next()? != "Player" {
        return None;
    }
    fields.next()?.parse().ok()
}

fn is_same_server(state: &mut LuaState) -> LuaResult<u32> {
    let location = read_location(state)?;
    let same = {
        let sim = borrow_state(state)?;
        let local = existing_guid_for_unit(&sim, "player");
        let local = local.as_deref().and_then(server_id);
        local.is_some() && local == location.guid.as_deref().and_then(server_id)
    };
    state.push(Val::Bool(same));
    Ok(1)
}

fn can_enter_chromie_time(state: &mut LuaState) -> LuaResult<u32> {
    let eligible = borrow_state(state)?.player.chromie_time_eligible;
    state.push(Val::Bool(eligible));
    Ok(1)
}

fn in_chromie_time(state: &mut LuaState) -> LuaResult<u32> {
    let in_time = borrow_state(state)?
        .unit_observations
        .player_chromie_time_id()
        != 0;
    state.push(Val::Bool(in_time));
    Ok(1)
}

fn can_use_item(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let allowed = {
        let sim = borrow_state(state)?;
        crate::items::get_item(id).is_some_and(|item| {
            sim.player.present
                && i32::from(item.required_level) <= sim.player.level
                && sim
                    .item_use_eligibility
                    .iter()
                    .all(|(&(item, _), &eligible)| item != id || eligible)
        })
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn is_display_race_native(state: &mut LuaState) -> LuaResult<u32> {
    let native = {
        let sim = borrow_state(state)?;
        let race_id = (sim.player.race_index + 1) as u32;
        sim.player
            .displayed_race_id
            .is_none_or(|displayed| displayed == race_id)
    };
    state.push(Val::Bool(native));
    Ok(1)
}

fn is_mirror_image(state: &mut LuaState) -> LuaResult<u32> {
    let flag = borrow_state(state)?.player.mirror_image;
    state.push(Val::Bool(flag));
    Ok(1)
}

fn is_returning_character(state: &mut LuaState) -> LuaResult<u32> {
    let flag = borrow_state(state)?.player.returning_character;
    state.push(Val::Bool(flag));
    Ok(1)
}

// Retail UnitDocumentation.lua:2261; INFERRED same realm component as PlayerLocation.
#[cfg(feature = "client-retail")]
fn unit_is_same_server(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let same = {
        let sim = borrow_state(state)?;
        let local = existing_guid_for_unit(&sim, "player");
        let remote = existing_guid_for_unit(&sim, &unit);
        let local = local.as_deref().and_then(server_id);
        local.is_some() && local == remote.as_deref().and_then(server_id)
    };
    state.push(Val::Bool(same));
    Ok(1)
}
