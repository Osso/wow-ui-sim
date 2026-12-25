//! One resolved result per macro for the original clients. The tooltip, the icon and the
//! action functions read it. See `docs/specs/macro-action-showtooltip.md`.

use super::macro_at_action_slot;
use crate::c_api::item_spell::owned_item_id_by_name;
use crate::client_profile::ACTIVE;
use crate::lua_api::SimState;
use crate::lua_api::global_colors::global_value;
use crate::lua_api::globals::combat_verbs::resolve_spell_id_by_name;
use crate::lua_api::globals::security::resolve_cmd_option;
use crate::lua_api::methods::{
    borrow_state, call_function_state_multi, create_string, val_to_string,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MacroTarget {
    Spell(u32),
    Item(u32),
    EquipmentSet(i32),
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ResolvedMacro {
    target: Option<MacroTarget>,
    shows_tooltip: bool,
    re_evaluated: bool,
}

impl ResolvedMacro {
    pub(crate) fn target(&self) -> Option<MacroTarget> {
        self.target
    }

    /// The target of the tooltip. Only `#showtooltip` shows it.
    pub(crate) fn shown(&self) -> Option<MacroTarget> {
        self.target.filter(|_| self.shows_tooltip)
    }

    /// The result of `GameTooltip:SetAction`.
    ///
    /// UNVERIFIED: a spell or item of a macro that is not re-evaluated gives `true`.
    pub(crate) fn set_action_result(&self) -> bool {
        match self.shown() {
            None => false,
            Some(MacroTarget::EquipmentSet(_)) => self.re_evaluated,
            Some(_) => true,
        }
    }
}

/// The name and the result of the macro in `slot`, on the original clients only.
pub(crate) fn resolve_macro_action(
    state: &mut LuaState,
    slot: u32,
) -> LuaResult<Option<(String, ResolvedMacro)>> {
    if ACTIVE.shares_retail_12_api() {
        return Ok(None);
    }
    let entry = {
        let sim = borrow_state(state)?;
        macro_at_action_slot(&sim, slot).map(|entry| (entry.name.clone(), entry.body.clone()))
    };
    let Some((name, body)) = entry else {
        return Ok(None);
    };
    Ok(Some((name, resolve_macro(state, &body)?)))
}

/// A directive with text wins without a fallback to the command lines.
pub(crate) fn resolve_macro(state: &mut LuaState, body: &str) -> LuaResult<ResolvedMacro> {
    let directive = directive(body);
    let selected = match directive.filter(|(_, text)| !text.is_empty()) {
        // UNVERIFIED: the directive text is read as `/cast` reads it.
        Some((_, text)) => current_choice(state, text)?.map(|text| (Reading::SpellFirst, text)),
        None => first_command(state, body)?,
    };
    let target = match &selected {
        Some((reading, text)) => read_target(state, *reading, text)?,
        None => None,
    };
    Ok(ResolvedMacro {
        target,
        shows_tooltip: directive.is_some_and(|(tooltip, _)| tooltip),
        re_evaluated: is_re_evaluated(body, selected.as_ref().map(|(_, text)| text.as_str())),
    })
}

/// The first `#show` or `#showtooltip` line: whether it is `#showtooltip`, and its text.
fn directive(body: &str) -> Option<(bool, &str)> {
    body.lines().find_map(|line| {
        let rest = line.trim_start().strip_prefix("#show")?;
        let (tooltip, rest) = match rest.strip_prefix("tooltip") {
            Some(rest) => (true, rest),
            None => (false, rest),
        };
        (rest.is_empty() || rest.starts_with([' ', '\t'])).then_some((tooltip, rest.trim()))
    })
}

/// How a command reads its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reading {
    SpellFirst,
    ItemFirst,
    ItemOnly,
    EquipSlot,
    FirstOfList,
    Sequence,
    SetName,
}

/// INFERRED: `/spell`, `/usetoy`, `/userandom`, `/equipslot` and `/equipset` are the English
/// names of the other commands that the client reads.
const COMMANDS: [(&str, Reading); 10] = [
    ("/cast", Reading::SpellFirst),
    ("/spell", Reading::SpellFirst),
    ("/use", Reading::ItemFirst),
    ("/usetoy", Reading::ItemOnly),
    ("/equip", Reading::ItemOnly),
    ("/equipslot", Reading::EquipSlot),
    ("/castrandom", Reading::FirstOfList),
    ("/userandom", Reading::FirstOfList),
    ("/castsequence", Reading::Sequence),
    ("/equipset", Reading::SetName),
];

/// The lines that the macro evaluator reads, in order.
fn command_lines(body: &str) -> impl Iterator<Item = (Reading, &str)> {
    body.lines().filter_map(|line| {
        let (verb, text) = line.trim().split_once(char::is_whitespace)?;
        let (_, reading) = COMMANDS
            .iter()
            .find(|(command, _)| verb.eq_ignore_ascii_case(command))?;
        Some((*reading, text.trim()))
    })
}

/// Only text that starts with `[` has conditions and `;` choices.
fn current_choice(state: &LuaState, text: &str) -> LuaResult<Option<String>> {
    if !text.starts_with('[') {
        return Ok(Some(text.to_owned()));
    }
    let sim = borrow_state(state)?;
    Ok(resolve_cmd_option(text, &sim)
        .filter(|choice| !choice.is_empty())
        .map(str::to_owned))
}

/// The first command line with a current choice. No later line is read.
fn first_command(state: &LuaState, body: &str) -> LuaResult<Option<(Reading, String)>> {
    for (reading, text) in command_lines(body) {
        if let Some(choice) = current_choice(state, text)? {
            return Ok(Some((reading, choice)));
        }
    }
    Ok(None)
}

/// The macros that the client puts on its re-evaluation list.
fn is_re_evaluated(body: &str, selected: Option<&str>) -> bool {
    body.contains('[')
        || command_lines(body).any(|(reading, _)| reading == Reading::Sequence)
        || selected.is_some_and(|text| text.starts_with(|first: char| first.is_ascii_digit()))
}

fn read_target(
    state: &mut LuaState,
    reading: Reading,
    text: &str,
) -> LuaResult<Option<MacroTarget>> {
    match reading {
        Reading::SpellFirst | Reading::ItemFirst | Reading::ItemOnly => {
            read_named(state, reading, text)
        }
        Reading::EquipSlot => read_named(state, Reading::ItemOnly, after_slot_number(text)),
        Reading::FirstOfList => {
            let first = text.split_once(',').map_or(text, |(first, _)| first);
            read_named(state, Reading::SpellFirst, first)
        }
        Reading::Sequence => read_sequence(state, text),
        Reading::SetName => equipment_set(state, text),
    }
}

/// INFERRED from the slash handler of `/equipslot`: the item follows the slot number.
fn after_slot_number(text: &str) -> &str {
    text.split_once(char::is_whitespace)
        .filter(|(slot, _)| slot.chars().all(|digit| digit.is_ascii_digit()))
        .map_or(text, |(_, item)| item.trim_start())
}

fn read_named(
    state: &mut LuaState,
    reading: Reading,
    text: &str,
) -> LuaResult<Option<MacroTarget>> {
    let name = text.trim().trim_start_matches('!');
    // Text with a leading digit is an inventory slot or `bag slot`, never a spell ID.
    if name.starts_with(|first: char| first.is_ascii_digit()) {
        return Ok(item_in_slot(&*borrow_state(state)?, name).map(MacroTarget::Item));
    }
    if let Some(id) = item_string_id(name) {
        return Ok(Some(MacroTarget::Item(id)));
    }
    let item = owned_item_id_by_name(&*borrow_state(state)?, name).map(MacroTarget::Item);
    if reading == Reading::ItemOnly {
        return Ok(item);
    }
    let spell = resolve_spell_id_by_name(state, name).map(MacroTarget::Spell);
    Ok(if reading == Reading::ItemFirst {
        item.or(spell)
    } else {
        spell.or(item)
    })
}

/// `item:ID` names the item without a bag check.
fn item_string_id(name: &str) -> Option<u32> {
    name.strip_prefix("item:")?.split(':').next()?.parse().ok()
}

fn item_in_slot(sim: &SimState, text: &str) -> Option<u32> {
    let numbers: Vec<i32> = text
        .split_whitespace()
        .map(str::parse::<i32>)
        .collect::<Result<_, _>>()
        .ok()?;
    match numbers[..] {
        [slot] => sim
            .player
            .equipped_items
            .get(&slot)
            .map(|item| item.item_id),
        [bag, slot] => sim.bag_items.get(&(bag, slot)).map(|item| item.item_id),
        _ => None,
    }
}

/// INFERRED: the current step is what `QueryCastSequence` of the client's chat code names.
fn read_sequence(state: &mut LuaState, sequence: &str) -> LuaResult<Option<MacroTarget>> {
    let query = global_value(state, "QueryCastSequence");
    if !matches!(query, Val::Function(_)) {
        return Ok(None);
    }
    let argument = create_string(state, sequence);
    let step = call_function_state_multi(state, query, &[argument])?;
    let text = |index: usize| {
        step.get(index)
            .and_then(|&value| val_to_string(state, value))
            .filter(|text| !text.is_empty())
    };
    // The results are `index, item, spell`.
    match (text(1), text(2)) {
        (Some(item), _) => read_named(state, Reading::ItemFirst, &item),
        (None, Some(spell)) => read_named(state, Reading::SpellFirst, &spell),
        (None, None) => Ok(None),
    }
}

fn equipment_set(state: &LuaState, name: &str) -> LuaResult<Option<MacroTarget>> {
    let sim = borrow_state(state)?;
    let mut sets = sim.equipment_manager.sets.iter();
    Ok(sets
        .find(|set| set.name == name)
        .map(|set| MacroTarget::EquipmentSet(set.id)))
}
