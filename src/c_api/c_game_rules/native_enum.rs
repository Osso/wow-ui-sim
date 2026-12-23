//! `Enum.GameRule` of the clients with a verified list (clean-room item 76).

use crate::c_api::helpers::{ensure_enum_table, ensure_paired_table_field, set_namespace_member};
use crate::client_profile::{ACTIVE, ClientProfile};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_game_rules::{FOREVER_GAME_RULES, PTR_GAME_RULES};

/// Names of the shared list that Forever or PTR does not have.
const SHARED_ONLY: [&str; 3] = [
    "NoMultiboxing",
    "SpellbookPanelDisabled",
    "TimerunningAllowed",
];

/// Replace the shared enum on Forever and PTR. The other clients keep it.
pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let rules = match ACTIVE {
        ClientProfile::WowForever => FOREVER_GAME_RULES,
        ClientProfile::Ptr => PTR_GAME_RULES,
        _ => return Ok(()),
    };
    let absent = SHARED_ONLY.map(|name| (name, Val::Nil));
    publish(state, "GameRule", absent)?;
    publish(
        state,
        "GameRule",
        rules.iter().map(|&(name, id)| (name, number(id))),
    )?;
    let meta = [
        ("MinValue", number(rules[0].1)),
        ("MaxValue", number(rules[rules.len() - 1].1)),
        ("NumValues", number(rules.len() as i32)),
    ];
    publish(state, "GameRuleMeta", meta)
}

fn number(value: i32) -> Val {
    Val::Num(f64::from(value))
}

fn publish(
    state: &mut LuaState,
    group: &str,
    fields: impl IntoIterator<Item = (&'static str, Val)>,
) -> LuaResult<()> {
    let enums = ensure_enum_table(state);
    let values = ensure_paired_table_field(state, enums, group)?;
    for (name, value) in fields {
        set_namespace_member(state, values, name, value)?;
    }
    Ok(())
}
