//! Resolve Blizzard spell-description tokens into simulator tooltip text.

use std::ops::Deref;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::spellbook_data;
use crate::lua_api::state::SimState;
use crate::player_power::{best_spell_power, unit_attack_power};
use crate::spell_amounts::{AmountKey, ItemKind, Levels, Power, amount, shown_limits};

pub(crate) mod amount_text;
#[cfg(feature = "client-wowforever")]
mod forever_effects;
mod level_amounts;
#[cfg(feature = "retail-12-1-5")]
mod retail_effects;

/// The state that a text is read for.
#[derive(Clone, Copy)]
struct Reader<'a> {
    sim: &'a SimState,
    /// The item that shows the text.
    item: Option<(u32, ItemKind)>,
    /// Whether the spell power and the attack power of the player are in the amounts.
    has_modifiers: bool,
    /// The spell of a supplied aura and its amounts from the server.
    aura_points: Option<(u32, &'a [f64])>,
}

impl Deref for Reader<'_> {
    type Target = SimState;

    fn deref(&self) -> &SimState {
        self.sim
    }
}

impl<'a> Reader<'a> {
    fn new(sim: &'a SimState) -> Self {
        Self {
            sim,
            item: None,
            has_modifiers: true,
            aura_points: None,
        }
    }

    fn amount(&self, key: AmountKey, letter: char) -> Option<(f32, f32)> {
        let levels = Levels {
            player: self.player.level as u32,
            item: self.item,
        };
        let power = Power {
            player: &self.sim.player,
            has_modifiers: self.has_modifiers,
        };
        amount(key, letter, levels, power)
    }
}

pub fn resolve_spell_description(sim: &SimState, spell_id: u32) -> String {
    described(&Reader::new(sim), spell_id)
}

pub fn resolve_spell_description_or_empty(sim: &SimState, spell_id: u32) -> String {
    spell_description(&Reader::new(sim), spell_id).unwrap_or_default()
}

/// The description in a tooltip of a spell link: without the power of the player (answer 355, 4d).
pub fn resolve_link_description_or_empty(sim: &SimState, spell_id: u32) -> String {
    let reader = Reader {
        has_modifiers: false,
        ..Reader::new(sim)
    };
    spell_description(&reader, spell_id).unwrap_or_default()
}

fn described(reader: &Reader, spell_id: u32) -> String {
    spell_description(reader, spell_id).unwrap_or_else(|| "No description available.".to_string())
}

/// The description in the data of this client, without the shared Retail extract. `item` is the
/// item that shows it.
pub fn resolve_item_spell_description(
    sim: &SimState,
    spell_id: u32,
    item: (u32, ItemKind),
) -> String {
    let is_supplied = sim
        .spell_tooltip_inputs
        .get(&spell_id)
        .is_some_and(|input| input.description.is_some());
    if is_supplied || crate::spell_descriptions::client_spell_description(spell_id).is_some() {
        let reader = Reader {
            item: Some(item),
            ..Reader::new(sim)
        };
        spell_description(&reader, spell_id).unwrap_or_default()
    } else {
        String::new()
    }
}

fn spell_description(reader: &Reader, spell_id: u32) -> Option<String> {
    if let Some(description) = reader
        .spell_tooltip_inputs
        .get(&spell_id)
        .and_then(|input| input.description.as_ref())
    {
        return Some(description.clone());
    }
    let raw = crate::spell_descriptions::get_spell_description(spell_id)?;
    let selected = level_amounts::select_branches(reader, raw);
    let text = level_amounts::fill_level_amounts(reader, &selected);
    Some(resolve_text(reader, spell_id, &text, 0))
}

/// Active-aura text is distinct from the cast description where catalogued. Only an aura of the player has
/// the power of the player in its amounts: VERIFIED on Forever, INFERRED on Retail and PTR (answer 355,
/// 4e). Mists never adds it (VERIFIED, answer 360, d3). `points` are the amounts of the server for `$w`.
pub fn resolve_aura_description(
    sim: &SimState,
    spell_id: u32,
    is_from_player: bool,
    points: Option<&[f64]>,
) -> String {
    let reader = &Reader {
        has_modifiers: is_from_player && ACTIVE != ClientProfile::Mists,
        aura_points: points.map(|points| (spell_id, points)),
        ..Reader::new(sim)
    };
    #[cfg(feature = "retail-12-1-5")]
    if let Some(raw) = retail_effects::aura_description(spell_id) {
        let text = select_aura_amount_conditionals(reader, spell_id, raw);
        return resolve_text(reader, spell_id, &text, 0);
    }
    // Forever (R88h276 corrected): active-aura hover uses the selected
    // cache `AuraDescription_lang` when present; `$s`/`$w` letters are
    // authored per field. Cast-only spells keep the cast description.
    #[cfg(feature = "client-wowforever")]
    if let Some(raw) = crate::forever_spell_runtime::aura_description(spell_id)
        && !raw.trim().is_empty()
    {
        return resolve_text(reader, spell_id, raw, 0);
    }
    described(reader, spell_id)
}

#[cfg(feature = "retail-12-1-5")]
fn select_aura_amount_conditionals(sim: &Reader, spell_id: u32, text: &str) -> String {
    let mut result = String::new();
    let mut rest = text;
    while let Some((prefix, token)) = rest.split_once("$?$w") {
        result.push_str(prefix);
        let Some((branch, consumed)) = select_positive_aura_branch(sim, spell_id, token) else {
            result.push_str("$?$w");
            rest = token;
            continue;
        };
        result.push_str(branch);
        rest = &token[consumed..];
    }
    result.push_str(rest);
    result
}

#[cfg(feature = "retail-12-1-5")]
fn select_positive_aura_branch<'a>(
    sim: &Reader,
    spell_id: u32,
    token: &'a str,
) -> Option<(&'a str, usize)> {
    let (index, digits) = parse_number_prefix(token);
    let branches = token[digits..].strip_prefix(">0")?;
    let (positive, otherwise, consumed) = parse_two_branch_conditional(branches)?;
    let amount = server_amount(sim, spell_id, index?)?.abs();
    Some((
        if amount > 0.0 {
            positive
        } else {
            otherwise.unwrap_or("")
        },
        digits + 2 + consumed,
    ))
}

fn resolve_text(sim: &Reader, spell_id: u32, text: &str, depth: usize) -> String {
    if depth > 4 {
        return cleanup_control_tokens(text);
    }

    // Compound selection runs first so its `$?a` segments are never
    // claimed by the standalone aura-chain pass below.
    let compound_selected = select_compound_alternatives(sim, text);
    let selected = replace_aura_conditionals(sim, &compound_selected);
    let expanded = expand_named_references(sim, &selected, depth);
    let expanded = replace_expressions(sim, spell_id, &expanded);
    let expanded = replace_angle_tokens(sim, spell_id, &expanded);
    let expanded = replace_dollar_tokens(sim, spell_id, &expanded);
    let expanded = replace_spell_conditionals(sim, &expanded);
    let expanded = replace_class_conditionals(sim, &expanded);
    cleanup_control_tokens(&expanded)
}

fn spell_variables(spell_id: u32) -> &'static [(&'static str, &'static str)] {
    match spell_id {
        // SimulationCraft SpellDataDump/allspells.txt:
        // Avenger's Shield: $dmg=${$378286s1*(1+($378285s2/100))}
        31935 => &[("dmg", "$378286s1*(1+($378285s2/100))")],
        // Eye Beam: inactive talent conditionals collapse to the base
        // SimulationCraft branch, $dmg=${$198030s1*10}.
        198013 => &[("dmg", "$198030s1*10")],
        // Consecration: SimulationCraft has
        // $dmg=${$81297s1*$ceil($d/$t1)}. Consecration lasts 12 sec and
        // ticks every 1 sec in our data model.
        26573 => &[("dmg", "$81297s1*12")],
        // Crusader Strike: $damage=${$s1*$<retribution>}; inactive
        // talent/PvP conditionals collapse to a 1.0 multiplier here.
        35395 => &[("damage", "$s1")],
        // Shield of Vengeance: $shield=${$s2/100*$MHP*(1+$@versadmg)}. $s2 is 30 in the client.
        184662 => &[("shield", "$s2/100*$MHP*(1+$@versadmg)")],
        #[cfg(feature = "retail-12-1-5")]
        49143 => retail_effects::FROST_STRIKE_VARIABLES,
        _ => &[],
    }
}

