//! Health and mana per second from the Spirit of the player, from the game tables of the client.
//! Contract: `docs/specs/spirit-regeneration.md`.

use crate::lua_api::SimState;
use crate::lua_api::globals::unit_api::canonical_unit;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The first points of Spirit have their own coefficient in some tables.
#[cfg(any(feature = "client-wrath", vanilla_client_api))]
const FIRST_POINTS: f64 = 50.0;

/// The cell of a table with a row for each level and a column for each class ID.
fn coefficient(table: &str, sim: &SimState) -> f64 {
    let row = table.lines().nth(sim.player.level.max(1) as usize);
    row.and_then(|row| row.split('\t').nth(sim.player.class_index as usize))
        .and_then(|cell| cell.parse().ok())
        .unwrap_or(0.0)
}

#[cfg(any(feature = "client-wrath", vanilla_client_api))]
fn in_two_parts(spirit: f64, first: f64, rest: f64) -> f64 {
    spirit.min(FIRST_POINTS) * first + (spirit - FIRST_POINTS).max(0.0) * rest
}

/// The mana per second outside of the casting delay.
pub fn mana_per_second(sim: &SimState) -> f64 {
    let spirit = sim.player.stats.spirit.max(0.0);
    #[cfg(feature = "client-wrath")]
    {
        let per_point =
            include_str!("../../../../../../data/blizzard/game-tables/wrath/RegenMPPerSpt.txt");
        spirit * sim.player.stats.intellect.max(0.0).sqrt() * coefficient(per_point, sim)
    }
    #[cfg(feature = "client-mists")]
    {
        let per_point =
            include_str!("../../../../../../data/blizzard/game-tables/mists/RegenMPPerSpt.txt");
        spirit * coefficient(per_point, sim)
    }
    #[cfg(vanilla_client_api)]
    {
        let first = include_str!("../../../../../../data/blizzard/game-tables/era/OCTRegenMP.txt");
        let rest =
            include_str!("../../../../../../data/blizzard/game-tables/era/RegenMPPerSpt.txt");
        in_two_parts(spirit, coefficient(first, sim), coefficient(rest, sim))
    }
}

/// The other units have no modeled Spirit.
fn push_for_player(state: &mut LuaState, rate: fn(&SimState) -> f64) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let rate = {
        let sim = borrow_state(state)?;
        if canonical_unit(&sim, &unit) == "player" {
            rate(&sim)
        } else {
            0.0
        }
    };
    state.push(Val::Num(rate));
    Ok(1)
}

pub fn get_unit_mana_rate(state: &mut LuaState) -> LuaResult<u32> {
    push_for_player(state, mana_per_second)
}

#[cfg(feature = "client-wrath")]
pub fn get_unit_health_rate(state: &mut LuaState) -> LuaResult<u32> {
    push_for_player(state, |sim| {
        let first =
            include_str!("../../../../../../data/blizzard/game-tables/wrath/OCTRegenHP.txt");
        let rest =
            include_str!("../../../../../../data/blizzard/game-tables/wrath/RegenHPPerSpt.txt");
        let spirit = sim.player.stats.spirit.max(0.0);
        in_two_parts(spirit, coefficient(first, sim), coefficient(rest, sim))
    })
}
