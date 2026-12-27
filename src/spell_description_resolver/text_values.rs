//! The values of a text: `$s1`, `${...}`, `$<name>`, the markers `$#1s` of the generated texts and `$lone:many;`.

use super::level_amounts::{marker_limits, parse_marker};
#[cfg(feature = "client-wowforever")]
use super::{ExpressionFunction, forever_effects, parse_angle_value_token, parse_effect_index};
use super::{
    Reader, amount_text, average, effect_amount, effect_limits, evaluate_number_expression,
    format_tooltip_value, is_amount, named_variable_value, parse_effect_token, parse_number_prefix,
    parse_special_value_token, parse_value_token, references, replace_expression_variables,
    split_letter, unread_tokens,
};
use crate::global_strings::get_global_string;
use crate::spell_amounts::{AmountKey, shown_limits};

/// The text of a token.
struct Part {
    text: String,
    /// The number for the next `$l`. None: the token does not change it.
    number: Option<f64>,
    /// The length of the token without its `$`.
    length: usize,
}

/// `text` with its values, from the left to the right. VERIFIED (answer 366, f): `$l` uses the last number that
/// was written. INFERRED (rule of this project): no number goes from one text to the next one.
pub(super) fn replace_values(sim: &Reader, spell_id: u32, text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut last = 0.0;
    while let Some((before, token)) = rest.split_once('$') {
        out.push_str(before);
        let length = match read_part(sim, spell_id, token, last) {
            Some(part) => {
                out.push_str(&part.text);
                last = part.number.unwrap_or(last);
                part.length
            }
            None => {
                unread_tokens::report(sim, token);
                write_raw_token(token, &mut out)
                    .unwrap_or_else(|| skip_unknown_token(token, &mut out))
            }
        };
        rest = &token[length..];
    }
    out.push_str(rest);
    out
}

fn read_part(sim: &Reader, spell_id: u32, token: &str, last: f64) -> Option<Part> {
    if let Some(body) = token.strip_prefix('{') {
        return expression_part(sim, spell_id, body);
    }
    if let Some(body) = token.strip_prefix('<') {
        return variable_part(sim, spell_id, body);
    }
    if let Some((text, length)) = references::read(sim, spell_id, token) {
        return Some(Part {
            text,
            number: None,
            length,
        });
    }
    plural_part(sim, spell_id, token, last)
        .or_else(|| bind_location_part(sim, token))
        .or_else(|| amount_part(sim, spell_id, token))
        .or_else(|| value_part(sim, spell_id, token))
}

/// `${...}` or, with N decimals, `${...}.N`; `body` is the text behind the first brace.
fn expression_part(sim: &Reader, spell_id: u32, body: &str) -> Option<Part> {
    let (expression, behind) = body.split_once('}')?;
    let decimals = expression_decimals(behind);
    let (text, number) = expression_text(sim, spell_id, expression, decimals.unwrap_or(0))?;
    Some(Part {
        text,
        number,
        length: 1 + expression.len() + 1 + if decimals.is_some() { 2 } else { 0 },
    })
}

/// The N of `${...}.N`, from the text after the brace.
fn expression_decimals(rest: &str) -> Option<usize> {
    let digit = rest.strip_prefix('.')?.chars().next()?.to_digit(10)?;
    Some(digit as usize)
}

fn expression_text(
    sim: &Reader,
    spell_id: u32,
    expression: &str,
    decimals: usize,
) -> Option<(String, Option<f64>)> {
    if let Some((low, high)) = spread_limits(expression) {
        let number = amount_number((low + high) / 2.0);
        return Some((amount_text::points_text(sim, low, high), Some(number)));
    }
    let numeric = replace_expression_variables(sim, spell_id, expression);
    let part = match evaluate_number_expression(&numeric) {
        Some(value) => (
            amount_text::expression_text(sim, value, decimals),
            Some(value.abs().round()),
        ),
        // Forever: an unevaluable amount drops (audit-60 precedent);
        // Retail keeps its established cleanup text unchanged.
        #[cfg(feature = "client-wowforever")]
        None if !expression_vars_resolved(sim, spell_id, expression) => return None,
        None => {
            unread_tokens::report(sim, expression);
            (expression.replace('$', ""), None)
        }
    };
    Some(part)
}

