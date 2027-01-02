//! `C_Spell.GetAuraStatChanges`: how much the auras of a spell change health, power, stats, crit and dodge.
//! `tools/gen_aura_stat_changes.py` writes the table. See `docs/specs/documented-client-functions.md`.

use super::helpers::set_table_array;
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{create_table, table_set};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::HashMap;
use std::sync::LazyLock;

const TABLE: &str = include_str!("../../../../data/blizzard/aura_stat_changes.tsv");
static CHANGES: LazyLock<HashMap<u32, Changes>> = LazyLock::new(read_table);

#[derive(Default)]
struct Changes {
    health: f64,
    /// Power type and amount.
    powers: Vec<(f64, f64)>,
    /// `maxStatChange`, `critPercentChange` and `meleeHitChanceTakenChange`.
    stats: [f64; 3],
}

/// VERIFIED (answer 647, K): PTR has a third value, nil without a stat, crit or hit change.
pub fn aura_stat_changes(state: &mut LuaState) -> LuaResult<u32> {
    let spell = i32::from_stack(state, 1)? as u32;
    let none = Changes::default();
    let changes = CHANGES.get(&spell).unwrap_or(&none);
    let powers = create_table(state);
    for (index, &(power, amount)) in (1..).zip(&changes.powers) {
        let entry = create_table(state);
        table_set(state, entry, "powerType", Val::Num(power));
        table_set(state, entry, "amount", Val::Num(amount));
        set_table_array(state, powers, index, entry);
    }
    state.push(Val::Num(changes.health));
    state.push(powers);
    if !cfg!(feature = "client-ptr") {
        return Ok(2);
    }
    let stats = stat_changes(state, changes.stats);
    state.push(stats);
    Ok(3)
}

fn stat_changes(state: &mut LuaState, amounts: [f64; 3]) -> Val {
    if amounts == [0.0; 3] {
        return Val::Nil;
    }
    let names = [
        "maxStatChange",
        "critPercentChange",
        "meleeHitChanceTakenChange",
    ];
    let table = create_table(state);
    for (name, amount) in names.into_iter().zip(amounts) {
        table_set(state, table, name, Val::Num(amount));
    }
    table
}

/// The rows of this client.
fn read_table() -> HashMap<u32, Changes> {
    TABLE
        .lines()
        .filter_map(|line| line.strip_prefix(ACTIVE.cache_subdir())?.strip_prefix('\t'))
        .map(read_row)
        .collect()
}

fn read_row(row: &str) -> (u32, Changes) {
    let cells: Vec<&str> = row.split('\t').collect();
    let [spell, health, powers, stats @ ..] = cells.as_slice() else {
        panic!("row of aura_stat_changes.tsv: {row}");
    };
    let changes = Changes {
        health: number(health),
        powers: powers
            .split(',')
            .filter_map(|power| power.split_once(':'))
            .map(|(power, amount)| (number(power), number(amount)))
            .collect(),
        stats: std::array::from_fn(|index| number(stats[index])),
    };
    (number(spell) as u32, changes)
}

fn number(cell: &str) -> f64 {
    cell.parse().expect("number of aura_stat_changes.tsv")
}
