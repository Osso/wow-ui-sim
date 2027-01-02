//! The values of a text: `$s1`, `${...}`, `$<name>`, the markers `$#1s` of the generated texts and `$lone:many;`.

use super::level_amounts::{marker_limits, parse_marker};
use super::{
    POWER_COST, PROC_COOLDOWN, Reader, amount_text, average, duration_text, effect_amount,
    effect_limits, evaluate_number_expression, format_tooltip_value, is_amount,
    named_variable_value, parse_effect_index, parse_effect_token, parse_number_prefix,
    parse_special_value_token, parse_value_token, references, replace_expression_variables,
    split_letter, unread_tokens,
};
use crate::client_profile::ClientProfile;
use crate::spell_amounts::{AmountKey, shown_limits};
pub(crate) use sim_base::spell_description_resolver::text_values::primary_stat;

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
                write_raw_token(token, &mut out).unwrap_or_else(|| drop_token(token, &mut out))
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
        .or_else(|| sex_part(sim, token))
        .or_else(|| bind_location_part(sim, token))
        .or_else(|| primary_stat_part(sim, token))
        .or_else(|| level_part(sim, token))
        .or_else(|| mount_speed_part(sim, token))
        .or_else(|| amount_part(sim, spell_id, token))
        .or_else(|| skill_part(sim, token))
        .or_else(|| value_part(sim, spell_id, token))
}

#[cfg(feature = "client-wowforever")]
fn skill_part(sim: &Reader, token: &str) -> Option<Part> {
    let (text, length) = super::defense_values::skill_text(sim, token)?;
    Some(Part {
        text,
        number: None,
        length,
    })
}

#[cfg(not(feature = "client-wowforever"))]
fn skill_part(_sim: &Reader, _token: &str) -> Option<Part> {
    None
}

/// `$sk43`, `$skm43` or a `${...}` with one of them, on Forever. Without a value the player does not have the skill
/// line, and the token fails in the client (VERIFIED, answer 727).
pub(super) fn reads_skill(token: &str) -> bool {
    let is_skill = |name: &str| {
        let id = name.strip_prefix("skm").or_else(|| name.strip_prefix("sk"));
        id.is_some_and(|id| id.starts_with(|digit: char| digit.is_ascii_digit()))
    };
    let expression = token
        .strip_prefix('{')
        .and_then(|body| body.split_once('}'));
    super::ACTIVE == ClientProfile::WowForever
        && match expression {
            Some((body, _)) => body.split('$').skip(1).any(is_skill),
            None => is_skill(token),
        }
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
    let numeric = replace_expression_variables(sim, spell_id, expression)?;
    let value = evaluate_number_expression(&numeric)?;
    Some((
        amount_text::expression_text(sim, value, decimals),
        Some(value.abs().round()),
    ))
}