fn named_variable_value(sim: &Reader, spell_id: u32, name: &str) -> Option<f64> {
    spell_variables(spell_id)
        .iter()
        .find_map(|(candidate, expression)| (*candidate == name).then_some(*expression))
        .and_then(|expression| {
            let numeric = replace_expression_variables(sim, spell_id, expression);
            evaluate_number_expression(&numeric)
        })
}

fn expand_named_references(sim: &Reader, text: &str, depth: usize) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(index) = rest.find("$@") {
        out.push_str(&rest[..index]);
        let token = &rest[index + 2..];
        rest = append_named_reference(sim, &mut out, token);
    }
    out.push_str(rest);
    if depth == 0 {
        out
    } else {
        resolve_text(sim, 0, &out, depth + 1)
    }
}

fn append_named_reference<'a>(sim: &Reader, out: &mut String, token: &'a str) -> &'a str {
    // `$@spellicon<id>` renders an icon in native tooltips; the text tier emits
    // no prose for it, but the token itself must not leak.
    if let Some(id_text) = token.strip_prefix("spellicon") {
        return remaining_named_reference(token, "spellicon", id_text);
    }
    if let Some(id_text) = token.strip_prefix("spellname") {
        append_spell_name_reference(out, id_text);
        return remaining_named_reference(token, "spellname", id_text);
    }
    if let Some(id_text) = token.strip_prefix("spelldesc") {
        append_spell_desc_reference(sim, out, id_text);
        return remaining_named_reference(token, "spelldesc", id_text);
    }
    out.push_str("$@");
    token
}

fn append_spell_name_reference(out: &mut String, id_text: &str) {
    let (id, _) = parse_number_prefix(id_text);
    if let Some(name) = id.and_then(crate::spell_lookup::get_spell_name) {
        out.push_str(name);
    }
}

fn append_spell_desc_reference(sim: &Reader, out: &mut String, id_text: &str) {
    let (id, _) = parse_number_prefix(id_text);
    if let Some(id) = id {
        out.push_str(&described(&Reader { item: None, ..*sim }, id));
    }
}

fn remaining_named_reference<'a>(token: &'a str, prefix: &str, id_text: &str) -> &'a str {
    let (_, consumed) = parse_number_prefix(id_text);
    &token[prefix.len() + consumed..]
}

fn replace_expressions(sim: &Reader, spell_id: u32, text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let expression_start = start + 2;
        let Some(end) = rest[expression_start..].find('}') else {
            out.push_str(&rest[start..]);
            return out;
        };
        let expression = &rest[expression_start..expression_start + end];
        rest = &rest[expression_start + end + 1..];
        let decimals = expression_decimals(rest);
        if decimals.is_some() {
            rest = &rest[2..];
        }
        out.push_str(&expression_text(
            sim,
            spell_id,
            expression,
            decimals.unwrap_or(0),
        ));
    }
    out.push_str(rest);
    out
}

/// The N of `${...}.N`, from the text after the brace.
fn expression_decimals(rest: &str) -> Option<usize> {
    let digit = rest.strip_prefix('.')?.chars().next()?.to_digit(10)?;
    Some(digit as usize)
}

fn expression_text(sim: &Reader, spell_id: u32, expression: &str, decimals: usize) -> String {
    if let Some((low, high)) = spread_limits(expression) {
        return amount_text::points_text(sim, low, high);
    }
    let numeric = replace_expression_variables(sim, spell_id, expression);
    match evaluate_number_expression(&numeric) {
        Some(value) => amount_text::expression_text(sim, value, decimals),
        // Forever: an unevaluable amount drops (audit-60 precedent);
        // Retail keeps its established cleanup text unchanged.
        #[cfg(feature = "client-wowforever")]
        None if !expression_vars_resolved(sim, spell_id, expression) => String::new(),
        None => cleanup_control_tokens(expression),
    }
}

/// `${280:360}` in the generated texts: the limits of an amount with a spread.
fn spread_limits(expression: &str) -> Option<(f64, f64)> {
    let (low, high) = expression.split_once(':')?;
    Some((low.parse().ok()?, high.parse().ok()?))
}

fn replace_expression_variables(sim: &Reader, spell_id: u32, expression: &str) -> String {
    let mut out = String::with_capacity(expression.len());
    let mut chars = expression.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch != '$' {
            out.push(ch);
            continue;
        }

        let tail = &expression[index + 1..];
        if ExpressionFunction::at_start(tail).is_some() {
            continue;
        }
        if let Some((value, consumed)) = parse_angle_value_token(sim, spell_id, tail) {
            out.push_str(&value.to_string());
            while chars.peek().is_some_and(|(i, _)| *i < index + 1 + consumed) {
                chars.next();
            }
        } else if let Some((value, consumed)) = parse_value_token(sim, spell_id, tail) {
            out.push_str(&value.to_string());
            while chars.peek().is_some_and(|(i, _)| *i < index + 1 + consumed) {
                chars.next();
            }
        } else {
            out.push('0');
        }
    }
    out
}

/// True when every `$` operand in the expression resolves to a value.
#[cfg(feature = "client-wowforever")]
fn expression_vars_resolved(sim: &Reader, spell_id: u32, expression: &str) -> bool {
    let mut rest = expression;
    while let Some(at) = rest.find('$') {
        let tail = &rest[at + 1..];
        if let Some((_, length)) = ExpressionFunction::at_start(tail) {
            rest = &tail[length..];
            continue;
        }
        if parse_angle_value_token(sim, spell_id, tail).is_none()
            && parse_value_token(sim, spell_id, tail).is_none()
        {
            return false;
        }
        rest = &tail[1..];
    }
    true
}

/// INFERRED: a `$<variable>` has the form of a `${...}`, because its text is one.
fn replace_angle_tokens(sim: &Reader, spell_id: u32, text: &str) -> String {
    let damage = named_variable_value(sim, spell_id, "damage")
        .or_else(|| effect_amount(sim, spell_id, 1, 's'));
    let shield = named_variable_value(sim, spell_id, "shield")
        .or_else(|| effect_amount(sim, spell_id, 1, 's'));
    let mut out = text.to_owned();
    if let Some(damage) = damage {
        out = out.replace("$<damage>", &amount_text::expression_text(sim, damage, 0));
    }
    if let Some(value) = effect_amount(sim, spell_id, 1, 's') {
        out = out.replace(
            "$<damageValue>",
            &amount_text::expression_text(sim, value, 0),
        );
    }
    if let Some(shield) = shield {
        out = out.replace("$<shield>", &amount_text::expression_text(sim, shield, 0));
    }

    for (name, _expression) in spell_variables(spell_id) {
        let token = format!("$<{name}>");
        if let Some(value) = named_variable_value(sim, spell_id, name) {
            out = out.replace(&token, &amount_text::expression_text(sim, value, 0));
        }
    }

    out
}

fn replace_dollar_tokens(sim: &Reader, spell_id: u32, text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.char_indices().peekable();
    let mut last_value = 0.0;
    while let Some((index, ch)) = chars.next() {
        if ch != '$' {
            out.push(ch);
            continue;
        }
        let tail = &text[index + 1..];
        if let Some((display, consumed)) = display_value_token(sim, spell_id, tail, &mut last_value)
        {
            out.push_str(&display);
            while chars.peek().is_some_and(|(i, _)| *i < index + 1 + consumed) {
                chars.next();
            }
            continue;
        }
        // Forever: drop an unresolvable token whole (audit-60 precedent:
        // never leak `s1`/`228597s1`); Retail keeps its `$` fallthrough.
        // An unresolved radius `$aN` also drops its template span
        // ` within $aN yards` so no `within yards` renders, while a
        // literal `within N yards` in the template is never touched
        // (token-expansion decision only, no rendered-text heuristic).
        #[cfg(feature = "client-wowforever")]
        if skip_unresolved_forever_token(&mut chars, index, tail, &mut out) {
            continue;
        }
        out.push('$');
    }
    out
}

