//! The values of the Forever flyouts "Spell Resistances" and "Weapon Skills". VERIFIED (answer
//! 727), without `$sgp`: build 70707 does not have that token, and its value is INFERRED from the texts.

use super::parse_number_prefix;
use crate::lua_api::globals::unit_stats::resistance;
use crate::lua_api::state::SimState;
use sim_base::lua_api::globals::real::glancing::GlancingTarget;

/// The value at the start of `token`, and the length of its name.
pub(super) fn read(sim: &SimState, token: &str) -> Option<(f64, usize)> {
    let is_end = |rest: &str| !rest.starts_with(|next: char| next.is_ascii_alphanumeric());
    let (value, length) = resistance_value(sim, token).or_else(|| skill_value(sim, token))?;
    is_end(&token[length..]).then_some((value, length))
}

/// `$RA`, `$RF`, `$RN` and `$RS`: the resistance with the bonus. `$RFR` reads Fire too, as in the client.
fn resistance_value(sim: &SimState, token: &str) -> Option<(f64, usize)> {
    const NAMES: [(&str, i32); 5] = [
        ("RFR", resistance::FIRE),
        ("RF", resistance::FIRE),
        ("RA", resistance::ARCANE),
        ("RN", resistance::NATURE),
        ("RS", resistance::SHADOW),
    ];
    let (name, school) = NAMES.iter().find(|(name, _)| token.starts_with(name))?;
    Some((resistance::player_total(sim, *school), name.len()))
}

/// `$sk43`: the rank of skill line 43. `$skm43`: its modifier. `$sgp43:5`: the share of a glancing blow, in percent,
/// that stays against a target with 5 more defense than the cap of the player's level. None without the line: the token
/// fails in the client too.
fn skill_value(sim: &SimState, token: &str) -> Option<(f64, usize)> {
    let (name, rest) = ["skm", "sgp", "sk"]
        .iter()
        .find_map(|name| Some((*name, token.strip_prefix(name)?)))?;
    let (id, digits) = parse_number_prefix(rest);
    let line = sim.skill_info.line(i32::try_from(id?).ok()?)?;
    let (rank, modifier) = (f64::from(line.rank), f64::from(line.modifier));
    let length = name.len() + digits;
    match name {
        "sk" => Some((rank, length)),
        "skm" => Some((modifier, length)),
        _ => {
            let (offset, offset_digits) = parse_number_prefix(rest[digits..].strip_prefix(':')?);
            let share = glancing_share(sim, rank + modifier, f64::from(offset?));
            Some((share, length + 1 + offset_digits))
        }
    }
}

/// `$sk43` outside `${...}`: `245`, or `245 (+5)` with the modifier. INFERRED: the two colors.
pub(super) fn skill_text(sim: &SimState, token: &str) -> Option<(String, usize)> {
    let (id, digits) = parse_number_prefix(token.strip_prefix("sk")?);
    let line = sim.skill_info.line(i32::try_from(id?).ok()?)?;
    let modifier = match line.modifier {
        0 => String::new(),
        bonus @ 1.. => format!(" |cff20ff20(+{bonus})|r"),
        malus => format!(" |cffff2020({malus})|r"),
    };
    Some((format!("{}{modifier}", line.rank), 2 + digits))
}

fn glancing_share(sim: &SimState, skill: f64, offset: f64) -> f64 {
    let level = f64::from(sim.player.level);
    let inputs = sim.player.glancing_inputs;
    let target = GlancingTarget {
        skill,
        defense: level * 5.0 + offset,
        level,
        adjusted_mode: inputs.adjusted_mode,
        class_adjusted: inputs.adjusted_mode && inputs.class_glancing_field == Some(0),
    };
    (100.0 * (1.0 - target.penalty())).round()
}
