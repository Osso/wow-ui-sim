//! `Enum` tables that the client has only on the login and character screens, or only in the
//! game (`docs/specs/documented-globals.md`).
//!
//! Native has one Lua state per screen kind. We have one state that can change its screen, so
//! the tables of the other screen kind wait in the registry.

use crate::client_profile::{ACTIVE, ClientProfile, is_active_retail_12_1_5};
use crate::lua_api::methods::{registry_get, registry_table_or_create, table_get, table_set};
use crate::screen::ScreenKind;
use rilua::Val;
use rilua::vm::state::LuaState;

const GLUE_ONLY: &[&str] = &[
    "CharCreateAnimTurnType",
    "CharSectionCondition",
    "CharacterCreateRaceMode",
    "CharacterCreateType",
    "ConfigurationWarning",
    "CreationClassDisabledReason",
    "CreationRaceDisabledReason",
    "RestrictionType",
    "ValueAddedServiceType",
    "VasQueueStatus",
    "WarbandEventState",
    "WarbandGroupFlags",
    "WarbandPlacementDisplayInfoType",
    "WarbandSceneAnimationEvent",
    "WarbandSceneAnimationSheatheState",
    "WarbandSceneAnimationStandState",
    "WarbandSceneAnimationStandStateFlags",
    "WarbandScenePlacementType",
];

const GAME_ONLY: &[&str] = &[
    "ClientDebugAISpellReadyStatus",
    "CurrencySource",
    "UnitTokenType",
];

const WAITING_ENUMS: &str = "__wow_enums_of_other_screen";
const WAITING_SECURE_ENUMS: &str = "__wow_secure_enums_of_other_screen";

/// Give the ordinary and the secure `Enum` the tables of `screen` only. A table keeps its
/// identity and its changes while it waits.
pub(crate) fn publish_enums_for_screen(state: &mut LuaState, screen: ScreenKind) {
    // No source gives the enums of Wrath.
    if ACTIVE == ClientProfile::Wrath {
        return;
    }
    let ordinary = crate::c_api::global_val(state, "Enum");
    let secure_env = registry_get(state, "__secureenv");
    let secure = table_get(state, secure_env, "Enum");
    exchange_tables(state, ordinary, WAITING_ENUMS, screen);
    if is_active_retail_12_1_5() {
        exchange_tables(state, secure, WAITING_SECURE_ENUMS, screen);
    } else {
        copy_tables(state, ordinary, secure);
    }
}

/// The enum and its `Meta` table.
fn keys(names: &'static [&'static str]) -> impl Iterator<Item = String> {
    names
        .iter()
        .flat_map(|name| [name.to_string(), format!("{name}Meta")])
}

fn exchange_tables(state: &mut LuaState, enums: Val, waiting: &'static str, screen: ScreenKind) {
    let waiting = registry_table_or_create(state, waiting);
    let (arriving, leaving) = if screen.is_glue() {
        (GLUE_ONLY, GAME_ONLY)
    } else {
        (GAME_ONLY, GLUE_ONLY)
    };
    for key in keys(arriving) {
        move_table(state, waiting, enums, &key);
    }
    for key in keys(leaving) {
        move_table(state, enums, waiting, &key);
    }
}

fn move_table(state: &mut LuaState, from: Val, to: Val, key: &str) {
    let table = table_get(state, from, key);
    if matches!(table, Val::Table(_)) {
        table_set(state, to, key, table);
        table_set(state, from, key, Val::Nil);
    }
}

/// Without separate secure members, the secure `Enum` holds the ordinary tables.
fn copy_tables(state: &mut LuaState, ordinary: Val, secure: Val) {
    for key in keys(GLUE_ONLY).chain(keys(GAME_ONLY)) {
        let table = table_get(state, ordinary, &key);
        table_set(state, secure, &key, table);
    }
}

/// Whether the client can have this enum on this screen.
#[cfg(test)]
pub(super) fn is_on_screen(name: &str, screen: ScreenKind) -> bool {
    let absent = if screen.is_glue() {
        GAME_ONLY
    } else {
        GLUE_ONLY
    };
    ACTIVE == ClientProfile::Wrath || !absent.contains(&name.trim_end_matches("Meta"))
}

#[cfg(all(test, any(modern_retail_api, classic_client_api)))]
mod tests {
    use super::*;
    use crate::lua_api::WowLuaEnv;

    /// The names of `names` that are tables in both environments. A name in one only fails.
    fn present(env: &WowLuaEnv, names: &[&str]) -> usize {
        env.eval::<i32>(&format!(
            r#"
            local present = 0
            for name in ("{}"):gmatch("%S+") do
                local ordinary = type(rawget(Enum, name)) == "table"
                local secure = type(rawget(__secureenv.Enum, name)) == "table"
                assert(ordinary == secure, name)
                if ordinary then
                    present = present + 1
                end
            end
            return present
            "#,
            names.join(" ")
        ))
        .unwrap() as usize
    }

    #[test]
    fn enums_of_one_screen_kind_are_absent_on_the_other() {
        let glue_names = if cfg!(classic_client_api) { 14 } else { 17 };
        let env = WowLuaEnv::new().unwrap();
        let game_names = present(&env, GAME_ONLY);
        assert!(game_names > 0);
        assert_eq!(present(&env, GLUE_ONLY), 0);
        env.exec("firstUnitTokenType = Enum.UnitTokenType").unwrap();

        env.set_screen_mode(ScreenKind::Login);
        assert_eq!(present(&env, GLUE_ONLY), glue_names);
        assert_eq!(present(&env, GAME_ONLY), 0);
        env.exec("assert(Enum.WarbandSceneAnimationEventMeta and not Enum.UnitTokenTypeMeta)")
            .unwrap();

        env.set_screen_mode(ScreenKind::Game);
        assert_eq!(present(&env, GLUE_ONLY), 0);
        assert_eq!(present(&env, GAME_ONLY), game_names);
        env.exec("assert(Enum.UnitTokenType == firstUnitTokenType)")
            .unwrap();
    }
}