/// Consume an unresolvable Forever token's characters; true when dropped.
/// Reached only after `effect_value` failed for this token, so a `$aN`
/// radius here is by construction unmodelled; no second lookup.
#[cfg(feature = "client-wowforever")]
fn skip_unresolved_forever_token(
    chars: &mut std::iter::Peekable<std::str::CharIndices>,
    index: usize,
    tail: &str,
    out: &mut String,
) -> bool {
    let Some(consumed) = unresolved_token_len(tail) else {
        return false;
    };
    let radius_clause = is_radius_token(tail)
        && out.ends_with(" within ")
        && tail[consumed..].starts_with(" yards");
    if radius_clause {
        out.truncate(out.len() - " within ".len());
    }
    while chars.peek().is_some_and(|(i, _)| *i < index + 1 + consumed) {
        chars.next();
    }
    if radius_clause {
        for _ in 0.." yards".len() {
            chars.next();
        }
    }
    true
}

/// True for a `[spell]a[index]` radius token tail.
#[cfg(feature = "client-wowforever")]
fn is_radius_token(tail: &str) -> bool {
    let (_, digits) = parse_number_prefix(tail);
    tail[digits..].starts_with('a')
}

/// Length of an unresolvable `[spell]kind[index]` token, if well-formed.
#[cfg(feature = "client-wowforever")]
fn unresolved_token_len(tail: &str) -> Option<usize> {
    let (_, digits) = parse_number_prefix(tail);
    let suffix = &tail[digits..];
    let kind = suffix.chars().next()?;
    if !kind.is_ascii_alphabetic() && kind != '%' {
        return None;
    }
    let (_, index_digits) = parse_effect_index(kind, &suffix[kind.len_utf8()..]);
    Some(digits + kind.len_utf8() + index_digits)
}

fn parse_plural_token(token: &str, last: f64) -> Option<(String, usize)> {
    let (choices, rest) = token.strip_prefix(['l', 'L'])?.split_once(';')?;
    let (singular, plural) = choices.split_once(':')?;
    let selected = if last == 1.0 { singular } else { plural };
    Some((selected.to_owned(), token.len() - rest.len()))
}

fn replace_aura_conditionals(sim: &Reader, text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = standalone_aura_start(rest) {
        out.push_str(&rest[..start]);
        let token = &rest[start + 3..];
        let Some((branch, consumed)) = select_aura_chain(sim, token) else {
            out.push_str("$?a");
            rest = token;
            continue;
        };
        out.push_str(branch);
        rest = &token[consumed..];
    }
    out.push_str(rest);
    out
}

// A `$?a` right after `&` is a segment of a `$?$\u2026&$?a\u2026` compound
// condition; compound selection owns it, so the aura pass must not claim it.
fn standalone_aura_start(rest: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(rel) = rest[from..].find("$?a") {
        let start = from + rel;
        if !rest[..start].ends_with('&') {
            return Some(start);
        }
        from = start + 3;
    }
    None
}

// Chained `$?a<id>[yes]` segments are alternatives: the first active aura
// wins, a trailing bare `$?<id>[yes][]` is the fallback (VERIFIED R88h270
// for Combustion). A lone conditional keeps its two-branch meaning.
fn select_aura_chain<'a>(sim: &Reader, token: &'a str) -> Option<(&'a str, usize)> {
    let mut rest = token;
    let mut total = 0usize;
    let mut selected: Option<&'a str> = None;
    let mut fallback: Option<&'a str> = None;
    loop {
        let (aura_id, digits) = parse_number_prefix(rest);
        let (yes, no, consumed) = parse_two_branch_conditional(&rest[digits..])?;
        let used = digits + consumed;
        total += used;
        if selected.is_none()
            && let Some(id) = aura_id
            && aura_is_active(sim, id)
        {
            selected = Some(yes);
        }
        if no.is_some() {
            fallback = no;
        }
        rest = &rest[used..];
        // Chained segments omit `$` after the first: `...][yes]?a<id>[yes]...`
        let next = rest
            .strip_prefix("$?a")
            .or_else(|| rest.strip_prefix("?a"))
            .or_else(|| rest.strip_prefix("$?"))
            .or_else(|| rest.strip_prefix('?'));
        let Some(next) = next else { break };
        total += rest.len() - next.len();
        rest = next;
    }
    Some((selected.or(fallback).unwrap_or(""), total))
}

fn aura_is_active(sim: &Reader, aura_id: u32) -> bool {
    sim.player
        .buffs
        .iter()
        .any(|aura| aura.spell_id as u32 == aura_id)
        || sim.known_spells.contains(&aura_id)
}

fn display_value_token(
    sim: &Reader,
    spell_id: u32,
    token: &str,
    last: &mut f64,
) -> Option<(String, usize)> {
    if let Some(display) = parse_plural_token(token, *last) {
        return Some(display);
    }
    // INFERRED (R88h212): the `$z` destination token resolves to the live bind location.
    if let Some(display) = display_bind_location_token(sim, token) {
        return Some(display);
    }
    if ACTIVE == ClientProfile::WowForever
        && let Some(display) = display_forever_text_token(token, *last)
    {
        return Some(display);
    }
    if let Some((text, average, consumed)) = display_amount_token(sim, spell_id, token) {
        *last = average;
        return Some((text, consumed));
    }
    let (value, consumed) = parse_value_token(sim, spell_id, token)?;
    *last = value;
    #[cfg(feature = "client-wowforever")]
    if forever_effects::is_duration_token(spell_id, token) {
        return Some((format_forever_spell_duration(value), consumed));
    }
    Some((display_value(sim, token, value), consumed))
}

/// The text of an amount with both of its limits, its average and the length of the token.
fn display_amount_token(sim: &Reader, spell_id: u32, token: &str) -> Option<(String, f64, usize)> {
    if parse_special_value_token(sim, token).is_some() {
        return None;
    }
    let effect = parse_effect_token(spell_id, token)?;
    if !is_amount(effect.kind) {
        return None;
    }
    let limits = effect_limits(sim, effect.spell_id, effect.index, effect.kind)?;
    let key = AmountKey::Effect(effect.spell_id, effect.index);
    let (low, high) = shown_limits(key, limits);
    let text = amount_text::limits_text(sim, effect.kind, low, high);
    Some((text, average(low, high), effect.length))
}

/// The text of the value of a token that is not an amount.
fn display_value(sim: &Reader, token: &str, value: f64) -> String {
    match variable_letter(sim, token) {
        Some('t') => amount_text::period_text(value),
        Some('a' | 'A') => value.trunc().to_string(),
        Some('W') => format!("{value:.1}"),
        _ => format_tooltip_value(value),
    }
}

/// The letter of a variable of a spell; none for a value of the player.
fn variable_letter(sim: &Reader, token: &str) -> Option<char> {
    let (_, digits) = parse_number_prefix(token);
    parse_special_value_token(sim, token)
        .is_none()
        .then(|| split_letter(&token[digits..]))
        .flatten()
        .map(|(letter, _)| letter)
}

// INFERRED wording: pinned INT_SPELL_DURATION_HOURS uses hour/hrs;
// whole minutes use `N min` (contract duration wording).
#[cfg(feature = "client-wowforever")]
fn format_forever_spell_duration(seconds: f64) -> String {
    const SECONDS_PER_MINUTE: f64 = 60.0;
    const SECONDS_PER_HOUR: f64 = 3600.0;
    if seconds >= SECONDS_PER_HOUR && seconds % SECONDS_PER_HOUR == 0.0 {
        let hours = seconds / SECONDS_PER_HOUR;
        let unit = if hours == 1.0 { "hour" } else { "hrs" };
        return format!("{} {unit}", format_tooltip_value(hours));
    }
    if seconds >= SECONDS_PER_MINUTE && seconds % SECONDS_PER_MINUTE == 0.0 {
        return format!("{} min", format_tooltip_value(seconds / SECONDS_PER_MINUTE));
    }
    format!("{} sec", format_tooltip_value(seconds))
}

fn display_bind_location_token(sim: &Reader, token: &str) -> Option<(String, usize)> {
    // INFERRED (R88h212): the destination token uses the same value as GetBindLocation.
    let rest = token.strip_prefix('z')?;
    (!rest.starts_with(|ch: char| ch.is_ascii_alphanumeric() || ch == '_'))
        .then(|| (sim.bind_location.clone(), 1))
}

