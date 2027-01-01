//! Player identity globals backed by `SimState`.

#[cfg(not(feature = "client-wrath"))]
use crate::c_api::c_character_creation::race_faction_flags;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::game_data::RACE_DATA;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::borrow_state;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::state::PlayerState;
use rilua::LuaApiMut;
#[cfg(not(feature = "client-wrath"))]
use rilua::LuaResult;
#[cfg(not(feature = "client-wrath"))]
use rilua::Val;
#[cfg(not(feature = "client-wrath"))]
use rilua::vm::state::LuaState;
#[cfg(not(feature = "client-wrath"))]
use sim_system::lua_api::globals::real::player_identity::FACTION_GROUP_FLAG_1;
#[cfg(not(feature = "client-wrath"))]
use sim_system::lua_api::globals::real::player_identity::FACTION_GROUP_FLAG_2;
#[cfg(not(feature = "client-wrath"))]
use sim_system::lua_api::globals::real::player_identity::FACTION_GROUP_FLAG_4;
#[cfg(modern_retail_api)]
use sim_system::lua_api::globals::real::player_identity::can_port_graveyard;
#[cfg(not(feature = "client-wrath"))]
use sim_system::lua_api::globals::real::player_identity::faction_group_from_flags;
use sim_system::lua_api::globals::real::player_identity::get_normalized_realm_name;
use sim_system::lua_api::globals::real::player_identity::get_player_info_by_guid;
use sim_system::lua_api::globals::real::player_identity::get_realm_name;
#[cfg(modern_retail_api)]
use sim_system::lua_api::globals::real::player_identity::regional_unique_names_enabled;
use sim_system::lua_api::globals::real::player_identity::selected_realm_name;
#[cfg(feature = "player-cast-durations")]
use sim_system::lua_api::globals::real::player_identity::unit_class_from_guid;
#[cfg(feature = "player-cast-durations")]
use sim_system::lua_api::globals::real::player_identity::unit_name_from_guid;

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
