//! One resolved result per macro or plain action slot. `GetActionInfo`, the tooltip, the
//! icon, the cooldown, the charges and the count of a macro read it on all clients. On the
//! original clients the tooltip of plain slots reads it too.
//! See `docs/specs/macro-action-showtooltip.md`.

use super::macro_at_action_slot;
use crate::c_api::item_spell::item_cast::running_item_cooldown;
use crate::c_api::item_spell::{owned_item_id_by_name, selected_use_spell};
use crate::c_api::spell_overrides::slot_spell;
use crate::c_api::spell_tooltip_cooldown::times_left;
use crate::client_profile::ACTIVE;
use crate::lua_api::SimState;
use crate::lua_api::global_colors::global_value;
use crate::lua_api::globals::combat_verbs::known_macro_spell;
use crate::lua_api::globals::security::resolve_cmd_option_with_explicit_unit;
use crate::lua_api::methods::{
    borrow_state, call_function_state_multi, create_string, val_to_string,
};
use crate::lua_api::state_types::{CollectionAction, MacroAssignedAction, MacroInfo};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MacroTarget {
    Spell(u32),
    Item(u32),
    EquipmentSet(i32),
}

impl MacroTarget {
    /// The spell itself or the use spell of the item.
    pub(crate) fn spell(self) -> Option<u32> {
        match self {
            Self::Spell(spell) => Some(spell),
            Self::Item(item) => selected_use_spell(item).map(|(spell, _)| spell),
            Self::EquipmentSet(_) => None,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ResolvedAction {
    target: Option<MacroTarget>,
    /// The unit that the current choice of a macro names, as `@focus` does.
    unit: Option<String>,
    shows_tooltip: bool,
    re_evaluated: bool,
}

impl ResolvedAction {
    pub(crate) fn target(&self) -> Option<MacroTarget> {
        self.target
    }

    pub(crate) fn into_unit(self) -> Option<String> {
        self.unit
    }

    /// The macro is of the kind that the client evaluates again.
    pub(crate) fn re_evaluated(&self) -> bool {
        self.re_evaluated
    }

    /// The target of the tooltip. Only `#showtooltip` shows it, but on the Classic clients
    /// the Attack spell is shown without it.
    pub(crate) fn shown(&self) -> Option<MacroTarget> {
        self.target
            .filter(|&target| self.shows_tooltip || is_attack(target))
    }

    /// The result of `GameTooltip:SetAction`.
    pub(crate) fn set_action_result(&self, sim: &SimState) -> bool {
        match self.shown() {
            None => false,
            Some(target) if is_attack(target) => false,
            Some(MacroTarget::EquipmentSet(_)) => self.re_evaluated,
            Some(target) => self.re_evaluated || counts_down(sim, target),
        }
    }
}

/// The tooltip of the target has a line that counts down: a cooldown or a recharge. INFERRED: the
/// global cooldown alone counts, because the tooltip shows it.
pub(crate) fn counts_down(sim: &SimState, target: MacroTarget) -> bool {
    match target {
        MacroTarget::Spell(id) => times_left(sim, id, false).is_running(),
        MacroTarget::Item(id) => running_item_cooldown(sim, id).is_some(),
        MacroTarget::EquipmentSet(_) => false,
    }
}

/// Spell effect `4e`, the Attack spell.
const ATTACK_EFFECT: u32 = 0x4e;

/// On Wrath, Mists, Era and Anniversary the Attack action shows only the `ATTACK` text and
/// gives no spell to `GetSpell`. Retail, PTR and Forever have no such branch (clean room
/// answer 243 section 3).
pub(crate) fn takes_attack_branch(spell: u32) -> bool {
    !ACTIVE.shares_retail_12_api()
        && sim_data::spell_effects::spell_effect_0(spell) == Some(ATTACK_EFFECT)
}

fn is_attack(target: MacroTarget) -> bool {
    matches!(target, MacroTarget::Spell(spell) if takes_attack_branch(spell))
}

/// The result of the macro, spell or item in `slot`, on the original clients only. A plain
/// spell or item is always shown and never re-evaluated.
pub(crate) fn resolve_action(state: &mut LuaState, slot: u32) -> LuaResult<Option<ResolvedAction>> {
    if ACTIVE.shares_retail_12_api() {
        return Ok(None);
    }
    if let Some((_, resolved)) = resolve_slot_macro(state, slot)? {
        return Ok(Some(resolved));
    }
    let target = plain_target(&*borrow_state(state)?, slot);
    Ok(target.map(|target| ResolvedAction {
        target: Some(target),
        unit: None,
        shows_tooltip: true,
        re_evaluated: false,
    }))
}

/// The spell or item of a slot without a macro.
fn plain_target(sim: &SimState, slot: u32) -> Option<MacroTarget> {
    match sim.action_collections.get(&slot) {
        Some(CollectionAction::Item(id)) => Some(MacroTarget::Item(*id)),
        Some(_) => None,
        None => slot_spell(sim, slot).map(MacroTarget::Spell),
    }
}

/// The spell or item that the cooldown, the charges and the count of a slot read: the result of its
/// macro, else its spell or item. VERIFIED on Retail and Mists (clean room answer 308, D); INFERRED
/// on the other clients. A toy stands for its item here and not in `plain_target`, because the
/// tooltip of a toy is not that of its item.
pub(crate) fn action_target(state: &mut LuaState, slot: u32) -> LuaResult<Option<MacroTarget>> {
    if let Some((_, resolved)) = resolve_slot_macro(state, slot)? {
        return Ok(resolved.target());
    }
    Ok(target_without_macro(&*borrow_state(state)?, slot))
}

/// [`action_target`] of a slot that has no macro.
pub(crate) fn target_without_macro(sim: &SimState, slot: u32) -> Option<MacroTarget> {
    match sim.action_collections.get(&slot) {
        Some(CollectionAction::Toy(id)) => Some(MacroTarget::Item(*id)),
        _ => plain_target(sim, slot),
    }
}

/// The name and the result of the macro in `slot`.
pub(crate) fn resolve_slot_macro(
    state: &mut LuaState,
    slot: u32,
) -> LuaResult<Option<(String, ResolvedAction)>> {
    let entry = {
        let sim = borrow_state(state)?;
        macro_at_action_slot(&sim, slot).cloned()
    };
    let Some(entry) = entry else {
        return Ok(None);
    };
    let resolved = resolve_macro(state, &entry)?;
    Ok(Some((entry.name, resolved)))
}

/// What the text of the macro names, else what `SetMacroSpell` or `SetMacroItem` gave it. INFERRED:
/// the text wins, because the client reads it again at each change of its conditions.
pub(crate) fn resolve_macro(state: &mut LuaState, entry: &MacroInfo) -> LuaResult<ResolvedAction> {
    let resolved = resolve_text(state, &entry.body)?;
    let assigned = entry.assigned.as_ref();
    Ok(match assigned.filter(|_| resolved.target.is_none()) {
        Some(assigned) => ResolvedAction {
            target: Some(match assigned.action {
                MacroAssignedAction::Spell(id) => MacroTarget::Spell(id),
                MacroAssignedAction::Item(id) => MacroTarget::Item(id),
            }),
            unit: assigned.unit.clone(),
            ..resolved
        },
        None => resolved,
    })
}

/// A directive with text wins without a fallback to the command lines.
fn resolve_text(state: &mut LuaState, body: &str) -> LuaResult<ResolvedAction> {
    let words = command_words(state);
    let lines = parse(body, &words);
    let selected = select(state, &lines)?;
    let target = match &selected {
        // The text `none` stops the scan.
        Some(selected) if selected.text != "none" => read_target(state, selected)?,
        _ => None,
    };
    Ok(ResolvedAction {
        target,
        shows_tooltip: lines.directive.is_some_and(|directive| directive.tooltip),
        re_evaluated: is_re_evaluated(body, &lines, selected.as_ref()),
        unit: selected.and_then(|selected| selected.unit),
    })
}

/// A command that the macro evaluator reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command {
    Cast,
    Use,
    UseToy,
    CastRandom,
    UseRandom,
    CastSequence,
    Equip,
    EquipToSlot,
    EquipSet,
}

/// The commands and the names of their `SLASH_<name>1` .. `SLASH_<name>9` strings.
const COMMANDS: [(Command, &str); 9] = [
    (Command::Cast, "CAST"),
    (Command::Use, "USE"),
    (Command::UseToy, "USE_TOY"),
    (Command::CastRandom, "CASTRANDOM"),
    (Command::UseRandom, "USERANDOM"),
    (Command::CastSequence, "CASTSEQUENCE"),
    (Command::Equip, "EQUIP"),
    (Command::EquipToSlot, "EQUIP_TO_SLOT"),
    (Command::EquipSet, "EQUIP_SET"),
];

impl Command {
    /// `/use` and `/userandom` make this line and all later lines read item first.
    fn sets_item_first(self) -> bool {
        matches!(self, Self::Use | Self::UseRandom)
    }
}

/// The words of each command in lower case. The first missing or empty string of a command
/// ends its list.
fn command_words(state: &mut LuaState) -> Vec<(String, Command)> {
    let mut words = Vec::new();
    for (command, name) in COMMANDS {
        for number in 1..=9 {
            let value = global_value(state, &format!("SLASH_{name}{number}"));
            let Some(word) = val_to_string(state, value).filter(|word| !word.is_empty()) else {
                break;
            };
            words.push((word.to_lowercase(), command));
        }
    }
    words
}

/// The first `#show` or `#showtooltip` line.
#[derive(Debug, Clone, Copy)]
struct Directive<'a> {
    /// The line is `#showtooltip`.
    tooltip: bool,
    text: &'a str,
    /// A `/use` or `/userandom` line stands before it.
    item_first: bool,
}

/// The lines of a macro that the evaluator reads.
struct MacroLines<'a> {
    directive: Option<Directive<'a>>,
    commands: Vec<(Command, &'a str)>,
}

fn parse<'a>(body: &'a str, words: &[(String, Command)]) -> MacroLines<'a> {
    let mut lines = MacroLines {
        directive: None,
        commands: Vec::new(),
    };
    for line in body.lines() {
        match directive(line).filter(|_| lines.directive.is_none()) {
            Some((tooltip, text)) => {
                let mut earlier = lines.commands.iter();
                lines.directive = Some(Directive {
                    tooltip,
                    text,
                    item_first: earlier.any(|(command, _)| command.sets_item_first()),
                });
            }
            None => lines.commands.extend(command_line(line, words)),
        }
    }
    lines
}

