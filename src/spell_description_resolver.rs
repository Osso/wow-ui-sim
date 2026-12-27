//! Resolve Blizzard spell-description tokens into simulator tooltip text.

use crate::lua_api::globals::spellbook_data;
use crate::lua_api::state::SimState;
use crate::spell_amounts::ItemKind;

pub(crate) mod amount_text;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod effect;
#[cfg(feature = "client-wowforever")]
mod forever_effects;
mod level_amounts;
#[cfg(feature = "retail-12-1-5")]
mod retail_effects;

#[cfg(feature = "client-wowforever")]
use forever_effects::amount as aura_amount;
#[cfg(feature = "retail-12-1-5")]
use retail_effects::amount as aura_amount;

pub fn resolve_spell_description(sim: &SimState, spell_id: u32) -> String {
    spell_description(sim, spell_id, None)
        .unwrap_or_else(|| "No description available.".to_string())
}

pub fn resolve_spell_description_or_empty(sim: &SimState, spell_id: u32) -> String {
    spell_description(sim, spell_id, None).unwrap_or_default()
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
        spell_description(sim, spell_id, Some(item)).unwrap_or_default()
    } else {
        String::new()
    }
}

fn spell_description(
    sim: &SimState,
    spell_id: u32,
    item: Option<(u32, ItemKind)>,
) -> Option<String> {
    if let Some(description) = sim
        .spell_tooltip_inputs
        .get(&spell_id)
        .and_then(|input| input.description.as_ref())
    {
        return Some(description.clone());
    }
    #[cfg(feature = "client-wowforever")]
    if let Some(description) = forever_spell_description(sim, spell_id) {
        return Some(description);
    }
    let raw = crate::spell_descriptions::get_spell_description(spell_id)?;
    let text = level_amounts::fill_level_amounts(sim, raw, item);
    Some(resolve_text(sim, spell_id, &text, 0))
}

/// The spells of Forever whose text does not come from the shared resolver.
#[cfg(feature = "client-wowforever")]
fn forever_spell_description(sim: &SimState, spell_id: u32) -> Option<String> {
    // R88h271 VERIFIED (70707): Holy Shock's English Spell row has no Holy
    // Power clause; its two amounts resolve through forever_effects.
    if forever_effects::is_holy_shock_description(spell_id) {
        return Some(forever_effects::holy_shock_description(sim));
    }
    // Camelot 70707 templates for these spells use token forms the shared
    // Retail-oriented pass cannot resolve (own-effect triggers, $m/$M/$<..>);
    // spell them from their VERIFIED Forever rows instead. Drink uses its
    // VERIFIED template through the shared expression resolver.
    if forever_effects::is_modeled_description(spell_id) {
        return Some(forever_effects::modeled_description(sim, spell_id));
    }
    (spell_id == 430).then(|| resolve_text(sim, spell_id, forever_effects::DRINK_TEMPLATE, 0))
}

/// Active-aura text is distinct from the cast description where catalogued.
pub fn resolve_aura_description(sim: &SimState, spell_id: u32) -> String {
    #[cfg(feature = "retail-12-1-5")]
    if let Some(raw) = retail_effects::aura_description(spell_id) {
        let text = select_aura_amount_conditionals(sim, spell_id, raw);
        return resolve_text(sim, spell_id, &text, 0);
    }
    // Forever (R88h276 corrected): active-aura hover uses the selected
    // cache `AuraDescription_lang` when present; `$s`/`$w` letters are
    // authored per field. Cast-only spells keep the cast description.
    #[cfg(feature = "client-wowforever")]
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
        && let Some(raw) = crate::forever_spell_runtime::aura_description(spell_id)
        && !raw.trim().is_empty()
    {
        return resolve_text(sim, spell_id, raw, 0);
    }
    resolve_spell_description(sim, spell_id)
}

#[cfg(feature = "retail-12-1-5")]
fn select_aura_amount_conditionals(sim: &SimState, spell_id: u32, text: &str) -> String {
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
    sim: &SimState,
    spell_id: u32,
    token: &'a str,
) -> Option<(&'a str, usize)> {
    let (index, digits) = parse_number_prefix(token);
    let branches = token[digits..].strip_prefix(">0")?;
    let (positive, otherwise, consumed) = parse_two_branch_conditional(branches)?;
    let amount = retail_effects::amount(sim, spell_id, index?)?.abs();
    Some((
        if amount > 0.0 {
            positive
        } else {
            otherwise.unwrap_or("")
        },
        digits + 2 + consumed,
    ))
}