/// `${280:360}` in the generated texts: the limits of an amount with a spread.
fn spread_limits(expression: &str) -> Option<(f64, f64)> {
    let (low, high) = expression.split_once(':')?;
    Some((low.parse().ok()?, high.parse().ok()?))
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

/// `$ghis:her;`: the second form for a female player. INFERRED: a third form, as in `$ga:b:c;`, is not shown.
fn sex_part(sim: &Reader, token: &str) -> Option<Part> {
    const FEMALE: i32 = 3;
    let (forms, _) = token.strip_prefix(['g', 'G'])?.split_once(';')?;
    let (male, female) = forms.split_once(':')?;
    // `$gt(...)` is a function.
    if male.contains(['(', '$']) {
        return None;
    }
    let form = if sim.player.sex == FEMALE {
        female.split(':').next()?
    } else {
        male
    };
    Some(Part {
        text: form.to_owned(),
        number: None,
        length: 1 + forms.len() + 1,
    })
}

/// `$j1g`, `$j1f` or `$j1s`. VERIFIED (answer 498): a whole number without a percent sign.
fn mount_speed_part(sim: &Reader, token: &str) -> Option<Part> {
    let letter = token.strip_prefix("j1")?.chars().next()?;
    if !matches!(letter, 'g' | 'f' | 's') {
        return None;
    }
    let speed = sim.mount_speed(letter);
    Some(Part {
        text: speed.to_string(),
        number: Some(f64::from(speed)),
        length: 3,
    })
}

/// The levels of a ContentTuning row are text only (answer 461). No factor or spell ID applies.
fn level_part(sim: &Reader, token: &str) -> Option<Part> {
    let (_, digits) = parse_number_prefix(token);
    let suffix = &token[digits..];
    let maximum = match suffix.get(..6)? {
        "ctrmin" => false,
        "ctrmax" => true,
        _ => return None,
    };
    let (id, length) = parse_number_prefix(&suffix[6..]);
    // Gap: `ConditionalContentTuning` replaces the row in Chromie Time and in seasons with own rules. No other
    // profile has these tokens in its spell texts.
    let id = id?;
    if !cfg!(feature = "retail-12-1-5") {
        return None;
    }
    let expansion = sim
        .player_expansion_level
        .min(super::ACTIVE.current_expansion_level());
    let (low, high) =
        crate::c_api::item_descriptor::spell_level_range(id, expansion).unwrap_or_default();
    Some(Part {
        text: (if maximum { high } else { low }).to_string(),
        number: None,
        length: digits + 6 + length,
    })
}

fn primary_stat_part(sim: &Reader, token: &str) -> Option<Part> {
    let (_, digits) = parse_number_prefix(token);
    if super::ACTIVE.is_classic() || !token[digits..].starts_with("pri") {
        return None;
    }
    let name = match primary_stat(sim) {
        1 => "PRIMARY_STAT1_TOOLTIP_NAME",
        2 => "PRIMARY_STAT2_TOOLTIP_NAME",
        _ => "PRIMARY_STAT4_TOOLTIP_NAME",
    };
    Some(Part {
        text: amount_text::client_string(name).into(),
        number: None,
        length: digits + 3,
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

/// The factor of `$/1000;s1` or `$*100;F1`, and its length: 1 and 0 without a factor. VERIFIED on Mists (answer 323,
/// D), INFERRED on the other clients: `/10` is a multiplication by 1/10 with 32 bits.
pub(super) fn read_factor(token: &str) -> (f32, usize) {
    let read = || {
        let (number, _) = token.strip_prefix(['*', '/'])?.split_once(';')?;
        let factor = number.parse::<u32>().ok().filter(|factor| *factor > 0)? as f32;
        let is_divisor = token.starts_with('/');
        let scale = if is_divisor { 1.0 / factor } else { factor };
        Some((scale, number.len() + 2))
    };
    read().unwrap_or((1.0, 0))
}

/// An amount with both of its limits. The factor changes both.
fn amount_part(sim: &Reader, spell_id: u32, token: &str) -> Option<Part> {
    let (scale, factor_length) = read_factor(token);
    let token = &token[factor_length..];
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
        let effect =
            parse_effect_token(sim, spell_id, token).filter(|effect| is_amount(effect.kind))?;
        let limits = effect_limits(sim, effect.spell_id, effect.index, effect.kind)?;
        let key = AmountKey::Effect(effect.spell_id, effect.index);
        (key, effect.kind, limits, effect.length)
    };
    let (low, high) = shown_limits(key, limits);
    let (low, high) = (low * scale, high * scale);
    Some(Part {
        text: amount_text::limits_text(sim, kind, low, high),
        number: Some(amount_number(average(low, high))),
        length: factor_length + length,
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
    let letter = variable_letter(sim, &token[read_factor(token).1..]);
    // VERIFIED (answer 394, 5): `$h.1` has one decimal.
    let decimals = letter
        .filter(|letter| matches!(letter, 'h' | 'H'))
        .and_then(|_| expression_decimals(&token[length..]));
    let text = match letter {
        Some('h' | 'H') => format!("{value:.0$}", decimals.unwrap_or(0)),
        Some('d' | 'D') => duration_text::duration_text(value),
        Some('t') => amount_text::period_text(value),
        Some('a' | 'A') => value.trunc().to_string(),
        Some('W' | 'f') => format!("{value:.1}"),
        Some('F') => format!("{value:.0}"),
        Some(POWER_COST) => amount_text::plain_integer_text(sim, value as i32),
        // A value of the player and the seconds of `$proccooldown`: cut (VERIFIED on Retail, Forever and Mists, answers
        // 442, a8 and 460, 2).
        None | Some(PROC_COOLDOWN) => value.trunc().to_string(),
        _ => format_tooltip_value(value),
    };
    Some(Part {
        text,
        number: letter
            .filter(|letter| writes_number(*letter))
            .map(|_| value.abs().round()),
        length: length + if decimals.is_some() { 2 } else { 0 },
    })
}

/// VERIFIED (answer 366, f): the letters, without the amounts, whose number selects the form of `$l`. The
/// number of a time, a radius or an amount of an aura does not.
fn writes_number(letter: char) -> bool {
    "rxhnbuviq".contains(letter.to_ascii_lowercase())
}

/// The letter of a variable of a spell; none for a value of the player.
pub(super) fn variable_letter(sim: &Reader, token: &str) -> Option<char> {
    let (_, digits) = parse_number_prefix(token);
    if token[digits..].starts_with("ecd") || token[digits..].starts_with("ECD") {
        return Some('d');
    }
    parse_special_value_token(sim, token)
        .is_none()
        .then(|| split_letter(&token[digits..]))
        .flatten()
        .map(|(letter, _)| letter)
}

/// VERIFIED (answers 366, b, 376, 389 and 460): an unknown name and an undefined variable, here with the mark `#`, stay
/// with their `$`. A `${...}` with such a variable shows its text without the braces, at most 255 bytes, and then all of
/// it. Returns the length that is written. None: a token that the client does not fail.
fn write_raw_token(token: &str, out: &mut String) -> Option<usize> {
    let is_skill = reads_skill(token);
    if token.starts_with('@') || is_skill && !token.starts_with('{') {
        out.push('$');
        return Some(0);
    }
    let marked = if is_skill {
        token
    } else {
        token.strip_prefix('#')?
    };
    if marked.starts_with('<') {
        out.push('$');
        return Some(1);
    }
    let (source, _) = marked.strip_prefix('{')?.split_once('}')?;
    let shown = &source[..source.floor_char_boundary(255)];
    out.push_str(&format!("{shown}${{{source}}}"));
    Some(token.len() - marked.len() + source.len() + 2)
}

/// The simulator has no value for a token of the client. The text leaves the token out, because its letters mean nothing
/// to a player (a decision of this project), and the words ` within $aN yards` with a radius. Returns the length.
fn drop_token(token: &str, out: &mut String) -> usize {
    const BEFORE: &str = " within ";
    const BEHIND: &str = " yards";
    let length = token_length(token);
    if length == 0 {
        return 0;
    }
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
fn space_behind_dropped_token(behind: &str, out: &mut String) -> usize {
    if behind.is_empty() && out.ends_with(' ') {
        out.pop();
    }
    let has_space_before = out.is_empty() || out.ends_with(char::is_whitespace);
    usize::from(has_space_before && behind.starts_with(' '))
}

/// The length of `${...}`, `$<name>`, `$@name`, or of a name with its factor, its spell and its index: `$/1000;s1`,
/// `$203018proccooldown`, `$ec1s2` (an amount of the enchant that the spell applies). 0: another form.
fn token_length(token: &str) -> usize {
    if let Some(body) = token.strip_prefix('{') {
        return body.split_once('}').map_or(0, |(expression, behind)| {
            expression.len() + 2 + expression_decimals(behind).map_or(0, |_| 2)
        });
    }
    if token.starts_with('<') {
        return token.find('>').map_or(0, |end| end + 1);
    }
    if let Some(name) = token.strip_prefix('@') {
        return 1 + letters(name);
    }
    let (_, factor) = read_factor(token);
    let (_, digits) = parse_number_prefix(&token[factor..]);
    let name = &token[factor + digits..];
    let length = letters(name);
    let Some(kind) = name[..length].chars().next() else {
        return 0;
    };
    let end = length + parse_effect_index(kind, &name[length..]).1;
    let is_enchant = &name[..length] == "ec";
    let amount = name[end..].strip_prefix('s').filter(|_| is_enchant);
    let amount_length = amount.map_or(0, |index| match parse_number_prefix(index).1 {
        0 => 0,
        digits => 1 + digits,
    });
    factor + digits + end + amount_length
}

fn letters(text: &str) -> usize {
    text.find(|next: char| !next.is_ascii_alphabetic())
        .unwrap_or(text.len())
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