fn display_forever_text_token(token: &str, last: f64) -> Option<(String, usize)> {
    let (choices, rest) = token.strip_prefix('l')?.split_once(';')?;
    let (singular, plural) = choices.split_once(':')?;
    let selected = if last == 1.0 { singular } else { plural };
    Some((selected.to_owned(), token.len() - rest.len()))
}

/// Stands for the letters `signw`.
const SIGNED_AURA_AMOUNT: char = '±';

/// The letter of a variable and its length in the text.
fn split_letter(text: &str) -> Option<(char, usize)> {
    if text.starts_with("signw") {
        return Some((SIGNED_AURA_AMOUNT, 5));
    }
    text.chars()
        .next()
        .map(|letter| (letter, letter.len_utf8()))
}

fn parse_value_token(sim: &Reader, current_spell_id: u32, token: &str) -> Option<(f64, usize)> {
    if let Some(value) = parse_special_value_token(sim, token) {
        return Some(value);
    }

    let effect = parse_effect_token(current_spell_id, token)?;
    let value = effect_value(sim, effect.spell_id, effect.index, effect.kind)?;
    Some((value, effect.length))
}

/// A variable of an effect: `s1`, `589o1`.
struct EffectToken {
    spell_id: u32,
    index: u32,
    kind: char,
    length: usize,
}

fn parse_effect_token(current_spell_id: u32, token: &str) -> Option<EffectToken> {
    let (referenced_id, digits) = parse_number_prefix(token);
    let spell_id = referenced_id.unwrap_or(current_spell_id);
    let suffix = &token[digits..];
    let (kind, letters) = split_letter(suffix)?;
    let (named_index, effect_digits) = parse_effect_index(kind, &suffix[letters..]);
    Some(EffectToken {
        spell_id,
        index: existing_effect_index(kind, spell_id, named_index),
        kind,
        length: digits + letters + effect_digits,
    })
}

fn effect_value(sim: &Reader, spell_id: u32, index: u32, kind: char) -> Option<f64> {
    Some(match kind {
        'd' => spell_duration_value(spell_id)?,
        'a' | 'A' | 't' => period_or_radius(spell_id, index, kind)?,
        'x' => spell_count(spell_id, index),
        // VERIFIED (answer 323): `$w` and `$signw` are whole, .5 away from zero, also in `${...}`.
        // They have the effect index of `$s` (R88h276).
        'w' => server_amount(sim, spell_id, index)?.abs().round(),
        SIGNED_AURA_AMOUNT => server_amount(sim, spell_id, index)?.round(),
        'W' => server_amount(sim, spell_id, index)?,
        'u' => spell_stack_count(spell_id),
        'h' => spell_proc_chance(spell_id),
        kind if is_amount(kind) => effect_amount(sim, spell_id, index, kind)?,
        _ => return None,
    })
}

/// The amount of an aura that the server sends. VERIFIED on Forever and Retail (answer 362, c): the client
/// calculates none, so an effect without a sent amount has 0. Without a supplied aura the calculated
/// amount, not cut, is the one that the server of the simulator sends (a decision of this project).
fn server_amount(sim: &Reader, spell_id: u32, index: u32) -> Option<f64> {
    match sim.aura_points {
        Some((aura, points)) if aura == spell_id => {
            let place = index.checked_sub(1)? as usize;
            Some(points.get(place).copied().unwrap_or(0.0))
        }
        _ => effect_amount(sim, spell_id, index, 's'),
    }
}

/// The average, with its sign: the value of an amount in `${...}` (VERIFIED, answers 320, 323).
fn effect_amount(sim: &Reader, spell_id: u32, index: u32, kind: char) -> Option<f64> {
    let (low, high) = effect_limits(sim, spell_id, index, kind)?;
    Some(average(low, high))
}

fn average(low: f32, high: f32) -> f64 {
    f64::from((low + high) / 2.0)
}

/// The limits of an amount of an effect from the table of the client.
fn effect_limits(sim: &Reader, spell_id: u32, index: u32, kind: char) -> Option<(f32, f32)> {
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    if matches!(kind, 's' | 'm') {
        let amount = retail_text_amount(sim, spell_id, index)? as f32;
        return Some((amount, amount));
    }
    sim.amount(AmountKey::Effect(spell_id, index), kind)
}

/// Duration seconds, or None on Forever when unmodelled (token drops
/// instead of rendering `0`). Retail keeps its established default.
fn spell_duration_value(spell_id: u32) -> Option<f64> {
    #[cfg(feature = "client-wowforever")]
    if ACTIVE == ClientProfile::WowForever
        && forever_effects::duration(spell_id).is_none()
        && !existing_spell_duration_evidence(spell_id)
    {
        return None;
    }
    Some(spell_duration(spell_id))
}

/// The seconds of `$t` or the yards of `$a` and `$A` (answer 366, c). None: the data has no row for the effect.
fn period_or_radius(spell_id: u32, index: u32, kind: char) -> Option<f64> {
    // These clients have no rows (LATER: the texts and values of the client).
    if matches!(
        ACTIVE,
        ClientProfile::Wrath | ClientProfile::Era | ClientProfile::Anniversary
    ) {
        return match (kind, spell_id, index) {
            ('t', ..) => Some(1.0),
            ('A', 378286, 1) => Some(5.0),
            ('A', ..) => Some(0.0),
            _ => None,
        };
    }
    crate::spell_amounts::period_or_radius(spell_id, index, kind)
}

fn parse_special_value_token(sim: &Reader, token: &str) -> Option<(f64, usize)> {
    match token {
        value if value.starts_with("@versadmg") => {
            Some((sim.player.stats.versatility_pct() / 100.0, 9))
        }
        value if value.starts_with("MHP") => Some((sim.player.health_max as f64, 3)),
        value if value.starts_with("STR") => Some((sim.player.stats.strength, 3)),
        value if value.starts_with("INT") => Some((sim.player.stats.intellect, 3)),
        value if value.starts_with("AGI") => Some((sim.player.stats.agility, 3)),
        value if value.starts_with("STA") => Some((sim.player.stats.stamina, 3)),
        value if value.starts_with("RAP") => Some((unit_attack_power(&sim.player), 3)),
        value if value.starts_with("AP") || value.starts_with("ap") => {
            Some((unit_attack_power(&sim.player), 2))
        }
        value if value.starts_with("SP") || is_lower_spell_power(value) => {
            let school = spell_power_school(&value[2..]);
            Some((best_spell_power(&sim.player, school.0), 2 + school.1))
        }
        value if value.starts_with("pl") => Some((sim.player.level as f64, 2)),
        _ => None,
    }
}

/// `$sp`, but not another name with this start.
fn is_lower_spell_power(token: &str) -> bool {
    token
        .strip_prefix("sp")
        .is_some_and(|rest| !rest.starts_with(|letter: char| letter.is_ascii_alphanumeric()))
}

/// The school mask of `$SPH`, `$SPFR` and so on from the letters behind `SP`, and their number.
/// INFERRED: without letters it is the best value of all schools.
fn spell_power_school(letters: &str) -> (u32, usize) {
    const SCHOOLS: [(&str, u32); 6] = [
        ("FI", 1 << 2),
        ("FR", 1 << 4),
        ("H", 1 << 1),
        ("N", 1 << 3),
        ("S", 1 << 5),
        ("A", 1 << 6),
    ];
    SCHOOLS
        .iter()
        .find(|(name, _)| letters.starts_with(name))
        .map_or((0x7f, 0), |(name, mask)| (*mask, name.len()))
}

fn parse_angle_value_token(sim: &Reader, spell_id: u32, token: &str) -> Option<(f64, usize)> {
    let variable = token.strip_prefix('<')?;
    let end = variable.find('>')?;
    let name = &variable[..end];
    named_variable_value(sim, spell_id, name).map(|value| (value, end + 2))
}

/// The effect index, from 1, behind the letter of a variable and the length of its digits. VERIFIED
/// on Retail, PTR, Mists and Forever for the amounts (clean room answer 327, A), INFERRED on Wrath,
/// Era and Anniversary: the index has at most two digits, and 0 is the first
/// effect.
fn parse_effect_index(kind: char, text: &str) -> (u32, usize) {
    if !is_amount(kind) {
        let (index, digits) = parse_number_prefix(text);
        return (index.unwrap_or(1), digits);
    }
    let digits = parse_number_prefix(text).1.min(2);
    let index = text[..digits].parse().unwrap_or(1);
    (index.max(1), digits)
}

