//! `Enum` tables that the client has only on the login and character screens, or only in the
//! game (`docs/specs/documented-globals.md`).
//!
//! Native has one Lua state per screen kind. We have one state that can change its screen, so
//! the tables of the other screen kind wait in the registry.

use crate::client_profile::{ACTIVE, ClientProfile, has_secure_publication_table};
use crate::lua_api::methods::{registry_get, registry_table_or_create, table_get, table_set};
use crate::screen::ScreenKind;
use rilua::Val;
use rilua::vm::state::LuaState;

pub const GLUE_ONLY: &[&str] = &[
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

pub const GAME_ONLY: &[&str] = &[
    "ClientDebugAISpellReadyStatus",
    "CurrencySource",
    "UnitTokenType",
];

const WAITING_ENUMS: &str = "__wow_enums_of_other_screen";
const WAITING_SECURE_ENUMS: &str = "__wow_secure_enums_of_other_screen";

/// Give the ordinary and the secure `Enum` the tables of `screen` only. A table keeps its
/// identity and its changes while it waits.
pub fn publish_enums_for_screen(state: &mut LuaState, screen: ScreenKind) {
    // No source gives the enums of Wrath.
    if ACTIVE == ClientProfile::Wrath {
        return;
    }
    let ordinary = crate::c_api::global_val(state, "Enum");
    let secure_env = registry_get(state, "__secureenv");
    let secure = table_get(state, secure_env, "Enum");
    exchange_tables(state, ordinary, WAITING_ENUMS, screen);
    if has_secure_publication_table() {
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