/// `#show` and `tooltip` are case-sensitive.
fn directive(line: &str) -> Option<(bool, &str)> {
    let rest = line.trim_start().strip_prefix("#show")?;
    let (tooltip, rest) = match rest.strip_prefix("tooltip") {
        Some(rest) => (true, rest),
        None => (false, rest),
    };
    (rest.is_empty() || rest.starts_with([' ', '\t'])).then_some((tooltip, rest.trim()))
}

/// The whole first word must be a command string, without regard to letter case.
fn command_line<'a>(line: &'a str, words: &[(String, Command)]) -> Option<(Command, &'a str)> {
    let line = line.trim();
    let (word, text) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    let word = word.to_lowercase();
    let (_, command) = words.iter().find(|(known, _)| *known == word)?;
    Some((*command, text.trim()))
}

/// The text that the evaluator reads, and how it reads it.
struct Selection {
    command: Command,
    text: String,
    unit: Option<String>,
    item_first: bool,
}

impl Selection {
    fn new(command: Command, (text, unit): Choice, item_first: bool) -> Self {
        // `/equipslot` reads the text after the slot number.
        let text = match command {
            Command::EquipToSlot => after_slot_number(&text).to_owned(),
            _ => text,
        };
        Self {
            command,
            text,
            unit,
            item_first,
        }
    }
}