/// The index of an amount or a radius above the effects of the spell is the first effect (VERIFIED,
/// answers 327, A and 366, c), but not the index of a period. `amount_place` in `tools/classic_db2.py`
/// is this rule for the generated texts.
fn existing_effect_index(kind: char, spell_id: u32, index: u32) -> u32 {
    let is_above = |count| (is_amount(kind) || matches!(kind, 'a' | 'A')) && index > count;
    if crate::spell_lookup::effect_count(spell_id).is_some_and(is_above) {
        1
    } else {
        index
    }
}

fn is_amount(kind: char) -> bool {
    matches!(kind, 's' | 'S' | 'm' | 'M' | 'o' | 'O')
}

fn parse_number_prefix(text: &str) -> (Option<u32>, usize) {
    let count = text
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .map(char::len_utf8)
        .sum();
    if count == 0 {
        return (None, 0);
    }
    (text[..count].parse().ok(), count)
}

/// These clients have no table of amounts. They show the Retail texts of the shared extract, so these
/// are Retail amounts (LATER: the texts and amounts of the client).
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
fn retail_text_amount(sim: &SimState, spell_id: u32, effect_index: u32) -> Option<f64> {
    Some(match (spell_id, effect_index) {
        (133, 1) => sim.player.stats.intellect * 3.8812499,
        (157644, 1) => 20.0,
        (633, 2) => 100.0,
        (31935, 1) => unit_attack_power(&sim.player) * 1.55,
        (35395, 1) => unit_attack_power(&sim.player) * 1.4,
        (53600, 1) => unit_attack_power(&sim.player) * 0.95,
        (81297, 1) => unit_attack_power(&sim.player) * 0.05,
        (209389, 1) => 60.0,
        (26573, 2) => 1.0,
        (132403, 1 | 2) => 160.0,
        _ => return None,
    })
}

fn spell_duration(spell_id: u32) -> f64 {
    #[cfg(feature = "retail-12-1-5")]
    if let Some(seconds) = retail_effects::duration(spell_id) {
        return seconds;
    }
    #[cfg(feature = "client-wowforever")]
    if let Some(seconds) = forever_effects::duration(spell_id) {
        return seconds;
    }
    existing_spell_duration(spell_id)
}

fn existing_spell_duration(spell_id: u32) -> f64 {
    match spell_id {
        // R88h267 VERIFIED (70391): 642 uses duration row 31 (8s); the named
        // Forbearance spell 25771 uses duration row 9 (30s).
        25771 => 30.0,
        642 => 8.0,
        853 => 6.0,
        62124 => 6.0,
        31935 => 3.0,
        198013 => 2.0,
        26573 => 12.0,
        31850 => 8.0,
        132403 => 4.5,
        209388 => 8.0,
        184662 => 15.0,
        86659 => 8.0,
        _ => 0.0,
    }
}

#[cfg(feature = "client-wowforever")]
fn existing_spell_duration_evidence(spell_id: u32) -> bool {
    matches!(
        spell_id,
        642 | 853
            | 86659
            | 132403
            | 184662
            | 198013
            | 209388
            | 25771
            | 26573
            | 31850
            | 31935
            | 62124
    )
}

fn spell_count(spell_id: u32, effect_index: u32) -> f64 {
    match (spell_id, effect_index) {
        (31935, 1) => 3.0,
        _ => spell_amount_for_count(spell_id),
    }
}

fn spell_amount_for_count(_spell_id: u32) -> f64 {
    1.0
}

fn spell_stack_count(_spell_id: u32) -> f64 {
    1.0
}

fn spell_proc_chance(_spell_id: u32) -> f64 {
    0.0
}

/// VERIFIED (answer 319): each number and each step has 32 bits.
fn evaluate_number_expression(expression: &str) -> Option<f64> {
    let tokens = tokenize_expression(expression)?;
    let mut parser = NumberExpressionParser { tokens, index: 0 };
    let value = parser.parse_sum()?;
    (parser.index == parser.tokens.len()).then_some(f64::from(value))
}

#[derive(Clone, Copy)]
enum NumberToken {
    Number(f32),
    Plus,
    Minus,
    Star,
    Slash,
    Comma,
    Function(ExpressionFunction),
    LeftParen,
    RightParen,
}

/// A function of `${...}`. VERIFIED (clean room answer 319, D3): `floor` exists. INFERRED from the names
/// and the texts: the others. The letters can be upper case.
#[derive(Clone, Copy)]
enum ExpressionFunction {
    Floor,
    Ceil,
    Min,
    Max,
    Clamp,
    GreaterThan,
    Condition,
}

impl ExpressionFunction {
    /// The function whose name and `(` are the start of `text`, and the length of the name.
    fn at_start(text: &str) -> Option<(Self, usize)> {
        const NAMES: [(&str, ExpressionFunction); 7] = [
            ("floor", ExpressionFunction::Floor),
            ("ceil", ExpressionFunction::Ceil),
            ("min", ExpressionFunction::Min),
            ("max", ExpressionFunction::Max),
            ("clamp", ExpressionFunction::Clamp),
            ("gt", ExpressionFunction::GreaterThan),
            ("cond", ExpressionFunction::Condition),
        ];
        let length = text.find(|letter: char| !letter.is_ascii_alphabetic())?;
        let (_, function) = NAMES
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(&text[..length]))?;
        text[length..]
            .starts_with('(')
            .then_some((*function, length))
    }

    /// None: the number of values does not fit the function.
    fn apply(self, values: &[f32]) -> Option<f32> {
        Some(match (self, values) {
            (Self::Floor, [value]) => value.floor(),
            (Self::Ceil, [value]) => value.ceil(),
            (Self::Min, [first, second]) => first.min(*second),
            (Self::Max, [first, second]) => first.max(*second),
            (Self::Clamp, [value, low, high]) => value.max(*low).min(*high),
            (Self::GreaterThan, [left, right]) => f32::from(u8::from(left > right)),
            (Self::Condition, [test, yes, no]) => {
                if *test == 0.0 {
                    *no
                } else {
                    *yes
                }
            }
            _ => return None,
        })
    }
}

fn tokenize_expression(expression: &str) -> Option<Vec<NumberToken>> {
    let mut tokens = Vec::new();
    let mut index = 0;
    let bytes = expression.as_bytes();
    while index < bytes.len() {
        let ch = bytes[index] as char;
        if let Some((function, length)) = ExpressionFunction::at_start(&expression[index..]) {
            tokens.push(NumberToken::Function(function));
            index += length;
        } else if let Some(token) = operator_token(ch) {
            tokens.push(token);
            index += 1;
        } else if ch == ' ' {
            index += 1;
        } else {
            let number = parse_number_token(expression, &mut index)?;
            tokens.push(NumberToken::Number(number));
        }
    }
    Some(tokens)
}

fn operator_token(ch: char) -> Option<NumberToken> {
    match ch {
        '+' => Some(NumberToken::Plus),
        '-' => Some(NumberToken::Minus),
        '*' => Some(NumberToken::Star),
        '/' => Some(NumberToken::Slash),
        ',' => Some(NumberToken::Comma),
        '(' => Some(NumberToken::LeftParen),
        ')' => Some(NumberToken::RightParen),
        _ => None,
    }
}

fn parse_number_token(expression: &str, index: &mut usize) -> Option<f32> {
    let bytes = expression.as_bytes();
    let start = *index;
    match bytes.get(*index).copied().map(char::from)? {
        '0'..='9' | '.' => {
            *index += 1;
            while *index < bytes.len()
                && ((bytes[*index] as char).is_ascii_digit() || bytes[*index] == b'.')
            {
                *index += 1;
            }
            expression[start..*index].parse().ok()
        }
        _ => None,
    }
}

// Compound `$?$c1&$?a134735[yes][no]` alternatives in raw DB2 text.
// INFERRED R88h149: class and active-aura predicates use the local player.
fn select_compound_alternatives(sim: &Reader, text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("$?$") {
        out.push_str(&rest[..start]);
        let conditional = &rest[start + 2..];
        let Some((branch, consumed)) = select_compound_branch(sim, conditional) else {
            out.push_str("$?");
            rest = conditional;
            continue;
        };
        out.push_str(branch);
        rest = &conditional[consumed..];
    }
    out.push_str(rest);
    out
}