/// `${280:360}` in the generated texts: the limits of an amount with a spread.
fn spread_limits(expression: &str) -> Option<(f64, f64)> {
    let (low, high) = expression.split_once(':')?;
    Some((low.parse().ok()?, high.parse().ok()?))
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

/// `$<name>`. INFERRED: it has the form of a `${...}`, because its text is one. `body` is the text behind `<`.
fn variable_part(sim: &Reader, spell_id: u32, body: &str) -> Option<Part> {
    let (name, _) = body.split_once('>')?;
    let value = named_variable_value(sim, spell_id, name).or_else(|| {
        matches!(name, "damage" | "damageValue" | "shield")
            .then(|| effect_amount(sim, spell_id, 1, 's'))
            .flatten()
    })?;
    Some(Part {
        text: amount_text::expression_text(sim, value, 0),
        number: Some(value.abs().round()),
        length: name.len() + 2,
    })
}

/// `$lone:many;`. VERIFIED (answer 366, f): the client ignores the spell of `$104316lImp:Imps;` and the spaces
/// around the forms.
fn plural_part(sim: &Reader, spell_id: u32, token: &str, last: f64) -> Option<Part> {
    let (_, digits) = parse_number_prefix(token);
    let (forms, rest) = token[digits..].strip_prefix(['l', 'L'])?.split_once(';')?;
    let (one, many) = forms.split_once(':')?;
    let form = if last == 1.0 { one } else { many };
    Some(Part {
        text: replace_values(sim, spell_id, form.trim()),
        number: None,
        length: token.len() - rest.len(),
    })
}

/// INFERRED (R88h212): `$z` is the live bind location, the value of GetBindLocation.
fn bind_location_part(sim: &Reader, token: &str) -> Option<Part> {
    let rest = token.strip_prefix('z')?;
    let is_longer =
        rest.starts_with(|letter: char| letter.is_ascii_alphanumeric() || letter == '_');
    (!is_longer).then(|| Part {
        text: sim.bind_location.clone(),
        number: None,
        length: 1,
    })
}

/// An amount with both of its limits.
fn amount_part(sim: &Reader, spell_id: u32, token: &str) -> Option<Part> {
    let (key, kind, limits, length) = if let Some(marker) = parse_marker(token) {
        let key = AmountKey::Number(marker.row);
        (
            key,
            marker.letter,
            marker_limits(sim, &marker),
            marker.length,
        )
    } else if parse_special_value_token(sim, token).is_some() {
        return None;
    } else {
        let effect = parse_effect_token(spell_id, token).filter(|effect| is_amount(effect.kind))?;
        let limits = effect_limits(sim, effect.spell_id, effect.index, effect.kind)?;
        let key = AmountKey::Effect(effect.spell_id, effect.index);
        (key, effect.kind, limits, effect.length)
    };
    let (low, high) = shown_limits(key, limits);
    Some(Part {
        text: amount_text::limits_text(sim, kind, low, high),
        number: Some(amount_number(average(low, high))),
        length,
    })
}

/// VERIFIED (answer 366, f): an amount with a fraction gives 2.
fn amount_number(value: f64) -> f64 {
    if (value - value.round()).abs() < 0.001 {
        value.abs().round()
    } else {
        2.0
    }
}

/// The text of a value that is not an amount.
fn value_part(sim: &Reader, spell_id: u32, token: &str) -> Option<Part> {
    let (value, length) = parse_value_token(sim, spell_id, token)?;
    let letter = variable_letter(sim, token);
    let text = match letter {
        Some('d') if has_no_end(spell_id, token) => {
            get_global_string("SPELL_DURATION_UNTIL_CANCELLED")?.to_string()
        }
        #[cfg(feature = "client-wowforever")]
        Some('d') if forever_effects::is_duration_token(spell_id, token) => {
            forever_duration_text(value)
        }
        Some('t') => amount_text::period_text(value),
        Some('a' | 'A') => value.trunc().to_string(),
        Some('W' | 'f') => format!("{value:.1}"),
        Some('F') => format!("{value:.0}"),
        _ => format_tooltip_value(value),
    };
    Some(Part {
        text,
        number: letter
            .filter(|letter| writes_number(*letter))
            .map(|_| value.abs().round()),
        length,
    })
}

/// Whether `$d` or `$12d` is the duration of a spell without an end (VERIFIED, answer 366, b).
fn has_no_end(spell_id: u32, token: &str) -> bool {
    parse_effect_token(spell_id, token)
        .is_some_and(|effect| crate::spell_amounts::has_no_end(effect.spell_id))
}

/// VERIFIED (answer 366, f): the letters, without the amounts, whose number selects the form of `$l`. The
/// number of a time, a radius or an amount of an aura does not.
fn writes_number(letter: char) -> bool {
    "rxhnbuviq".contains(letter.to_ascii_lowercase())
}

/// The letter of a variable of a spell; none for a value of the player.
pub(super) fn variable_letter(sim: &Reader, token: &str) -> Option<char> {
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
fn forever_duration_text(seconds: f64) -> String {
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

/// VERIFIED (answers 366, b, 376 and 389): an unknown name and an undefined variable, here with the mark `#`, stay with
/// their `$`. A `${...}` with such a variable shows its text without the braces, at most 255 bytes, and then all of it.
/// Returns the length that is written.
fn write_raw_token(token: &str, out: &mut String) -> Option<usize> {
    if token.starts_with('@') {
        out.push('$');
        return Some(0);
    }
    let marked = token.strip_prefix('#')?;
    if marked.starts_with('<') {
        out.push('$');
        return Some(1);
    }
    let (source, _) = marked.strip_prefix('{')?.split_once('}')?;
    let shown = &source[..source.floor_char_boundary(255)];
    out.push_str(&format!("{shown}${{{source}}}"));
    Some(source.len() + 3)
}

/// The `$` does not show (LATER: the client shows it, answer 366, b), and the text goes on.
#[cfg(not(feature = "client-wowforever"))]
fn skip_unknown_token(_token: &str, _out: &mut String) -> usize {
    0
}

/// Forever drops a token without a value whole (audit-60 precedent: never leak `s1`/`228597s1`), and the
/// words ` within $aN yards` with a radius. A literal `within N yards` is never touched.
#[cfg(feature = "client-wowforever")]
fn skip_unknown_token(token: &str, out: &mut String) -> usize {
    const BEFORE: &str = " within ";
    const BEHIND: &str = " yards";
    let Some(length) = unknown_token_length(token) else {
        return 0;
    };
    let (_, digits) = parse_number_prefix(token);
    let has_radius_words = token[digits..].starts_with('a')
        && out.ends_with(BEFORE)
        && token[length..].starts_with(BEHIND);
    if !has_radius_words {
        return length + space_behind_dropped_token(&token[length..], out);
    }
    out.truncate(out.len() - BEFORE.len());
    length + BEHIND.len()
}

/// The dropped token is ours, not of the client, so one of the spaces around it goes away too. Returns the length
/// of the space of `behind` that goes away.
#[cfg(feature = "client-wowforever")]
fn space_behind_dropped_token(behind: &str, out: &mut String) -> usize {
    if behind.is_empty() && out.ends_with(' ') {
        out.pop();
    }
    let has_space_before = out.is_empty() || out.ends_with(char::is_whitespace);
    usize::from(has_space_before && behind.starts_with(' '))
}

/// The length of a `[spell]kind[index]` token or of a `${...}`, if it is well-formed.
#[cfg(feature = "client-wowforever")]
fn unknown_token_length(token: &str) -> Option<usize> {
    if let Some(body) = token.strip_prefix('{') {
        let (expression, behind) = body.split_once('}')?;
        let decimals = expression_decimals(behind).map_or(0, |_| 2);
        return Some(expression.len() + 2 + decimals);
    }
    let (_, digits) = parse_number_prefix(token);
    let suffix = &token[digits..];
    let kind = suffix.chars().next()?;
    if !kind.is_ascii_alphabetic() && kind != '%' {
        return None;
    }
    let (_, index_digits) = parse_effect_index(kind, &suffix[kind.len_utf8()..]);
    Some(digits + kind.len_utf8() + index_digits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_amount_with_a_fraction_selects_the_plural() {
        for (value, number) in [
            (1.0, 1.0),
            (-1.0, 1.0),
            (0.9995, 1.0),
            (0.5, 2.0),
            (1.4, 2.0),
        ] {
            assert_eq!(amount_number(value), number, "{value}");
        }
    }
}
