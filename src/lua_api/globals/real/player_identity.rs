//! Player identity globals backed by `SimState`.

#[cfg(not(feature = "client-wrath"))]
use crate::c_api::c_character_creation::race_faction_flags;
use crate::lua_api::game_data::{RACE_DATA, class_info_by_index};
use crate::lua_api::methods::{borrow_state, create_string};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::state::PlayerState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

#[cfg(not(feature = "client-wrath"))]
const FACTION_GROUP_FLAG_1: u32 = 1;
#[cfg(not(feature = "client-wrath"))]
const FACTION_GROUP_FLAG_2: u32 = 2;
#[cfg(not(feature = "client-wrath"))]
const FACTION_GROUP_FLAG_4: u32 = 4;

// VERIFIED Retail (pr46-49-decomp-answers.md §R88ap part A.2); Forever is INFERRED
// "R88g9 (native evidence pending)". Native flag priority:
// flag 4 returns 0, flag 2 returns 1, flag 1 returns 0, otherwise -1.
#[cfg(not(feature = "client-wrath"))]
fn faction_group_from_flags(flags: u32) -> i32 {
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

/// The `FactionTemplate` flags of the player's race. The flags of the admin function win.
#[cfg(not(feature = "client-wrath"))]
fn player_faction_flags(player: &PlayerState) -> Option<u32> {
    let race = RACE_DATA.get(player.race_index)?;
    let (race_id, client_flags) = race_faction_flags(race.1)?;
    let supplied = player.guild_faction_group_flags.get(&race_id).copied();
    // A Pandaren who joined a faction has the race row 25 (flags 3) or 26 (flags 5).
    let joined = player.joined_faction.map(|faction| match faction {
        "Horde" => FACTION_GROUP_FLAG_1 | FACTION_GROUP_FLAG_4,
        _ => FACTION_GROUP_FLAG_1 | FACTION_GROUP_FLAG_2,
    });
    supplied.or(joined).or(client_flags)
}

#[cfg(not(feature = "client-wrath"))]
fn get_guild_faction_group(state: &mut LuaState) -> LuaResult<u32> {
    let group = {
        let sim = borrow_state(state)?;
        // INFERRED (simulator mapping): `player.present` models accessor availability.
        if !sim.player.present {
            return Ok(0);
        }
        player_faction_flags(&sim.player).map_or(-1, faction_group_from_flags)
    };
    state.push(Val::Num(group as f64));
    Ok(1)
}

fn get_realm_name(state: &mut LuaState) -> LuaResult<u32> {
    let realm = borrow_state(state)?.player.realm_or_default().to_owned();
    let realm = create_string(state, &realm);
    state.push(realm);
    Ok(1)
}

// ConnectionDocumentation.lua:95 (Retail, Forever).
// INFERRED: the selected realm is the player's realm in this simulator.
fn selected_realm_name(state: &mut LuaState) -> LuaResult<u32> {
    get_realm_name(state)
}

pub(crate) fn normalized_realm_name(sim: &crate::lua_api::SimState) -> String {
    sim.player
        .realm_or_default()
        .chars()
        .filter(|character| !character.is_whitespace() && *character != '-')
        .collect()
}

fn get_normalized_realm_name(state: &mut LuaState) -> LuaResult<u32> {
    let realm = normalized_realm_name(&*borrow_state(state)?);
    let realm = create_string(state, &realm);
    state.push(realm);
    Ok(1)
}

fn get_player_info_by_guid(state: &mut LuaState) -> LuaResult<u32> {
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
fn unit_name_from_guid(state: &mut LuaState) -> LuaResult<u32> {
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
fn unit_class_from_guid(state: &mut LuaState) -> LuaResult<u32> {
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
fn regional_unique_names_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.player.regional_unique_names_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn can_port_graveyard(state: &mut LuaState) -> LuaResult<u32> {
    let available = borrow_state(state)?.player.can_port_graveyard;
    state.push(Val::Bool(available));
    Ok(1)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetRealmName", get_realm_name)?;
    LuaApiMut::register_function(lua, "SelectedRealmName", selected_realm_name)?;
    LuaApiMut::register_function(lua, "GetNormalizedRealmName", get_normalized_realm_name)?;
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        LuaApiMut::register_function(lua, "CanPortGraveyard", can_port_graveyard)?;
        LuaApiMut::register_function(
            lua,
            "RegionalUniqueNamesEnabled",
            regional_unique_names_enabled,
        )?;
    }
    LuaApiMut::register_function(lua, "GetPlayerInfoByGUID", get_player_info_by_guid)?;
    #[cfg(not(feature = "client-wrath"))]
    LuaApiMut::register_function(lua, "GetGuildFactionGroup", get_guild_faction_group)?;
    #[cfg(feature = "player-cast-durations")]
    LuaApiMut::register_function(lua, "UnitNameFromGUID", unit_name_from_guid)?;
    #[cfg(feature = "player-cast-durations")]
    LuaApiMut::register_function(lua, "UnitClassFromGUID", unit_class_from_guid)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn supplied_player_realm_reaches_name_and_guid_queries() {
        let env = WowLuaEnv::new().unwrap();
        let other = WowLuaEnv::new().unwrap();
        let defaults: (String, String, String) = env
            .eval(
                "local _, realm = UnitFullName('player'); \
                 return GetRealmName(), GetNormalizedRealmName(), realm",
            )
            .unwrap();
        // Forever returns an empty second name for a player without a surname or realm.
        let full_name_realm = if cfg!(feature = "client-wowforever") {
            ""
        } else {
            "SimRealm"
        };
        assert_eq!(
            defaults,
            ("SimRealm".into(), "SimRealm".into(), full_name_realm.into())
        );
        assert_eq!(
            env.eval::<String>("return (select(7, GetPlayerInfoByGUID(UnitGUID('player'))))")
                .unwrap(),
            "SimRealm"
        );
        {
            let mut state = env.state().borrow_mut();
            state.player.name = "Wörkspacé".into();
            state.player.realm_name = Some("Test Realm-One".into());
        }
        env.exec(
            r#"
            assert(GetRealmName() == 'Test Realm-One')
            assert(GetNormalizedRealmName() == 'TestRealmOne')
            assert(select('#', GetRealmName()) == 1)
            assert(select('#', GetNormalizedRealmName()) == 1)
            local name, realm = UnitFullName('player')
            assert(name == 'Wörkspacé' and realm == 'Test Realm-One')
            local guid = UnitGUID('player')
            local _, _, _, _, _, guidName, guidRealm = GetPlayerInfoByGUID(guid)
            assert(guidName == name and guidRealm == realm)
            assert(select('#', GetPlayerInfoByGUID(guid)) == 7)
            "#,
        )
        .unwrap();
        #[cfg(feature = "player-cast-durations")]
        env.exec(
            "local name, realm = UnitNameFromGUID(UnitGUID('player')); \
             assert(name == 'Wörkspacé' and realm == 'Test Realm-One'); \
             assert(select('#', UnitNameFromGUID(UnitGUID('player'))) == 2)",
        )
        .unwrap();
        assert_eq!(
            other
                .eval::<(String, String, String)>(
                    "local _, realm = UnitFullName('player'); \
                     return GetRealmName(), GetNormalizedRealmName(), realm",
                )
                .unwrap(),
            defaults
        );
        env.state().borrow_mut().player.realm_name = None;
        assert_eq!(
            env.eval::<(String, String, String)>(
                "local _, realm = UnitFullName('player'); \
                 return GetRealmName(), GetNormalizedRealmName(), realm",
            )
            .unwrap(),
            defaults
        );
    }
}