fn resolve_text(sim: &SimState, spell_id: u32, text: &str, depth: usize) -> String {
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
        // Shield of Vengeance: $shield=${$s2/100*$MHP*(1+$@versadmg)}
        184662 => &[("shield", "$s2/100*$MHP*(1+$@versadmg)")],
        #[cfg(feature = "retail-12-1-5")]
        49143 => retail_effects::FROST_STRIKE_VARIABLES,
        _ => &[],
    }
}

fn named_variable_value(sim: &SimState, spell_id: u32, name: &str) -> Option<f64> {
    spell_variables(spell_id)
        .iter()
        .find_map(|(candidate, expression)| (*candidate == name).then_some(*expression))
        .and_then(|expression| {
            let numeric = replace_expression_variables(sim, spell_id, expression);
            evaluate_number_expression(&numeric)
        })
}

fn expand_named_references(sim: &SimState, text: &str, depth: usize) -> String {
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

fn append_named_reference<'a>(sim: &SimState, out: &mut String, token: &'a str) -> &'a str {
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

fn append_spell_desc_reference(sim: &SimState, out: &mut String, id_text: &str) {
    let (id, _) = parse_number_prefix(id_text);
    if let Some(id) = id {
        out.push_str(&resolve_spell_description(sim, id));
    }
}

fn remaining_named_reference<'a>(token: &'a str, prefix: &str, id_text: &str) -> &'a str {
    let (_, consumed) = parse_number_prefix(id_text);
    &token[prefix.len() + consumed..]
}