fn select_compound_branch<'a>(sim: &Reader, text: &'a str) -> Option<(&'a str, usize)> {
    let end = text.find('[')?;
    let condition = &text[..end];
    let (yes, no, consumed) = parse_two_branch_conditional(&text[end..])?;
    let mut matched = true;
    for token in condition.split('&') {
        matched &= evaluate_description_predicate(sim, token)?;
    }
    Some((if matched { yes } else { no.unwrap_or("") }, end + consumed))
}

fn evaluate_description_predicate(sim: &Reader, token: &str) -> Option<bool> {
    let token = token.trim().trim_start_matches('$').trim_start_matches('?');
    #[cfg(feature = "retail-12-1-5")]
    if token == "owb==0" {
        return Some(!retail_effects::has_offhand_weapon(sim));
    }
    let (kind, id) = token.split_at_checked(1)?;
    let id = id.parse::<u32>().ok()?;
    match kind {
        "c" => Some(sim.player.class_index as u32 == id),
        "a" => Some(
            sim.player
                .buffs
                .iter()
                .any(|aura| aura.spell_id as u32 == id),
        ),
        "s" => Some(spellbook_data::player_knows_spell(sim, id)),
        _ => None,
    }
}

fn replace_class_conditionals(sim: &Reader, text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("$?c") {
        out.push_str(&rest[..start]);
        let token = &rest[start + 3..];
        let (class_id, digits) = parse_number_prefix(token);
        let Some(class_id) = class_id else {
            out.push_str("$?c");
            rest = token;
            continue;
        };
        let Some((true_branch, false_branch, consumed)) =
            parse_two_branch_conditional(&token[digits..])
        else {
            out.push_str("$?c");
            out.push_str(&token[..digits]);
            rest = &token[digits..];
            continue;
        };
        if sim.player.class_index as u32 == class_id {
            out.push_str(true_branch);
        } else {
            out.push_str(false_branch.unwrap_or(""));
        }
        rest = &token[digits + consumed..];
    }
    out.push_str(rest);
    out
}

fn replace_spell_conditionals(sim: &Reader, text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("$?s") {
        out.push_str(&rest[..start]);
        let token = &rest[start + 3..];
        let (spell_id, digits) = parse_number_prefix(token);
        let Some(spell_id) = spell_id else {
            out.push_str("$?s");
            rest = token;
            continue;
        };
        let Some((true_branch, false_branch, consumed)) =
            parse_two_branch_conditional(&token[digits..])
        else {
            out.push_str("$?s");
            out.push_str(&token[..digits]);
            rest = &token[digits..];
            continue;
        };
        if spellbook_data::player_knows_spell(sim, spell_id) {
            out.push_str(true_branch);
        } else {
            out.push_str(false_branch.unwrap_or(""));
        }
        rest = &token[digits + consumed..];
    }
    out.push_str(rest);
    out
}

fn parse_two_branch_conditional(text: &str) -> Option<(&str, Option<&str>, usize)> {
    let (true_branch, true_consumed) = parse_bracketed(text)?;
    let remaining = &text[true_consumed..];
    let Some((false_branch, false_consumed)) = parse_bracketed(remaining) else {
        return Some((true_branch, None, true_consumed));
    };
    Some((
        true_branch,
        Some(false_branch),
        true_consumed + false_consumed,
    ))
}

fn parse_bracketed(text: &str) -> Option<(&str, usize)> {
    let body = text.strip_prefix('[')?;
    let end = body.find(']')?;
    Some((&body[..end], end + 2))
}

struct NumberExpressionParser {
    tokens: Vec<NumberToken>,
    index: usize,
}

impl NumberExpressionParser {
    fn parse_sum(&mut self) -> Option<f32> {
        let mut value = self.parse_product()?;
        while let Some(token) = self.current() {
            match token {
                NumberToken::Plus => {
                    self.index += 1;
                    value += self.parse_product()?;
                }
                NumberToken::Minus => {
                    self.index += 1;
                    value -= self.parse_product()?;
                }
                _ => break,
            }
        }
        Some(value)
    }

    fn parse_product(&mut self) -> Option<f32> {
        let mut value = self.parse_factor()?;
        while let Some(token) = self.current() {
            match token {
                NumberToken::Star => {
                    self.index += 1;
                    value *= self.parse_factor()?;
                }
                NumberToken::Slash => {
                    self.index += 1;
                    let denominator = self.parse_factor()?;
                    if denominator == 0.0 {
                        return None;
                    }
                    value /= denominator;
                }
                _ => break,
            }
        }
        Some(value)
    }

    fn parse_factor(&mut self) -> Option<f32> {
        match self.current()? {
            NumberToken::Number(value) => {
                self.index += 1;
                Some(value)
            }
            NumberToken::Minus => {
                self.index += 1;
                self.parse_factor().map(|value| -value)
            }
            NumberToken::LeftParen => self.parse_group(),
            NumberToken::Function(function) => {
                self.index += 1;
                function.apply(&self.parse_values()?)
            }
            _ => None,
        }
    }

    fn parse_group(&mut self) -> Option<f32> {
        match self.parse_values()?[..] {
            [value] => Some(value),
            _ => None,
        }
    }

    /// `(a, b, c)`.
    fn parse_values(&mut self) -> Option<Vec<f32>> {
        if !matches!(self.current(), Some(NumberToken::LeftParen)) {
            return None;
        }
        let mut values = Vec::new();
        loop {
            self.index += 1;
            values.push(self.parse_sum()?);
            match self.current()? {
                NumberToken::Comma => {}
                NumberToken::RightParen => break,
                _ => return None,
            }
        }
        self.index += 1;
        Some(values)
    }

    fn current(&self) -> Option<NumberToken> {
        self.tokens.get(self.index).copied()
    }
}

