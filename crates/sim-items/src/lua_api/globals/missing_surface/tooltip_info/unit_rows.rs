//! The rows of a unit tooltip on Retail, PTR and Forever. VERIFIED on Retail and Forever (clean room
//! answer 681, part 1), INFERRED on PTR. See `docs/specs/tooltip-unit-rows.md`.

use super::enchantment_line::LINE_TYPE_NONE;
use super::{
    format_global_numeric, format_global_texts, item_detail_lines::required_text, named_color,
};
use crate::lua_api::globals::unit_api::canonical_unit;
use crate::lua_api::methods::table_set;
use crate::lua_api::state::{SimState, TargetInfo};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::group_queries::relationships::{
    faction_group_for_unit, is_unit_dead,
};
use sim_base::lua_api::globals::group_queries::{
    existing_unit_level, is_pvp_unit, titled_player_name,
};
use sim_base::lua_api::globals::real::unit_threat::ThreatEntry;
use sim_base::spell_description_resolver::conditions::active_specialization;

const LINE_TYPE_UNIT_THREAT: f64 = 7.0;
const LINE_TYPE_UNIT_OWNER: f64 = 16.0;
/// The level of an enemy is hidden from this distance. INFERRED from `UnitLevel`, which gives -1 then.
const HIDDEN_LEVEL_DISTANCE: i32 = 10;

/// What the rows below the name show, apart from the race and the class.
#[derive(Default)]
pub(super) struct UnitFacts {
    guild: Option<String>,
    owner: Option<String>,
    /// `None`: `??`.
    level: Option<i32>,
    /// The global string of the text in parentheses behind the level.
    kind: Option<&'static str>,
    specialization: Option<&'static str>,
    faction: Option<&'static str>,
    is_pvp: bool,
    /// The threat of the player on this unit.
    threat: Option<ThreatEntry>,
}

pub(super) fn unit_facts(sim: &SimState, unit: &str) -> UnitFacts {
    let token = canonical_unit(sim, unit);
    let is_player = is_player_like(sim, token);
    UnitFacts {
        guild: (token == "player")
            .then(|| sim.world.guild_name.clone())
            .flatten(),
        owner: (token == "pet").then(|| sim.player.name.clone()),
        level: shown_level(sim, token),
        kind: level_kind(sim, token, is_player),
        // Forever has one record for each class, with the name of the class, and no choice.
        specialization: (token == "player" && sim.talents.spec_selection_enabled)
            .then(|| active_specialization(sim))
            .flatten()
            .map(|specialization| specialization.name),
        faction: is_player.then(|| faction_key(sim, token)).flatten(),
        is_pvp: is_pvp_unit(sim, token),
        threat: sim
            .unit_threats
            .get(&("player".to_owned(), token.to_owned()))
            .copied(),
    }
}

/// The name of the player has the title inside.
pub(super) fn shown_name(sim: &SimState, unit: &str, name: String) -> String {
    if canonical_unit(sim, unit) == "player" {
        titled_player_name(sim)
    } else {
        name
    }
}

fn selected_unit<'a>(sim: &'a SimState, token: &str) -> Option<&'a TargetInfo> {
    match token {
        "target" => sim.current_target.as_ref(),
        "focus" => sim.current_focus.as_ref(),
        _ => None,
    }
}

fn is_player_like(sim: &SimState, token: &str) -> bool {
    match selected_unit(sim, token) {
        Some(target) => target.is_player,
        None => token != "pet",
    }
}

fn shown_level(sim: &SimState, token: &str) -> Option<i32> {
    let level = existing_unit_level(sim, token);
    let is_hidden = selected_unit(sim, token).is_some_and(|target| {
        target.classification == "worldboss"
            || target.is_enemy && level >= sim.player.level + HIDDEN_LEVEL_DISTANCE
    });
    (level > 0 && !is_hidden).then_some(level)
}

