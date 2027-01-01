use crate::client_profile::{ACTIVE, ClientProfile};
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use sim_game_rules::GameRuleKey;

pub fn key_from_name(state: &mut LuaState, name: &str) -> GameRuleKey {
    if ACTIVE == ClientProfile::WowForever {
        if let Some(id) = find_rule_id_for_name(state, name) {
            return GameRuleKey::Id(id);
        }
    }
    GameRuleKey::Name(name.to_owned())
}

pub fn key_from_id(state: &mut LuaState, id: i64) -> Option<GameRuleKey> {
    if ACTIVE == ClientProfile::WowForever {
        let id = i32::try_from(id).ok()?;
        return sim_game_rules::forever_accepts_rule_id(id).then_some(GameRuleKey::Id(id));
    }
    find_rule_name_for_id(state, id).map(GameRuleKey::Name)
}

fn game_rule_table(state: &mut LuaState) -> Option<GcRef<Table>> {
    let enum_key = state.gc.intern_string_static(b"Enum");
    let enum_value = state
        .gc
        .tables
        .get(state.global)?
        .get_str(enum_key, &state.gc.string_arena);
    let Val::Table(enum_table) = enum_value else {
        return None;
    };
    let rules_key = state.gc.intern_string_static(b"GameRule");
    match state
        .gc
        .tables
        .get(enum_table)?
        .get_str(rules_key, &state.gc.string_arena)
    {
        Val::Table(table) => Some(table),
        _ => None,
    }
}

fn find_rule_id_for_name(state: &mut LuaState, name: &str) -> Option<i32> {
    let table = game_rule_table(state)?;
    let mut key = Val::Nil;
    while let Some((next_key, value)) = state
        .gc
        .tables
        .get(table)?
        .next(key, &state.gc.string_arena)
        .ok()?
    {
        if let (Val::Str(name_key), Val::Num(id)) = (next_key, value) {
            let matches = state
                .gc
                .string_arena
                .get(name_key)
                .and_then(|value| std::str::from_utf8(value.data()).ok())
                == Some(name);
            if matches {
                return Some(id as i32);
            }
        }
        key = next_key;
    }
    None
}

fn find_rule_name_for_id(state: &mut LuaState, id: i64) -> Option<String> {
    let table = game_rule_table(state)?;
    let mut key = Val::Nil;
    while let Some((next_key, value)) = state
        .gc
        .tables
        .get(table)?
        .next(key, &state.gc.string_arena)
        .ok()?
    {
        if let (Val::Str(name_key), Val::Num(value)) = (next_key, value) {
            if value as i64 == id {
                return state
                    .gc
                    .string_arena
                    .get(name_key)
                    .and_then(|value| std::str::from_utf8(value.data()).ok())
                    .map(str::to_owned);
            }
        }
        key = next_key;
    }
    None
}