/// Directive text is read as `/cast` reads it, so it never names an equipment set. Without
/// directive text, the first command line with a current choice is read. No later line is.
fn select(state: &LuaState, lines: &MacroLines) -> LuaResult<Option<Selection>> {
    if let Some(directive) = lines
        .directive
        .filter(|directive| !directive.text.is_empty())
    {
        let choice = current_choice(state, directive.text)?;
        return Ok(choice.map(|choice| Selection::new(Command::Cast, choice, directive.item_first)));
    }
    let mut item_first = false;
    for &(command, text) in &lines.commands {
        item_first |= command.sets_item_first();
        if let Some(choice) = current_choice(state, text)? {
            return Ok(Some(Selection::new(command, choice, item_first)));
        }
    }
    Ok(None)
}

/// The text of a choice and the unit that its condition group names.
type Choice = (String, Option<String>);

/// Only text that starts with `[` has conditions and `;` choices. No choice is an empty one.
fn current_choice(state: &LuaState, text: &str) -> LuaResult<Option<Choice>> {
    let choice = if text.starts_with('[') {
        let sim = borrow_state(state)?;
        resolve_cmd_option_with_explicit_unit(text, &sim)
            .map(|(text, unit)| (text.to_owned(), unit.map(str::to_owned)))
    } else {
        Some((text.to_owned(), None))
    };
    Ok(choice.filter(|(text, _)| !text.is_empty()))
}