fn level_kind(sim: &SimState, token: &str, is_player: bool) -> Option<&'static str> {
    if is_unit_dead(sim, token) {
        return Some("CORPSE");
    }
    if is_player {
        return Some("PLAYER");
    }
    match selected_unit(sim, token)?.classification.as_str() {
        "worldboss" => Some("BOSS"),
        "elite" | "rareelite" => Some("ELITE"),
        _ => None,
    }
}

fn faction_key(sim: &SimState, token: &str) -> Option<&'static str> {
    match faction_group_for_unit(sim, token, sim.player.faction())?.as_str() {
        "Alliance" => Some("FACTION_ALLIANCE"),
        "Horde" => Some("FACTION_HORDE"),
        _ => None,
    }
}

/// The rows after the name. `race` is the creature type of a creature.
pub(super) fn append_unit_rows(
    state: &mut LuaState,
    tooltip: Val,
    facts: &UnitFacts,
    race: &str,
    class_name: &str,
) -> LuaResult<()> {
    if let Some(guild) = &facts.guild {
        append_row(state, tooltip, LINE_TYPE_NONE, guild);
    }
    if let Some(owner) = &facts.owner {
        let text = format_global_texts(state, "UNITNAME_TITLE_PET", &[owner])?;
        append_row(state, tooltip, LINE_TYPE_UNIT_OWNER, &text);
    }
    let level = level_text(state, facts, race)?;
    append_row(state, tooltip, LINE_TYPE_NONE, &level);
    if !class_name.is_empty() {
        let text = class_text(state, facts.specialization, class_name)?;
        append_row(state, tooltip, LINE_TYPE_NONE, &text);
    }
    let pvp = facts.is_pvp.then_some("PVP_ENABLED");
    for key in facts.faction.into_iter().chain(pvp) {
        let text = required_text(state, key)?;
        append_row(state, tooltip, LINE_TYPE_NONE, &text);
    }
    if let Some(threat) = facts.threat {
        append_threat_row(state, tooltip, threat)?;
    }
    Ok(())
}

/// The stock tooltip colors its threat icon by `threatLevel`.
fn append_threat_row(state: &mut LuaState, tooltip: Val, threat: ThreatEntry) -> LuaResult<()> {
    let text = format_global_numeric(state, "THREAT_TOOLTIP", threat.scaled_percent)?;
    let row = append_row(state, tooltip, LINE_TYPE_UNIT_THREAT, &text);
    table_set(
        state,
        row,
        "threatLevel",
        Val::Num(f64::from(threat.status)),
    );
    Ok(())
}

fn append_row(state: &mut LuaState, tooltip: Val, line_type: f64, text: &str) -> Val {
    let color = named_color(state, "HIGHLIGHT_FONT_COLOR");
    super::append_line(state, tooltip, line_type, text, color)
}

fn level_text(state: &mut LuaState, facts: &UnitFacts, race: &str) -> LuaResult<String> {
    let level = facts
        .level
        .map_or("??".to_owned(), |level| level.to_string());
    let mut values = vec![level];
    if !race.is_empty() {
        values.push(race.to_owned());
    }
    if let Some(kind) = facts.kind {
        values.push(required_text(state, kind)?);
    }
    let key = match (race.is_empty(), facts.kind) {
        (true, None) => "TOOLTIP_UNIT_LEVEL",
        (false, None) => "TOOLTIP_UNIT_LEVEL_RACE",
        (true, Some(_)) => "TOOLTIP_UNIT_LEVEL_TYPE",
        (false, Some(_)) => "TOOLTIP_UNIT_LEVEL_RACE_TYPE",
    };
    format_global_texts(state, key, &values)
}

fn class_text(
    state: &mut LuaState,
    specialization: Option<&str>,
    class_name: &str,
) -> LuaResult<String> {
    match specialization {
        Some(name) => format_global_texts(state, "TOOLTIP_UNIT_SPEC_CLASS", &[name, class_name]),
        None => format_global_texts(state, "TOOLTIP_UNIT_CLASS", &[class_name]),
    }
}