fn cleanup_control_tokens(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '$' && chars.peek().is_some_and(|next| *next == '?') {
            chars.next();
            while chars.peek().is_some_and(|next| *next != '[') {
                chars.next();
            }
            if chars.peek().is_some_and(|next| *next == '[') {
                chars.next();
            }
            continue;
        }
        if ch == '$' {
            continue;
        }
        if ch != '[' && ch != ']' {
            out.push(ch);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn format_number(value: f64) -> String {
    if value.abs() >= 100.0 || (value.fract()).abs() < 0.001 {
        (value.round() as i64).to_string()
    } else {
        format!("{value:.1}")
    }
}

fn format_tooltip_value(value: f64) -> String {
    format_number(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lua_api::game_data::{AuraIcon, AuraInfo};

    fn resolve_text(sim: &SimState, spell_id: u32, text: &str, depth: usize) -> String {
        super::resolve_text(&Reader::new(sim), spell_id, text, depth)
    }

    fn aura(spell_id: i32) -> AuraInfo {
        AuraInfo {
            name: format!("Aura {spell_id}"),
            spell_id,
            icon: AuraIcon::FileId(spell_id),
            duration: 30.0,
            expiration_time: 30.0,
            applications: 1,
            source_unit: "player".into(),
            is_helpful: true,
            is_raid: false,
            is_nameplate_only: false,
            is_stealable: false,
            can_apply_aura: true,
            is_from_player_or_player_pet: true,
            dispel_type: None,
            aura_instance_id: spell_id,
        }
    }

    fn paladin() -> SimState {
        let mut sim = SimState::default();
        sim.player.class_index = 2;
        sim
    }

    // Flash of Light 19750 shape: the `$?a` sits inside a `$?$c&$?a`
    // compound, so the aura pre-pass must not claim it.
    #[test]
    fn compound_aura_conditional_keeps_its_branch_text() {
        let mut sim = paladin();
        let text = "Heal for $?$c2&$?a777[boosted amount][base amount].";
        assert_eq!(resolve_text(&sim, 19750, text, 0), "Heal for base amount.");
        sim.player.buffs.push(aura(777));
        assert_eq!(
            resolve_text(&sim, 19750, text, 0),
            "Heal for boosted amount."
        );
    }

    #[test]
    fn an_amount_reads_two_digits_and_the_index_0_is_the_first_effect() {
        for kind in ['s', 'S', 'm', 'M', 'o', 'O'] {
            for (text, expected) in [
                ("", (1, 0)),
                ("0 damage", (1, 1)),
                ("2%", (2, 1)),
                ("02", (2, 2)),
                ("10", (10, 2)),
                ("105", (10, 2)),
            ] {
                assert_eq!(parse_effect_index(kind, text), expected, "{kind}{text}");
            }
        }
    }

    #[test]
    fn an_amount_above_the_effects_of_the_spell_is_the_first_effect() {
        let mut sim = SimState::default();
        sim.player.stats.intellect = 100.0;
        let first = resolve_text(&sim, 133, "$s1", 0);
        assert!(
            !first.is_empty() && first != "0" && !first.contains('$'),
            "{first}"
        );
        assert_eq!(resolve_text(&sim, 133, "$s99", 0), first);
        let count = crate::spell_lookup::effect_count(133).unwrap();
        for kind in ['s', 'S', 'm', 'M', 'o', 'O'] {
            assert_eq!(existing_effect_index(kind, 133, count), count, "{kind}");
            assert_eq!(existing_effect_index(kind, 133, count + 1), 1, "{kind}");
            assert_eq!(existing_effect_index(kind, u32::MAX, 9), 9, "no table row");
        }
        assert_eq!(existing_effect_index('a', 133, count + 1), count + 1);
    }

    // Standalone `$?a` chains (Combustion 190319 shape): single-branch
    // segments, first active wins, trailing bare segment falls back empty.
    #[test]
    fn standalone_aura_chain_still_selects_first_active() {
        let mut sim = paladin();
        let text = "Cast.$?a111[first active]?a222[second active]?333[extra][]";
        assert_eq!(resolve_text(&sim, 190319, text, 0), "Cast.");
        sim.player.buffs.push(aura(222));
        assert_eq!(resolve_text(&sim, 190319, text, 0), "Cast.second active");
        sim.player.buffs.push(aura(111));
        assert_eq!(resolve_text(&sim, 190319, text, 0), "Cast.first active");
    }

    // Forever (70707 VERIFIED rows, INFERRED rendering; revised R88h273):
    // unmodelled tokens, radii and expressions drop; never `for 0`.
    #[cfg(feature = "client-wowforever")]
    #[test]
    fn forever_unmodelled_tokens_and_radii_drop_without_for_zero() {
        let sim = SimState::default();
        assert_eq!(
            resolve_text(&sim, 77, "Deals $s1 damage for $d.", 0),
            "Deals damage for ."
        );
        assert_eq!(
            resolve_text(&sim, 79, "Blasts within $A2 yds for $s2.", 0),
            "Blasts within yds for ."
        );
        assert_eq!(
            resolve_text(&sim, 79, "Restores ${$m2/5*18} mana over $d.", 0),
            "Restores mana over ."
        );
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn forever_audit61_values_render() {
        // The amount of 5242 is 21 up to level 12 and grows by 0.3 for each level up to 21.
        let mut sim = SimState::default();
        sim.player.level = 0;
        assert_eq!(
            resolve_text(
                &sim,
                19742,
                "restoring $s1 mana every $t1 seconds for $d.",
                0
            ),
            "restoring 12 mana every 5 seconds for 1 hour."
        );
        assert_eq!(
            resolve_text(&sim, 467, "causing $w1 damage. Lasts $d.", 0),
            "causing 3 damage. Lasts 10 min."
        );
        assert_eq!(
            resolve_text(&sim, 5242, "members within $a1 yards by $s1. Lasts $d.", 0),
            "members within 20 yards by 21. Lasts 3 min."
        );
        for (level, text) in [(10, "by 21."), (21, "by 23."), (60, "by 23.")] {
            sim.player.level = level;
            assert_eq!(resolve_text(&sim, 5242, "by $s1.", 0), text, "{level}");
        }
    }

    // 6673 grows from level 1 to 11: 9 + 0.3 x 10 = 12. 6192 grows from level 22: 33.
    #[cfg(feature = "client-wowforever")]
    #[test]
    fn forever_audit62_values_render_at_level_20() {
        let mut sim = SimState::default();
        sim.player.level = 20;
        let cases = [
            (6673, "by $s1. Lasts $d.", "by 12. Lasts 3 min."),
            (6192, "by $w1.", "by 33."),
            (1075, "causing $w1. Lasts $d.", "causing 9. Lasts 10 min."),
            (
                19852,
                "restoring $s1 every $t1 sec for $d.",
                "restoring 24 every 5 sec for 1 hour.",
            ),
            (21564, "by $s1 for $d.", "by 70 for 1 hour."),
            (14819, "by $s1 for $d.", "by 33 for 1 hour."),
            (19835, "by $s1 for $d.", "by 40 for 1 hour."),
        ];
        for (id, text, want) in cases {
            assert_eq!(resolve_text(&sim, id, text, 0), want);
        }
    }

    /// VERIFIED (answer 362, c): 33 + 0.3 x 9 = 35.7 is 35 for `$s` and 36 for `$w`.
    #[cfg(feature = "client-wowforever")]
    #[test]
    fn an_aura_amount_is_rounded_and_a_spell_amount_is_cut() {
        let mut sim = SimState::default();
        sim.player.level = 31;
        assert_eq!(resolve_text(&sim, 6192, "by $s1.", 0), "by 35.");
        assert_eq!(resolve_text(&sim, 6192, "by $w1.", 0), "by 36.");
    }

    /// VERIFIED (answer 362, c): `$w` has only the amounts of the server, and `$s` never has them.
    #[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
    #[test]
    fn a_supplied_aura_has_the_amounts_of_the_server() {
        let spell = if cfg!(feature = "client-wowforever") {
            6192
        } else {
            498
        };
        let sim = SimState::default();
        let calculated = super::resolve_text(&Reader::new(&sim), spell, "$s1", 0);
        for (points, want) in [(&[-35.7][..], "36"), (&[34.5][..], "35"), (&[][..], "0")] {
            let reader = Reader {
                aura_points: Some((spell, points)),
                ..Reader::new(&sim)
            };
            assert_eq!(super::resolve_text(&reader, spell, "$w1", 0), want);
            assert_eq!(super::resolve_text(&reader, spell, "$s1", 0), calculated);
        }
    }

    /// VERIFIED (answer 366, c): a period is of its own effect only, and one that is not there is the default.
    /// A radius above the effects is the first one, `$a` and `$A` are the same, and no radius is 0.
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-mists",
        feature = "client-wowforever"
    ))]
    #[test]
    fn a_period_and_a_radius_are_of_their_effect() {
        let cases: &[(u32, &str, &str)] = match ACTIVE {
            ClientProfile::Mists => &[
                (135862, "every $t2 sec", "every 5 sec"),
                (133507, "$a1 yards", "0 yards"),
                (105421, "$A1 yards", "10 yards"),
            ],
            // 12323 has one effect, and 408120 a radius of 43.5.
            ClientProfile::WowForever => &[
                (12323, "$a2 yards", "10 yards"),
                (408120, "$a1 yards", "43 yards"),
            ],
            _ => &[
                (136219, "every $t1 sec", "every 5.2 sec"),
                (135862, "every $t2 sec", "every 5.2 sec"),
                (133507, "$a1 yards", "0 yards"),
                (122, "$A2 yards", "12 yards"),
            ],
        };
        for (spell, text, want) in cases {
            assert_eq!(
                &resolve_text(&SimState::default(), *spell, text, 0),
                want,
                "{spell} {text}"
            );
        }
    }

    // Literal yardage in a template must survive untouched; only an
    // unresolved `$aN` token omits its own ` within $aN yards` span.
    #[cfg(feature = "client-wowforever")]
    #[test]
    fn forever_literal_yardage_preserved_radius_token_omits() {
        let sim = SimState::default();
        assert_eq!(
            resolve_text(
                &sim,
                28431,
                "Charges an enemy and causes poison damage to all within 10 yards of the target.",
                0
            ),
            "Charges an enemy and causes poison damage to all within 10 yards of the target."
        );
        assert_eq!(
            resolve_text(
                &sim,
                410176,
                "Charge to a target within 13 yards and bash.",
                0
            ),
            "Charge to a target within 13 yards and bash."
        );
        assert_eq!(
            resolve_text(&sim, 77, "Blasts all enemies within $a1 yards.", 0),
            "Blasts all enemies."
        );
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn forever_modeled_values_still_render() {
        let mut sim = SimState::default();
        sim.player.level = 1;
        sim.player.stats.intellect = 100.0;
        assert_eq!(
            resolve_text(&sim, 133, "Fire $s1 over $d.", 0),
            "Fire 56 to 65 over 4 sec."
        );
        assert_eq!(
            resolve_text(&sim, 1243, "Stamina by $s1 for $d.", 0),
            "Stamina by 4 for 1 hour."
        );
        assert_eq!(
            resolve_text(&sim, 19742, "Restores ${$s1*2} mana.", 0),
            "Restores 24 mana."
        );
    }

    #[test]
    fn marked_amounts_of_the_generated_texts_are_formatted() {
        let sim = SimState::default();
        sim.cvars.set_temporary("breakUpLargeNumbers", "1");
        // Wrath does not have this CVar.
        let health = if cfg!(feature = "client-wrath") {
            "14000"
        } else {
            "14,000"
        };
        // PTR shows both limits only with a setting (VERIFIED, answer 360, c).
        let mana = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
            "320"
        } else {
            "280 to 360"
        };
        let text = "Restores ${14000} health and ${280:360} mana, 1500 times, by ${5/2}.1%.";
        assert_eq!(
            resolve_text(&sim, 0, text, 0),
            format!("Restores {health} health and {mana} mana, 1500 times, by 2.5%.")
        );
    }

    /// Texts of 22842, 135288 and 65420 of Mists. The raw text has `$` in front of a function.
    #[test]
    fn an_expression_has_functions() {
        let mut sim = SimState::default();
        sim.player.stats.stamina = 200.0;
        sim.player.stats.agility = 50.0;
        sim.player.level = 25;
        sim.cvars.set_temporary("breakUpLargeNumbers", "0");
        for (expression, text) in [
            ("$max(1,$STA*2.5)*2", "1000"),
            ("$AGI-max(-1,min(3,4))", "47"),
            ("clamp(25,30,80)+$clamp(90,30,80)", "110"),
            ("$FLOOR($COND($GT($pl,15),$pl-15,0)*0.6616)+4", "10"),
            ("cond(gt(1,1),5,ceil(6.5))", "7"),
        ] {
            assert_eq!(
                resolve_text(&sim, 0, &format!("${{{expression}}} a."), 0),
                format!("{text} a."),
                "{expression}"
            );
        }
        for wrong in ["(1,2)", "max(1)", "floor(1,2)", "max(1,2", "max"] {
            assert!(evaluate_number_expression(wrong).is_none(), "{wrong}");
        }
    }

    #[cfg(any(feature = "client-mists", feature = "client-wowforever"))]
    #[test]
    fn a_spell_has_the_text_of_the_client_and_not_the_retail_text() {
        let sim = SimState::default();
        let texts: &[(u32, &str)] = if cfg!(feature = "client-mists") {
            &[
                (53600, "the physical damage you take by 30% for 3 sec"),
                (104316, "Summons 4 Wild Imps from"),
                (111400, "Lasts until cancelled."),
                (51485, "pulses every 2 sec"),
            ]
        } else {
            &[
                (12323, "within 10 yds"),
                (120, "The first 4 targets hit by this cone are slowed"),
            ]
        };
        for (spell, part) in texts {
            let text = resolve_spell_description(&sim, *spell);
            assert!(text.contains(part), "{spell}: {text}");
        }
    }

    #[test]
    fn a_value_of_the_player_is_not_a_variable_of_a_spell() {
        let sim = SimState::default();
        for (token, letter) in [
            ("s1", Some('s')),
            ("390578s2", Some('s')),
            ("M1", Some('M')),
            ("t1", Some('t')),
            ("signw1", Some(SIGNED_AURA_AMOUNT)),
            ("MHP", None),
            ("AP", None),
        ] {
            assert_eq!(
                variable_letter(&Reader::new(&sim), token),
                letter,
                "{token}"
            );
        }
    }

    /// VERIFIED (answer 355, 4d and 4e): the texts of a link and of the aura of another unit.
    #[cfg(feature = "client-wowforever")]
    #[test]
    fn a_link_and_the_aura_of_another_unit_have_no_spell_power() {
        let mut sim = SimState::default();
        sim.player.level = 1;
        sim.player.stats.intellect = 100.0;
        assert!(resolve_link_description_or_empty(&sim, 133).contains("14 to 22 Fire damage"));
        assert!(resolve_spell_description(&sim, 133).contains("56 to 65 Fire damage"));
        // 5 or 25 in each of 6 ticks. The aura of 589 has no text of its own here.
        assert!(resolve_link_description_or_empty(&sim, 589).contains("causes 30 Shadow"));
        assert!(resolve_spell_description(&sim, 589).contains("causes 150 Shadow"));
        assert!(resolve_aura_description(&sim, 589, false, None).contains("causes 30 Shadow"));
        assert!(resolve_aura_description(&sim, 589, true, None).contains("causes 150 Shadow"));
    }

    /// VERIFIED (answer 360, d1): the bonus of these rows is in every text on Retail and PTR.
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    #[test]
    fn a_link_keeps_the_bonus_that_needs_no_modifiers() {
        let sim = SimState::default();
        assert_eq!(
            resolve_link_description_or_empty(&sim, 31935),
            resolve_spell_description(&sim, 31935)
        );
    }

    /// VERIFIED (answer 360, c): a maximum that is not whole goes up, then the average is cut.
    #[cfg(any(feature = "client-wowforever", feature = "client-ptr"))]
    #[test]
    fn a_setting_selects_both_limits_or_their_average() {
        let sim = SimState::default();
        for (value, text) in [("0", "320"), ("1", "280 to 360")] {
            sim.cvars.set_temporary("tooltipPointsShowMinAndMax", value);
            assert_eq!(resolve_text(&sim, 0, "${280:360}", 0), text);
        }
    }

    /// VERIFIED (answers 360, b and 361). Lava Lash (60103) has the defense type 2 and the damage over
    /// time of 426593 has none, so that one can use the ranged value.
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    #[test]
    fn a_spell_for_the_off_hand_uses_its_attack_power() {
        use crate::lua_api::state::EffectiveAttackPower;
        let amount = |sim: &SimState, spell_id| {
            effect_amount(&Reader::new(sim), spell_id, 1, 's').expect("amount")
        };
        let mut sim = SimState::default();
        let unit = unit_attack_power(&sim.player);
        assert!((amount(&sim, 60103) - unit / 2.0 * 3.222_68).abs() < 0.01);
        assert!((amount(&sim, 426593) - unit * 1.58).abs() < 0.01);
        sim.player.effective_attack_power = Some(EffectiveAttackPower {
            main_hand: 1_000.0,
            off_hand: 700.0,
            ranged: 900.0,
            base: 0.0,
            base_ranged: 0.0,
        });
        assert!((amount(&sim, 60103) - 700.0 * 3.222_68).abs() < 0.01);
        assert!((amount(&sim, 426593) - 900.0 * 1.58).abs() < 0.01);
    }

    // 498 and 205708 have the amounts -20 and -50.
    #[cfg(feature = "retail-12-1-5")]
    #[test]
    fn aura_amounts_keep_the_sign_only_in_two_forms() {
        let sim = SimState::default();
        for (text, want) in [
            ("by $w1%", "by 20%"),
            ("by $signw1%", "by -20%"),
            ("by $W1%", "by -20.0%"),
            ("by ${$w1*2}%", "by 40%"),
            ("by ${$signw1*2}%", "by -40%"),
            ("by ${$W1*2}%", "by -40%"),
            ("by $205708w1%", "by 50%"),
        ] {
            assert_eq!(resolve_text(&sim, 498, text, 0), want);
        }
    }

    #[test]
    fn standalone_aura_conditional_keeps_two_branch_meaning() {
        let mut sim = paladin();
        let text = "Buff.$?a555[while active][while inactive]";
        assert_eq!(resolve_text(&sim, 19750, text, 0), "Buff.while inactive");
        sim.known_spells.insert(555);
        assert_eq!(resolve_text(&sim, 19750, text, 0), "Buff.while active");
    }
}
