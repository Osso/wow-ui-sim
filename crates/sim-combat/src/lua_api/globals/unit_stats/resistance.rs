//! `UnitResistance(unit, school)`. See `docs/specs/unit-family-resistance-difficulty.md`.

use super::{canonical_unit, stack_i32, stats_for, unit_token};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::game_data::RACE_DATA;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_data_profile::item_value_table::client_table;

const ARMOR: i32 = 0;
pub(crate) const FIRE: i32 = 2;
pub(crate) const NATURE: i32 = 3;
pub(crate) const FROST: i32 = 4;
pub(crate) const SHADOW: i32 = 5;
pub(crate) const ARCANE: i32 = 6;
/// The schools of `ItemValueTable::row_resistances`.
const ITEM_SCHOOLS: [i32; 5] = [ARCANE, FIRE, NATURE, FROST, SHADOW];

#[derive(Default)]
struct Resistance {
    base: f64,
    positive: f64,
    negative: f64,
}

/// The classic clients name the results base, total, positive and negative; Forever names them base, real,
/// effective and bonus (`Camelot/PaperDollFrame.lua`).
pub(super) fn unit_resistance(state: &mut LuaState) -> LuaResult<u32> {
    let school = stack_i32(state, 2);
    let value = if school == ARMOR {
        Resistance {
            base: f64::from(stats_for(state).armor),
            ..Resistance::default()
        }
    } else {
        let unit = unit_token(state);
        let sim = borrow_state(state)?;
        if canonical_unit(&sim, &unit) == "player" {
            player_resistance(&sim, school)
        } else {
            Resistance::default()
        }
    };
    let bonus = value.positive + value.negative;
    let total = value.base + bonus;
    let results = if ACTIVE == ClientProfile::WowForever {
        // VERIFIED (answer 727, c).
        let total = total.max(0.0);
        [value.base, total, total, bonus]
    } else {
        [value.base, total, value.positive, value.negative]
    };
    for result in results {
        state.push(Val::Num(result));
    }
    Ok(4)
}

/// The resistance of the player with the bonus.
#[cfg(feature = "client-wowforever")]
pub(crate) fn player_total(sim: &SimState, school: i32) -> f64 {
    let value = player_resistance(sim, school);
    (value.base + value.positive + value.negative).max(0.0)
}

/// INFERRED: the equipped items give the bonus, and the race gives the base.
fn player_resistance(sim: &SimState, school: i32) -> Resistance {
    let mut value = Resistance {
        base: race_resistance(sim, school),
        ..Resistance::default()
    };
    let Some(column) = ITEM_SCHOOLS.iter().position(|item| *item == school) else {
        return value;
    };
    for item in sim.player.equipped_items.values() {
        let Some(row) = client_table().row_resistances(item.item_id) else {
            continue;
        };
        let amount = f64::from(row[column]);
        if amount > 0.0 {
            value.positive += amount;
        } else {
            value.negative += amount;
        }
    }
    value
}

/// INFERRED from the racial passives of the vanilla game, 10 points each. The later clients have other
/// racial effects.
fn race_resistance(sim: &SimState, school: i32) -> f64 {
    if !ACTIVE.has_vanilla_world() {
        return 0.0;
    }
    let race = RACE_DATA.get(sim.player.race_index).map(|race| race.1);
    let race_school = match race {
        Some("Dwarf") => FROST,
        Some("Gnome") => ARCANE,
        Some("NightElf" | "Tauren") => NATURE,
        Some("Scourge") => SHADOW,
        _ => return 0.0,
    };
    if race_school == school { 10.0 } else { 0.0 }
}