fn replace_expressions(sim: &SimState, spell_id: u32, text: &str) -> String {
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

fn expression_text(sim: &SimState, spell_id: u32, expression: &str, decimals: usize) -> String {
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

fn replace_expression_variables(sim: &SimState, spell_id: u32, expression: &str) -> String {
    let mut out = String::with_capacity(expression.len());
    let mut chars = expression.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch != '$' {
            out.push(ch);
            continue;
        }

        let tail = &expression[index + 1..];
        if tail.starts_with("ceil(") {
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
fn expression_vars_resolved(sim: &SimState, spell_id: u32, expression: &str) -> bool {
    let mut rest = expression;
    while let Some(at) = rest.find('$') {
        let tail = &rest[at + 1..];
        if tail.starts_with("ceil(") {
            rest = &tail[5..];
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
fn replace_angle_tokens(sim: &SimState, spell_id: u32, text: &str) -> String {
    let damage =
        named_variable_value(sim, spell_id, "damage").or_else(|| spell_amount(sim, spell_id, 1));
    let shield =
        named_variable_value(sim, spell_id, "shield").or_else(|| shield_amount(sim, spell_id));
    let mut out = text.to_owned();
    if let Some(damage) = damage {
        out = out.replace("$<damage>", &amount_text::expression_text(sim, damage, 0));
    }
    if let Some(value) = spell_amount(sim, spell_id, 1) {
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

fn replace_dollar_tokens(sim: &SimState, spell_id: u32, text: &str) -> String {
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
        if skip_unresolved_forever_token(spell_id, &mut chars, index, tail, &mut out) {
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
    spell_id: u32,
    chars: &mut std::iter::Peekable<std::str::CharIndices>,
    index: usize,
    tail: &str,
    out: &mut String,
) -> bool {
    let Some(consumed) = unresolved_token_len(tail) else {
        return false;
    };
    // Greater Might: omit the unscaled amount clause in both cast and aura
    // templates. Keep the independent duration and any literal numbers.
    if matches!(spell_id, 25782 | 25916) && &tail[..consumed] == "s1" && out.ends_with(" by ") {
        out.truncate(out.len() - " by ".len());
    }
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

fn replace_aura_conditionals(sim: &SimState, text: &str) -> String {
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
fn select_aura_chain<'a>(sim: &SimState, token: &'a str) -> Option<(&'a str, usize)> {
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

fn aura_is_active(sim: &SimState, aura_id: u32) -> bool {
    sim.player
        .buffs
        .iter()
        .any(|aura| aura.spell_id as u32 == aura_id)
        || sim.known_spells.contains(&aura_id)
}

fn display_value_token(
    sim: &SimState,
    spell_id: u32,
    token: &str,
    last: &mut f64,
) -> Option<(String, usize)> {
    if let Some((text, consumed)) = parse_plural_token(token, *last) {
        return Some((text, consumed));
    }
    // INFERRED (R88h212): the `$z` destination token resolves to the live bind location. The
    // plural `$l`/`$L` branch below stays Forever-gated.
    if let Some(display) = display_bind_location_token(sim, token) {
        return Some(display);
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
        && let Some(display) = display_forever_text_token(token, *last)
    {
        return Some(display);
    }
    let (value, consumed) = parse_value_token(sim, spell_id, token)?;
    *last = value;
    let display = display_value(sim, token, value);
    #[cfg(feature = "client-wowforever")]
    let display = if forever_effects::is_duration_token(spell_id, token) {
        format_forever_spell_duration(value)
    } else {
        display
    };
    Some((display, consumed))
}

/// The text of the value of a token.
fn display_value(sim: &SimState, token: &str, value: f64) -> String {
    match variable_letter(sim, token) {
        Some('s' | 'S' | 'm' | 'M' | 'o' | 'O' | 'c' | 'C' | 'p' | 'P') => {
            amount_text::amount_text(sim, value)
        }
        Some('t') => amount_text::period_text(value),
        Some('W') => format!("{value:.1}"),
        _ => format_tooltip_value(value),
    }
}

/// The letter of a variable of a spell; none for a value of the player.
fn variable_letter(sim: &SimState, token: &str) -> Option<char> {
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

fn display_bind_location_token(sim: &SimState, token: &str) -> Option<(String, usize)> {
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

fn parse_value_token(sim: &SimState, current_spell_id: u32, token: &str) -> Option<(f64, usize)> {
    if let Some(value) = parse_special_value_token(sim, token) {
        return Some(value);
    }

    let (referenced_id, digits) = parse_number_prefix(token);
    let spell_id = referenced_id.unwrap_or(current_spell_id);
    let suffix = &token[digits..];
    let (kind, length) = split_letter(suffix)?;
    let (named_index, effect_digits) = parse_effect_index(kind, &suffix[length..]);
    let effect_index = existing_effect_index(kind, spell_id, named_index);
    let consumed = digits + length + effect_digits;
    let value = effect_value(sim, spell_id, effect_index, kind)?;
    Some((value, consumed))
}

fn effect_value(sim: &SimState, spell_id: u32, index: u32, kind: char) -> Option<f64> {
    Some(match kind {
        'd' => spell_duration_value(spell_id)?,
        'A' => spell_radius_value(spell_id, index)?,
        #[cfg(feature = "retail-12-1-5")]
        'a' => retail_effects::radius(spell_id, index)?,
        'x' => spell_count(spell_id, index),
        't' => spell_tick_time_value(spell_id, index)?,
        // VERIFIED (answer 323): `$w` and `$signw` are whole, .5 away from zero, also in `${...}`.
        // They have the effect index of `$s` (R88h276).
        'w' => aura_amount(sim, spell_id, index)?.abs().round(),
        SIGNED_AURA_AMOUNT => aura_amount(sim, spell_id, index)?.round(),
        'W' => aura_amount(sim, spell_id, index)?,
        'u' => spell_stack_count(spell_id),
        'h' => spell_proc_chance(spell_id),
        's' | 'm' => spell_amount(sim, spell_id, index)?,
        #[cfg(feature = "retail-12-1-5")]
        'S' => retail_effects::amount(sim, spell_id, index)?,
        #[cfg(feature = "retail-12-1-5")]
        'o' => retail_effects::periodic_total(sim, spell_id, index)?,
        #[cfg(feature = "client-wowforever")]
        'o' => forever_effects::periodic_total(sim, spell_id, index)?,
        _ => return None,
    })
}

/// Only Retail, PTR and Forever have modeled effects.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
fn aura_amount(_sim: &SimState, _spell_id: u32, _index: u32) -> Option<f64> {
    None
}

/// Duration seconds, or None on Forever when unmodelled (token drops
/// instead of rendering `0`). Retail keeps its established default.
fn spell_duration_value(spell_id: u32) -> Option<f64> {
    #[cfg(feature = "client-wowforever")]
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
        && forever_effects::duration(spell_id).is_none()
        && !existing_spell_duration_evidence(spell_id)
    {
        return None;
    }
    Some(spell_duration(spell_id))
}

/// Radius yards, or None on Forever when unmodelled (token drops).
fn spell_radius_value(spell_id: u32, index: u32) -> Option<f64> {
    #[cfg(feature = "client-wowforever")]
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
        && (spell_id, index) != (378286, 1)
    {
        return None;
    }
    Some(spell_radius(spell_id, index))
}

fn parse_special_value_token(sim: &SimState, token: &str) -> Option<(f64, usize)> {
    match token {
        value if value.starts_with("@versadmg") => {
            Some((sim.player.stats.versatility_pct() / 100.0, 9))
        }
        value if value.starts_with("MHP") => Some((sim.player.health_max as f64, 3)),
        value if value.starts_with("STR") => Some((sim.player.stats.strength, 3)),
        value if value.starts_with("INT") => Some((sim.player.stats.intellect, 3)),
        value if value.starts_with("AP") => Some((player_attack_power(sim), 2)),
        value if value.starts_with("pl") => Some((sim.player.level as f64, 2)),
        _ => None,
    }
}

fn parse_angle_value_token(sim: &SimState, spell_id: u32, token: &str) -> Option<(f64, usize)> {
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

/// The index of an amount above the effects of the spell is the first effect (VERIFIED, answer 327,
/// A). `amount_place` in `tools/classic_db2.py` is this rule for the generated texts.
fn existing_effect_index(kind: char, spell_id: u32, index: u32) -> u32 {
    let is_above = |count| is_amount(kind) && index > count;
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

fn spell_amount(sim: &SimState, spell_id: u32, effect_index: u32) -> Option<f64> {
    #[cfg(feature = "retail-12-1-5")]
    if let Some(value) = retail_effects::amount(sim, spell_id, effect_index) {
        return Some(value);
    }
    #[cfg(feature = "client-wowforever")]
    if let Some(value) = forever_effects::amount(sim, spell_id, effect_index) {
        return Some(value);
    }
    existing_spell_amount(sim, spell_id, effect_index)
}

fn existing_spell_amount(sim: &SimState, spell_id: u32, effect_index: u32) -> Option<f64> {
    if let Some(value) = fireball_effect_amount(sim, spell_id, effect_index) {
        return Some(value);
    }
    Some(match (spell_id, effect_index) {
        (184662, 2) => 30.0,
        (633, 2) => 100.0,
        (31935, 1) => player_attack_power(sim) * 1.55,
        (35395, 1) => player_attack_power(sim) * 1.4,
        (53600, 1) => player_attack_power(sim) * 0.95,
        (378286, 1) => player_attack_power(sim) * 0.12,
        (198030, 1) => player_attack_power(sim) * 0.4026,
        (81297, 1) => player_attack_power(sim) * 0.05,
        (378285, 2) => 0.0,
        (209389, 1) => 60.0,
        (209389, 2) => 50.0,
        (198013, 5) => 5.0,
        (26573, 2) => 1.0,
        // R88h269 VERIFIED (70707): 19750/85673/130551 have no shared amount;
        // the former 20_000 fallback was invented. 19750 resolves through
        // forever_effects; these spell IDs return None here so the resolver
        // drops the unknown token instead of inventing a number.
        // R88h271 VERIFIED (70707): 82326 has no Spell/SpellEffect row; omit
        // its amount. 25912/25914 resolve through forever_effects (182/156
        // bases); 20473's own effect is not an operand, and its description
        // carries no Holy Power placeholder.
        (132403, 1 | 2) => 160.0,
        _ => return None,
    })
}

/// R88h267 VERIFIED (70391): Fireball 133 damage is its first effect scaled
/// by spell power; the crit paragraph reads spell 157644 effect 1 (base 20).
fn fireball_effect_amount(sim: &SimState, spell_id: u32, effect_index: u32) -> Option<f64> {
    match (spell_id, effect_index) {
        (133, 1) => Some(sim.player.stats.intellect * 3.8812499),
        (157644, 1) => Some(20.0),
        _ => None,
    }
}

fn shield_amount(sim: &SimState, spell_id: u32) -> Option<f64> {
    match spell_id {
        184662 => Some(
            named_variable_value(sim, spell_id, "shield")
                .unwrap_or(sim.player.health_max as f64 * 0.30),
        ),
        _ => spell_amount(sim, spell_id, 1),
    }
}

fn player_attack_power(sim: &SimState) -> f64 {
    (sim.player.stats.strength + sim.player.stats.agility + sim.player.level as f64 * 10.0).max(0.0)
        as i32 as f64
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

fn spell_radius(spell_id: u32, effect_index: u32) -> f64 {
    match (spell_id, effect_index) {
        (378286, 1) => 5.0,
        _ => 0.0,
    }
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

fn spell_tick_time_value(spell_id: u32, effect_index: u32) -> Option<f64> {
    // Forever: the evidenced period (Wisdom 5000 ms) or token drop;
    // the constant 1 must never render (audit-61 rank 2).
    #[cfg(feature = "client-wowforever")]
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        return forever_effects::tick_period(spell_id, effect_index);
    }
    Some(spell_tick_time(spell_id, effect_index))
}

fn spell_tick_time(_spell_id: u32, _effect_index: u32) -> f64 {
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
    Ceil,
    LeftParen,
    RightParen,
}

fn tokenize_expression(expression: &str) -> Option<Vec<NumberToken>> {
    let mut tokens = Vec::new();
    let mut index = 0;
    let bytes = expression.as_bytes();
    while index < bytes.len() {
        let ch = bytes[index] as char;
        if expression[index..].starts_with("ceil(") {
            tokens.push(NumberToken::Ceil);
            index += "ceil".len();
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
fn select_compound_alternatives(sim: &SimState, text: &str) -> String {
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

fn select_compound_branch<'a>(sim: &SimState, text: &'a str) -> Option<(&'a str, usize)> {
    let end = text.find('[')?;
    let condition = &text[..end];
    let (yes, no, consumed) = parse_two_branch_conditional(&text[end..])?;
    let mut matched = true;
    for token in condition.split('&') {
        matched &= evaluate_description_predicate(sim, token)?;
    }
    Some((if matched { yes } else { no.unwrap_or("") }, end + consumed))
}

fn evaluate_description_predicate(sim: &SimState, token: &str) -> Option<bool> {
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

fn replace_class_conditionals(sim: &SimState, text: &str) -> String {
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

fn replace_spell_conditionals(sim: &SimState, text: &str) -> String {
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
            NumberToken::Ceil => {
                self.index += 1;
                self.parse_group().map(f32::ceil)
            }
            _ => None,
        }
    }

    fn parse_group(&mut self) -> Option<f32> {
        if !matches!(self.current(), Some(NumberToken::LeftParen)) {
            return None;
        }
        self.index += 1;
        let value = self.parse_sum()?;
        if !matches!(self.current(), Some(NumberToken::RightParen)) {
            return None;
        }
        self.index += 1;
        Some(value)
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
        // Level 0 is stated explicitly: 5242 renders base 21 +
        // 0.3/level x 0. A default SimState level would be wrong here.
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
            "members by 21. Lasts 3 min."
        );
        // Distinct level: the VERIFIED 0.3/level renders (INFERRED).
        sim.player.level = 10;
        assert_eq!(
            resolve_text(&sim, 5242, "attack power by $s1.", 0),
            "attack power by 24."
        );
    }

    // FF65 (audit-62): the remaining cache-resolved ranks render from the
    // selected cache fields (VERIFIED rows; rendering INFERRED). Level is
    // stated explicitly: 6673 = 9 + 0.3 x 20 = 15, 6192 = 33 + 0.3 x 20 = 39.
    #[cfg(feature = "client-wowforever")]
    #[test]
    fn forever_audit62_values_render_at_level_20() {
        let mut sim = SimState::default();
        sim.player.level = 20;
        let cases = [
            (6673, "by $s1. Lasts $d.", "by 15. Lasts 3 min."),
            (6192, "by $w1.", "by 39."),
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
        sim.player.stats.intellect = 100.0;
        assert_eq!(
            resolve_text(&sim, 133, "Fire $s1 over $d.", 0),
            "Fire 60 over 4 sec."
        );
        assert_eq!(
            resolve_text(&sim, 1243, "Stamina by $s1 for $d.", 0),
            "Stamina by 4 for 1 hour."
        );
        // The generic expression path evaluates (42/5)*18 itself; the
        // modeled Drink template (tick total) is covered by forever_fix_63.
        assert_eq!(
            resolve_text(&sim, 430, "Restores ${($s1/5)*$d} mana over $d.", 0),
            "Restores 151 mana over 18 sec."
        );
    }

    #[test]
    fn marked_amounts_of_the_generated_texts_are_formatted() {
        let sim = SimState::default();
        // Wrath does not have this CVar.
        let health = if cfg!(feature = "client-wrath") {
            "14000"
        } else {
            sim.cvars.set_temporary("breakUpLargeNumbers", "1");
            "14,000"
        };
        let text = "Restores ${14000} health and ${280:360} mana, 1500 times, by ${5/2}.1%.";
        assert_eq!(
            resolve_text(&sim, 0, text, 0),
            format!("Restores {health} health and 280 to 360 mana, 1500 times, by 2.5%.")
        );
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
            assert_eq!(variable_letter(&sim, token), letter, "{token}");
        }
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