/// The macros that the client puts on its re-evaluation list.
fn is_re_evaluated(body: &str, lines: &MacroLines, selected: Option<&Selection>) -> bool {
    let mut commands = lines.commands.iter();
    body.contains('[')
        || commands.any(|(command, _)| *command == Command::CastSequence)
        || selected.is_some_and(|selected| starts_with_digit(&selected.text))
}

fn starts_with_digit(text: &str) -> bool {
    text.starts_with(|first: char| first.is_ascii_digit())
}

fn read_target(state: &mut LuaState, selected: &Selection) -> LuaResult<Option<MacroTarget>> {
    let (text, item_first) = (selected.text.as_str(), selected.item_first);
    match selected.command {
        Command::Cast | Command::Use | Command::UseToy => read_named(state, text, item_first),
        Command::CastRandom | Command::UseRandom => {
            let first = text.split_once(',').map_or(text, |(first, _)| first);
            read_named(state, first, item_first)
        }
        Command::CastSequence => read_sequence(state, text, item_first),
        Command::Equip | Command::EquipToSlot => read_item(state, text),
        // An item with the name of the set is stored too, and it wins.
        Command::EquipSet => match read_item(state, text)? {
            Some(item) => Ok(Some(item)),
            None => equipment_set(state, text),
        },
    }
}

/// The leading digits and then the spaces are removed.
fn after_slot_number(text: &str) -> &str {
    text.trim_start_matches(|digit: char| digit.is_ascii_digit())
        .trim_start()
}

fn target_name(text: &str) -> &str {
    text.trim().trim_start_matches('!')
}

/// A spell or an item. Text that starts with a digit or with `item:` is never a spell.
fn read_named(
    state: &mut LuaState,
    text: &str,
    item_first: bool,
) -> LuaResult<Option<MacroTarget>> {
    let name = target_name(text);
    let item = read_item(state, name)?;
    if starts_with_digit(name) || item_string_id(name).is_some() {
        return Ok(item);
    }
    // The spell lookup removes one `!` only and keeps a space before `(`.
    let spell = known_macro_spell(state, text.trim()).map(MacroTarget::Spell);
    Ok(if item_first {
        item.or(spell)
    } else {
        spell.or(item)
    })
}

/// Text with a leading digit is an inventory slot or `bag slot`. `item:ID` names the item
/// without a bag check.
fn read_item(state: &LuaState, text: &str) -> LuaResult<Option<MacroTarget>> {
    let name = target_name(text);
    let sim = borrow_state(state)?;
    let item = if starts_with_digit(name) {
        item_in_slot(&sim, name)
    } else {
        item_string_id(name).or_else(|| owned_item_id_by_name(&sim, name))
    };
    Ok(item.map(MacroTarget::Item))
}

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
fn read_sequence(
    state: &mut LuaState,
    sequence: &str,
    item_first: bool,
) -> LuaResult<Option<MacroTarget>> {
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
        (Some(item), _) => read_named(state, &item, true),
        (None, Some(spell)) => read_named(state, &spell, item_first),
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
